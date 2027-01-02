#![allow(unused_variables)] // 统一构造签名 fn(&Component,&LayoutResult,f32) 的必然结果
//! `huiyu-gui-widgets-text`：`text` 域控件构造工厂集合。
//!
//! 由 core `create_widget_inner` 按控件域外迁而来，通过阶段 1 的
//! [`register_widget_factory`] 注册到统一构造表；`huiyu-gui-widgets` 装配层按序调用各域 `register()`。

use huiyu_gui_core::ui::builder::parse_color;
use huiyu_gui_core::component::widget::widget_trait::{
    Widget, WidgetPtr, register_widget_factory,
    collect_badge_children,
    get_attr_bool,
    get_attr_color,
    get_attr_color_style,
    get_attr_float,
    get_attr_string,
    get_attr_url,
    lacks_active_block,
    pseudo_color,
    should_warn_missing_active
};
use huiyu_gui_ui::tree::locate::{effective_h_align, effective_v_align, LayoutResult};
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use std::sync::{Arc, Mutex};

/// 本域负责的内置 tag 清单（供装配层与 catalog 门禁核验）。
pub const DOMAIN_TAGS: &[&str] = &[
    "Button",
    "Link",
    "Icon",
    "Slider",
    "Loading",
    "Notification",
    "Divider",
    "Code",
    "Tooltip",
    "CheckBox",
    "Switch",
    "MouseArea",
    "Badge",
    "Breadcrumb",
    "Steps",
    "Upload",
    "Label",
    "Text",
    "Input",
    "TextInput",
    "InputNumber",
    "TextArea",
    "Textarea",
    "RichEditor",
    "RichText",
    "QrCode",
    "QRCode",
    "Qrcode",
    "Barcode",
    "BarCode",
    "BARCODE",
    "Progress",
    "ProgressBar",
    "Radio",
    "RadioGroup",
];

/// 将本域所有内置 tag 的构造函数登记进 core 全局工厂表（幂等）。
pub fn register() {
    register_widget_factory("Button", construct_button);
    register_widget_factory("Link", construct_link);
    register_widget_factory("Icon", construct_icon);
    register_widget_factory("Slider", construct_slider);
    register_widget_factory("Loading", construct_loading);
    register_widget_factory("Notification", construct_notification);
    register_widget_factory("Divider", construct_divider);
    register_widget_factory("Code", construct_code);
    register_widget_factory("Tooltip", construct_tooltip);
    register_widget_factory("CheckBox", construct_check_box);
    register_widget_factory("Switch", construct_switch);
    register_widget_factory("MouseArea", construct_mouse_area);
    register_widget_factory("Badge", construct_badge);
    register_widget_factory("Breadcrumb", construct_breadcrumb);
    register_widget_factory("Steps", construct_steps);
    register_widget_factory("Upload", construct_upload);
    register_widget_factory("Label", construct_label);
    register_widget_factory("Text", construct_text);
    register_widget_factory("Input", construct_input);
    register_widget_factory("TextInput", construct_text_input);
    register_widget_factory("InputNumber", construct_input_number);
    register_widget_factory("TextArea", construct_text_area);
    register_widget_factory("Textarea", construct_textarea);
    register_widget_factory("RichEditor", construct_rich_editor);
    register_widget_factory("RichText", construct_rich_text);
    register_widget_factory("QrCode", construct_qr_code);
    register_widget_factory("QRCode", construct_qr_code);
    register_widget_factory("Qrcode", construct_qrcode);
    register_widget_factory("Barcode", construct_barcode);
    register_widget_factory("BarCode", construct_bar_code);
    register_widget_factory("BARCODE", construct_barcode);
    register_widget_factory("Progress", construct_progress);
    register_widget_factory("ProgressBar", construct_progress_bar);
    register_widget_factory("Radio", construct_radio);
    register_widget_factory("RadioGroup", construct_radio_group);
}

/// `"Button"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_button(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size");
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut button = huiyu_gui_core::component::widget::button::Button::new(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            button.border_width = border_width;
            button.border_color = border_color;
            if let Some(fs) = font_size {
                button.set_font_size(fs);
            }

            // 语义类型（Element 风格）：type / plain / round / circle。
            // type 为空串时下列属性不产生任何视觉影响（完全沿用主题，零回归）。
            if let Some(t) = get_attr_string(component, "type") {
                button.btn_type = t;
            }
            if let Some(v) = get_attr_bool(component, "plain") {
                button.is_plain = v;
            }
            if let Some(v) = get_attr_bool(component, "round") {
                button.is_round = v;
            }
            if let Some(v) = get_attr_bool(component, "circle") {
                button.is_circle = v;
            }
            // 尺寸预设：size 统一设置 height/font-size/icon/border-radius；
            // 显式 height/font-size/icon-width/icon-height/border-radius 在下方逐个覆盖，保证显式值优先。
            if let Some(s) = get_attr_string(component, "size") {
                button.btn_size = s;
            }
            button.apply_size();
            // type 按钮未显式给 border-radius 时缺省 4px 圆角（对齐 Element 观感）；
            // 未写 type 时保持历史方角（显式 border-radius 依旧优先）。
            // 优先级：显式 border-radius > size 预设（apply_size 已设） > type 兜底。
            if let Some(br) = border_radius {
                button.border_radius = br;
            } else if button.btn_size.is_empty() {
                button.border_radius = if button.btn_type.is_empty() { 0.0 } else { 4.0 };
            }

            if let Some(bg) = get_attr_string(component, "background-color") {
                button.bg_color = Some(bg);
            }
            if let Some(c) = get_attr_string(component, "color") {
                button.text_color = Some(c);
            }
            // 图标：支持仅有图标无文本；构建期解码缓存，绘制尺寸可用 icon-width/height 覆盖。
            if let Some(icon) = get_attr_url(component, "icon") {
                button.set_icon(&icon);
            }
            if let Some(iw) = get_attr_float(component, "icon-width") {
                button.icon_width = iw;
            }
            if let Some(ih) = get_attr_float(component, "icon-height") {
                button.icon_height = ih;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;

                if let Some(color) = pseudo_color(hover_attrs, "background-color") {
                    button.hover_bg_color = Some(color);
                } else if !hover_attrs.contains_key("background-color") {
                    // hover 块存在但未声明 background-color：默认透明，避免回落主题 button_bg_hover
                    // 把自定义/透明底色盖成主题白底（此前须手写 `background-color: transparent` 才能抑制）。
                    button.hover_bg_color = Some("transparent".to_string());
                }
                if let Some(color) = pseudo_color(hover_attrs, "border-color") {
                    button.hover_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(hover_attrs, "color") {
                    button.hover_text_color = Some(color);
                }
            }
            
            // clicked 伪类——点击后锁定的选中态样式，与 :hover 对称。
            if !component.clicked_attributes.is_empty() {
                let clicked_attrs = &component.clicked_attributes;

                if let Some(color) = pseudo_color(clicked_attrs, "background-color") {
                    button.clicked_bg_color = Some(color);
                }
                if let Some(color) = pseudo_color(clicked_attrs, "border-color") {
                    button.clicked_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(clicked_attrs, "color") {
                    button.clicked_text_color = Some(color);
                }
            }

            // pressed 伪类——鼠标按住不放期间的即时态样式，与 :hover/:clicked 对称。
            if !component.pressed_attributes.is_empty() {
                let pressed_attrs = &component.pressed_attributes;

                if let Some(color) = pseudo_color(pressed_attrs, "background-color") {
                    button.pressed_bg_color = Some(color);
                }
                if let Some(color) = pseudo_color(pressed_attrs, "border-color") {
                    button.pressed_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(pressed_attrs, "color") {
                    button.pressed_text_color = Some(color);
                }
            }

            // active 伪类——【当前项选中/激活】态样式（常驻导航层用），与 :hover/:clicked/:pressed 对称。
            if !component.active_attributes.is_empty() {
                let active_attrs = &component.active_attributes;

                if let Some(color) = pseudo_color(active_attrs, "background-color") {
                    button.active_bg_color = Some(color);
                } else if !active_attrs.contains_key("background-color") {
                    // active 块存在但未声明 background-color：默认透明（与 :hover 同口径），
                    // 避免选中态回落主题底色盖住当前项原本背景。
                    button.active_bg_color = Some("transparent".to_string());
                }
                if let Some(color) = pseudo_color(active_attrs, "border-color") {
                    button.active_border_color = Some(color);
                }
                if let Some(color) = pseudo_color(active_attrs, "color") {
                    button.active_text_color = Some(color);
                }
                if let Some(color) = pseudo_color(active_attrs, "active-bar-color") {
                    button.active_bar_color = Some(color);
                }
                if let Some(AttrValue::Number(n, _)) = active_attrs.get("active-bar-width") {
                    button.active_bar_width = *n;
                }
            }

            // 初值与互斥选组：`active: true` 设首帧 active；`active-group`/`active-value` 供 registry 建索引。
            let declared_active = get_attr_bool(component, "active").unwrap_or(false);
            if declared_active {
                button.is_active = true;
            }
            let declared_group = get_attr_string(component, "active-group");
            if let Some(g) = declared_group.clone() {
                button.active_group = Some(g);
            }
            let declared_value = get_attr_string(component, "active-value");
            if let Some(v) = declared_value.clone() {
                button.active_value = Some(v);
            }
            // 声明了选中语义却整条没写 `:active` 块 ⇒ 构建期告警一次。
            // 这类按钮的选中态只能吃框架兜底（primary 底 + on-primary 字），与作者给常态配的样式
            // 多半不是一回事；而改造前**没有任何提示**（的病例「浅灰底 + 白字」全靠
            // 肉眼看截图发现）。去重按 DSL 上稳定的 `text|group|value`：整树重建（resize / 热重载 /
            // hidden 切换）会反复走同一分支，不去重会把日志刷满；id 会随重建翻新，故不用 id。
            if lacks_active_block(component) {
                let key = format!("{}|{}|{}", text, declared_group.as_deref().unwrap_or("-"), declared_value.as_deref().unwrap_or("-"));
                if should_warn_missing_active(&key) {
                    tracing::warn!(
                        "Button(text='{}'{}) 声明了选中态却没写 `:active` 块 ⇒ 选中样式将吃主题兜底\
                         （primary 底色 + on-primary 文字），与常态样式不一致；建议显式声明\
                         `:active {{ background-color: …, color: … }}`",
                        text,
                        declared_group.as_deref().map(|g| format!(", active-group: '{}'", g)).unwrap_or_default()
                    );
                }
            }
            // 禁用态：工厂臂历史遗漏，而 Link/Input/CheckBox 均在此阶段读 `disabled`。
            // 补齐后 DSL `disabled: true` 才真正落到 `is_disabled`——type 的禁用配色
            // 与 handle_click/hover/press 的拦截都依赖该字段。
            if let Some(d) = get_attr_bool(component, "disabled") {
                button.is_disabled = d;
            }

            // 内容两轴对齐（`h-align` / `v-align`）：此前 Button 臂**从未读过**这两个属性，
            // 于是静态写法 `Button { h-align: "left" }` 静默无效，而运行期 `{{}}` 绑定却能用
            // ——因为 `h_align`/`v_align` 是 `String` 字段、走 `BindableWidget` 的类型白名单。
            // 「同一属性一条腿通一条腿断」比两条都断更难查，故在此补上缺的那条腿。
            // 读法与 Label 臂严格同口径：走主引擎 [`effective_h_align`] / [`effective_v_align`]
            // 唯一出口（catalog 门禁③ 的核销表禁止工厂臂另起一份词表去直读该属性名，连注释里
            // 出现带引号的属性名都会被该门禁按子串命中），
            // 顺带让 `gravity`/`align` 双轴简写在本件上也等价生效。
            // 缺省传**空串**：渲染处把空串与不可识别值一并按 center 处理（历史行为），故未写
            // 对齐的既有按钮逐像素不变，而「文本默认居中」这一语义得以保持。
            button.h_align = effective_h_align(component, "");
            button.v_align = effective_v_align(component, "");

            // 四向内边距（padding-left / top / right / bottom，以及 CSS 风格 padding 简写）：
            // 与上面两轴同病——button.rs 的 render 早就按 max(边框宽, 对应 padding) 折算内缘
            // （见该文件 padding_* 字段注释），但本工厂臂从未赋值，于是静态写法静默无效、
            // 而 {{}} 绑定经派生宏却能通。补齐静态腿即让两条腿同口径。
            // 取数一律走主引擎唯一出口 huiyu_gui_ui::tree::locate::get_padding：它已包含
            // 「四边优先、全 0 回落 padding 简写（1~4 值）」、下划线别名与 px 单位换算，
            // 工厂臂再写一份解析即是门禁③ 核销表要防的「两处词表」（该核销表按字面量子串
            // 反向追踪，故此处与上方注释一律不以引号包裹属性名）。
            // 未声明时四值恒 0.0 ⇒ render 的 left_edge/right_edge 落回边框宽 ⇒ 逐像素等于改造前。
            let (pad_l, pad_t, pad_r, pad_b) = huiyu_gui_ui::tree::locate::get_padding(component);
            button.padding_left = pad_l;
            button.padding_top = pad_t;
            button.padding_right = pad_r;
            button.padding_bottom = pad_b;

            tracing::debug!("Created Button: text={}, font_size={:?}, border_width={:?}, border_radius={:?}, h_align={:?}, v_align={:?}, padding=({},{},{},{})", 
                text, font_size, border_width, button.border_radius, button.h_align, button.v_align,
                button.padding_left, button.padding_top, button.padding_right, button.padding_bottom);
            Some(Arc::new(Mutex::new(Box::new(button) as Box<dyn Widget>)))
}

/// `"Link"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_link(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let mut link = huiyu_gui_core::component::widget::link::Link::new(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            link.set_font_size(font_size);
            if let Some(t) = get_attr_string(component, "type") {
                link.link_type = huiyu_gui_core::component::widget::link::LinkType::from_dsl(&t);
            }
            if let Some(u) = get_attr_bool(component, "underline") {
                link.underline = u;
            }
            if let Some(d) = get_attr_bool(component, "disabled") {
                link.set_enabled(!d);
            }
            if let Some(href) = get_attr_string(component, "href") {
                link.href = Some(href);
            }
            if let Some(target) = get_attr_string(component, "target") {
                link.target = Some(target);
            }
            if let Some(icon) = get_attr_string(component, "icon") {
                link.icon = Some(icon);
            }
            if let Some(c) = get_attr_string(component, "color") {
                link.text_color = Some(c);
            }
            tracing::debug!("Created Link: text={}, type={:?}, underline={}", text, link.link_type, link.underline);
            Some(Arc::new(Mutex::new(Box::new(link) as Box<dyn Widget>)))
}

/// `"Icon"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_icon(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut image = huiyu_gui_core::component::widget::image::Image::new(
                layout.x, layout.y, layout.width, layout.height
            );
            image.set_fit(huiyu_gui_core::component::widget::image::ImageFit::Contain);
            if let Some(src) = get_attr_string(component, "src") {
                image.set_src(&src);
            }
            if let Some(fit) = get_attr_string(component, "fit") {
                // 统一词表解析；非法值告警后不动 fit，保留 Icon 的 Contain 默认（原兜底口径）。
                if let Some(f) = huiyu_gui_ui::tree::attr_enum::parse_enum_opt::<huiyu_gui_core::component::widget::image::ImageFit>(
                    &fit, "Icon.fit",
                ) {
                    image.set_fit(f);
                }
            }
            if let Some(radius) = get_attr_float(component, "border-radius") {
                image.set_border_radius(radius);
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                image.background_color = Some(bg);
            }
            if let Some(bc) = get_attr_string(component, "border-color") {
                image.border_color = Some(bc);
            }
            if let Some(t) = get_attr_string(component, "tint") {
                image.set_tint(&t);
            }
            if let Some(raw) = get_attr_string(component, "box-shadow") {
                image.set_box_shadow(&raw);
            }
            if let Some(rot) = get_attr_float(component, "rotate") {
                image.set_rotate(rot);
            }
            tracing::debug!("Created Icon (Image-backed)");
            Some(Arc::new(Mutex::new(Box::new(image) as Box<dyn Widget>)))
}

/// `"Slider"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_slider(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut slider = huiyu_gui_core::component::widget::slider::Slider::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(min) = get_attr_float(component, "min")
                && let Some(max) = get_attr_float(component, "max") {
                    slider.set_range(min, max);
                }
            if let Some(value) = get_attr_float(component, "value") {
                slider.set_value(value);
            }
            if let Some(step) = get_attr_float(component, "step") {
                slider.set_step(step);
            }
            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => slider.set_orientation(huiyu_gui_core::component::widget::common::LayoutDirection::Vertical),
                    _ => slider.set_orientation(huiyu_gui_core::component::widget::common::LayoutDirection::Horizontal),
                }
            }
            if let Some(show_value) = get_attr_bool(component, "show-value") {
                slider.show_value = show_value;
            }
            // 图标切换（正常/悬停/拖拽三种状态，绘制在手柄上）
            if let Some(icon) = get_attr_string(component, "icon") {
                slider.set_icon(&icon);
            }
            if let Some(icon) = get_attr_string(component, "hover-icon") {
                slider.set_hover_icon(&icon);
            }
            if let Some(icon) = get_attr_string(component, "active-icon") {
                slider.set_active_icon(&icon);
            }
            // 滑轨样式设置
            if let Some(color) = get_attr_string(component, "track-color") {
                slider.set_attr("track-color", &color);
            }
            if let Some(color) = get_attr_string(component, "fill-color") {
                slider.set_attr("fill-color", &color);
            }
            if let Some(color) = get_attr_string(component, "handle-color") {
                slider.set_attr("handle-color", &color);
            }
            if let Some(v) = get_attr_float(component, "handle-width") {
                slider.handle_width = v;
            }
            if let Some(v) = get_attr_float(component, "handle-height") {
                slider.handle_height = v;
            }
            if let Some(v) = get_attr_float(component, "track-thickness") {
                slider.track_thickness = v;
            }
            // 区间（双柄）模式：先开启区间（联动上界初值），再按声明覆写上界
            if let Some(on) = get_attr_bool(component, "range") {
                slider.set_range_mode(on);
            }
            if let Some(ev) = get_attr_float(component, "end-value") {
                slider.set_end_value(ev);
            }
            // 样式设置：手柄形状 / 分段刻度 / 区间选中段独立色
            if let Some(shape) = get_attr_string(component, "handle-shape") {
                slider.handle_shape = shape;
            }
            if let Some(marks) = get_attr_bool(component, "show-marks") {
                slider.show_marks = marks;
            }
            if let Some(color) = get_attr_string(component, "range-color") {
                slider.set_attr("range-color", &color);
            }

            tracing::debug!("Created Slider at ({}, {}) size ({}, {}), value={}, range=[{}, {}]",
                layout.x, layout.y, layout.width, layout.height, slider.value, slider.min_value, slider.max_value);
            Some(Arc::new(Mutex::new(Box::new(slider) as Box<dyn Widget>)))
}

/// `"Loading"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_loading(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut loading = huiyu_gui_core::component::widget::loading::Loading::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(size) = get_attr_string(component, "size") {
                match size.to_lowercase().as_str() {
                    "small" | "s" => loading.size = huiyu_gui_core::component::widget::loading::LoadingSize::Small,
                    "large" | "l" => loading.size = huiyu_gui_core::component::widget::loading::LoadingSize::Large,
                    _ => loading.size = huiyu_gui_core::component::widget::loading::LoadingSize::Medium,
                }
            }
            if let Some(text) = get_attr_string(component, "text") {
                loading.set_text(&text);
            }
            if let Some(show_text) = get_attr_bool(component, "show-text") {
                loading.show_text = show_text;
            }
            if let Some(color) = get_attr_color(component, "color") {
                loading.set_color(color);
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                loading.background_color = Some(bg);
            }

            tracing::debug!("Created Loading at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(loading) as Box<dyn Widget>)))
}

/// `"Notification"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_notification(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut notification = huiyu_gui_core::component::widget::notification::Notification::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(title) = get_attr_string(component, "title") {
                notification.title = title;
            }
            if let Some(message) = get_attr_string(component, "message") {
                notification.message = message;
            }
            if let Some(msg_type) = get_attr_string(component, "type") {
                notification.message_type = match msg_type.to_lowercase().as_str() {
                    "warning" | "warn" => huiyu_gui_core::component::widget::common::MessageType::Warning,
                    "error" | "err" => huiyu_gui_core::component::widget::common::MessageType::Error,
                    "success" | "ok" => huiyu_gui_core::component::widget::common::MessageType::Success,
                    _ => huiyu_gui_core::component::widget::common::MessageType::Info,
                };
            }
            if let Some(duration) = get_attr_float(component, "duration") {
                notification.duration_ms = duration as u64;
            }
            if let Some(position) = get_attr_string(component, "position") {
                notification.position = match position.to_lowercase().as_str() {
                    "top-right" | "tr" => huiyu_gui_core::component::widget::notification::NotificationPosition::TopRight,
                    "bottom-right" | "br" => huiyu_gui_core::component::widget::notification::NotificationPosition::BottomRight,
                    "top-left" | "tl" => huiyu_gui_core::component::widget::notification::NotificationPosition::TopLeft,
                    "bottom-left" | "bl" => huiyu_gui_core::component::widget::notification::NotificationPosition::BottomLeft,
                    "top-center" | "tc" => huiyu_gui_core::component::widget::notification::NotificationPosition::TopCenter,
                    "bottom-center" | "bc" => huiyu_gui_core::component::widget::notification::NotificationPosition::BottomCenter,
                    _ => huiyu_gui_core::component::widget::notification::NotificationPosition::TopRight,
                };
            }
            if let Some(show_close) = get_attr_bool(component, "show-close") {
                notification.show_close_button = show_close;
            }
            if let Some(visible) = get_attr_bool(component, "visible") {
                notification.is_visible = visible;
            }

            tracing::debug!("Created Notification at ({}, {}) size ({}, {}), type={:?}, duration={}ms",
                layout.x, layout.y, layout.width, layout.height, notification.message_type, notification.duration_ms);
            Some(Arc::new(Mutex::new(Box::new(notification) as Box<dyn Widget>)))
}

/// `"Divider"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_divider(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut divider = huiyu_gui_core::component::widget::divider::Divider::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => divider.set_orientation(huiyu_gui_core::component::widget::common::LayoutDirection::Vertical),
                    _ => divider.set_orientation(huiyu_gui_core::component::widget::common::LayoutDirection::Horizontal),
                }
            }
            if let Some(style) = get_attr_string(component, "style") {
                match style.to_lowercase().as_str() {
                    "dashed" => divider.set_style(huiyu_gui_core::component::widget::divider::DividerStyle::Dashed),
                    "dotted" => divider.set_style(huiyu_gui_core::component::widget::divider::DividerStyle::Dotted),
                    _ => divider.set_style(huiyu_gui_core::component::widget::divider::DividerStyle::Solid),
                }
            }
            if let Some(color) = get_attr_color(component, "color") {
                divider.set_color(color);
            }
            if let Some(thickness) = get_attr_float(component, "thickness") {
                divider.set_thickness(thickness);
            }
            if let Some(margin) = get_attr_float(component, "margin") {
                divider.set_margin(margin);
            }
            if let Some(text) = get_attr_string(component, "text") {
                divider.set_text(&text);
            }
            // 文字水平位置（left/center/right，默认 center）与距近端偏距
            if let Some(align) = get_attr_string(component, "text-align") {
                divider.set_text_align(&align);
            }
            if let Some(offset) = get_attr_float(component, "text-offset") {
                divider.set_text_offset(offset);
            }
            // 文字字号与颜色（与线条 color 独立），DSL 两条路径口径一致
            if let Some(font_size) = get_attr_float(component, "font-size") {
                divider.set_font_size(font_size);
            }
            if let Some(text_color) = get_attr_color(component, "text-color") {
                divider.set_text_color(text_color);
            }

            tracing::debug!("Created Divider at ({}, {}) size ({}, {}), orientation={:?}",
                layout.x, layout.y, layout.width, layout.height, divider.orientation);
            Some(Arc::new(Mutex::new(Box::new(divider) as Box<dyn Widget>)))
}

/// `"Code"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_code(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut code = huiyu_gui_core::component::widget::code::Code::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(text) = get_attr_string(component, "text")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "code"))
            {
                code.set_text(&text);
            }
            if let Some(lang) = get_attr_string(component, "language")
                .or_else(|| get_attr_string(component, "lang"))
            {
                code.set_language(huiyu_gui_core::component::widget::code::CodeLang::from_dsl(&lang));
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                code.font_size = fs;
            }
            if let Some(lh) = get_attr_float(component, "line-height") {
                code.line_height = lh;
            }
            if let Some(ts) = get_attr_float(component, "tab-size") {
                code.tab_size = (ts as usize).max(1);
            }
            if let Some(v) = get_attr_bool(component, "show-line-numbers") {
                code.show_line_numbers = v;
            }
            if let Some(v) = get_attr_bool(component, "readonly")
                .or_else(|| get_attr_bool(component, "read-only"))
            {
                code.readonly = v;
            }
            if let Some(fam) = get_attr_string(component, "font-family") {
                code.font_family = fam;
            }
            if let Some(c) = get_attr_color(component, "background-color") {
                code.bg = c;
            }
            if let Some(c) = get_attr_color(component, "color") {
                code.fg = c;
            }
            if let Some(c) = get_attr_color(component, "keyword-color") {
                code.keyword_color = c;
            }
            if let Some(c) = get_attr_color(component, "string-color") {
                code.string_color = c;
            }
            if let Some(c) = get_attr_color(component, "comment-color") {
                code.comment_color = c;
            }
            if let Some(c) = get_attr_color(component, "number-color") {
                code.number_color = c;
            }
            if let Some(c) = get_attr_color(component, "type-color") {
                code.type_color = c;
            }
            if let Some(c) = get_attr_color(component, "func-color") {
                code.func_color = c;
            }
            // 当前行底色与选区底色此前仅 `pub` 字段、DSL 写了被忽略——补齐双路径可读。
            if let Some(c) = get_attr_color(component, "current-line-color") {
                code.current_line_color = c;
            }
            if let Some(c) = get_attr_color(component, "selection-color") {
                code.selection_color = c;
            }
            if let Some(c) = get_attr_color(component, "gutter-background-color") {
                code.gutter_bg = c;
            }
            if let Some(c) = get_attr_color(component, "gutter-color") {
                code.gutter_fg = c;
            }
            if let Some(b) = get_attr_bool(component, "word-wrap") {
                code.word_wrap = b;
            }
            if let Some(b) = get_attr_bool(component, "code-completion") {
                code.completion_enabled = b;
            }
            if let Some(b) = get_attr_bool(component, "code-hover-hints") {
                code.hover_hints_enabled = b;
            }
            if let Some(b) = get_attr_bool(component, "breakpoint-gutter") {
                code.breakpoint_gutter = b;
            }
            if let Some(b) = get_attr_bool(component, "double-click-select-line")
                .or_else(|| get_attr_bool(component, "select-line-on-double-click"))
            {
                code.double_click_selects_line = b;
            }
            tracing::debug!("Created Code lang={:?} size ({}, {})", code.lang, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(code) as Box<dyn Widget>)))
}

/// `"Tooltip"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_tooltip(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut tooltip = huiyu_gui_core::component::widget::tooltip::Tooltip::new();
            tooltip.x = layout.x;
            tooltip.y = layout.y;
            tooltip.target_width = layout.width;
            tooltip.target_height = layout.height;

            if let Some(text) = get_attr_string(component, "text") {
                tooltip.text = text;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                tooltip.direction = huiyu_gui_core::component::widget::tooltip::TooltipDirection::from_dsl(&direction);
            }
            if let Some(delay) = get_attr_float(component, "delay") {
                tooltip.delay_ms = delay as u64;
            }
            if let Some(gap) = get_attr_float(component, "gap") {
                tooltip.gap = gap;
            }
            if let Some(max_width) = get_attr_float(component, "max-width") {
                tooltip.max_width = max_width;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                tooltip.font_size = font_size;
            }
            // 气泡本体样式：此前工厂臂只读了 text/direction/delay/gap/max-width/font-size，
            // 背景/边框/文字/箭头/圆角/字重全部写死，DSL 一个都配不上。
            if let Some(c) = get_attr_color(component, "bg-color") {
                tooltip.bg_color = c;
            }
            if let Some(c) = get_attr_color(component, "border-color") {
                tooltip.border_color = c;
            }
            if let Some(c) = get_attr_color(component, "text-color") {
                tooltip.text_color = c;
            }
            // arrow-color 不写则保持 None，渲染时跟随 bg-color（见 Tooltip::plan）
            if let Some(c) = get_attr_color(component, "arrow-color") {
                tooltip.arrow_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "border-width") {
                tooltip.border_width = w.max(0.0);
            }
            if let Some(r) = get_attr_float(component, "border-radius") {
                tooltip.border_radius = r.max(0.0);
            }
            if let Some(a) = get_attr_float(component, "arrow-size") {
                tooltip.arrow_size = a.max(0.0);
            }
            // 布尔量双读：兼容词法 Bool 与字符串写法（与 DatePicker 的 range 同款）
            if let Some(s) = get_attr_string(component, "show-arrow") {
                tooltip.show_arrow = !(s == "false" || s == "0");
            } else if let Some(b) = get_attr_bool(component, "show-arrow") {
                tooltip.show_arrow = b;
            }
            if let Some(f) = get_attr_string(component, "font-family") {
                tooltip.font_family = f;
            }
            if let Some(w) = get_attr_string(component, "font-weight") {
                tooltip.font_weight = huiyu_gui_core::component::widget::tooltip::parse_font_weight(&w);
            }
            if let Some(p) = get_attr_float(component, "padding-h") {
                tooltip.padding_h = p.max(0.0);
            }
            if let Some(p) = get_attr_float(component, "padding-v") {
                tooltip.padding_v = p.max(0.0);
            }
            // 可见目标框：设置 background-color 后把悬停锚点区域画出来（否则不可见用户不知在哪悬停）
            if let Some(bg) = get_attr_color(component, "background-color") {
                tooltip.target_bg_color = Some(bg);
            }
            if let Some(tt) = get_attr_string(component, "target-text") {
                tooltip.target_text = tt;
            }
            if let Some(tc) = get_attr_color(component, "target-text-color") {
                tooltip.target_text_color = tc;
            }

            tracing::debug!("Created Tooltip at ({}, {}) size ({}, {}), direction={:?}",
                layout.x, layout.y, layout.width, layout.height, tooltip.direction);
            Some(Arc::new(Mutex::new(Box::new(tooltip) as Box<dyn Widget>)))
}

/// `"CheckBox"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_check_box(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let checked = get_attr_bool(component, "checked").unwrap_or(false);
            let font_size = get_attr_float(component, "font-size").unwrap_or(16.0);
            let font_family = get_attr_string(component, "font-family").unwrap_or_else(|| "微软雅黑".to_string());
            let font_weight = get_attr_string(component, "font-weight").unwrap_or_else(|| "normal".to_string());
            let size_str = get_attr_string(component, "size").unwrap_or_else(|| "medium".to_string());
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            let disabled = get_attr_bool(component, "disabled").unwrap_or(false);
            
            let mut checkbox = huiyu_gui_core::component::widget::check_box::CheckBox::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            checkbox.checked = checked;
            checkbox.font_size = font_size;
            checkbox.font_family = font_family;
            checkbox.font_weight = font_weight;
            checkbox.size = huiyu_gui_core::component::widget::check_box::CheckBoxSize::from_dsl(&size_str);
            checkbox.border_width = border_width;
            checkbox.border_color = border_color;
            checkbox.border_radius = border_radius.unwrap_or(0.0);
            checkbox.is_disabled = disabled;
            if let Some(c) = get_attr_string(component, "color") {
                checkbox.color = Some(c);
            }
            
            tracing::debug!("Created CheckBox: text={}, checked={}, font_size={}, size={}, disabled={}, border_width={:?}, border_radius={}",
                text, checked, font_size, size_str, disabled, border_width, checkbox.border_radius);
            Some(Arc::new(Mutex::new(Box::new(checkbox) as Box<dyn Widget>)))
}

/// `"Switch"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_switch(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let checked = get_attr_bool(component, "checked").unwrap_or(false);

            let mut switch = huiyu_gui_core::component::widget::switch::Switch::new(
                layout.x, layout.y, layout.width, layout.height
            );
            switch.checked = checked;

            if let Some(color_str) = get_attr_string(component, "color")
                && let Some(color) = parse_color(&color_str) {
                    switch.active_color = Some(color);
                }
            // 关态轨道色 / 标签文字色
            if let Some(color) = get_attr_color(component, "inactive-color") {
                switch.inactive_color = Some(color);
            }
            if let Some(color) = get_attr_color(component, "text-color") {
                switch.text_color = Some(color);
            }
            // 两侧标签文字（开态右、关态左，随状态只显示一侧；开 inline-text 则画在胶囊内部）
            if let Some(t) = get_attr_string(component, "active-text") {
                switch.set_active_text(&t);
            }
            if let Some(t) = get_attr_string(component, "inactive-text") {
                switch.set_inactive_text(&t);
            }
            // 内联文字模式：同一对 active/inactive-text 改画在胶囊**内部**、与滑块分居两侧
            // （`inline-prompt` 为 Element 风格别名）。
            if let Some(inline) = get_attr_bool(component, "inline-text")
                .or_else(|| get_attr_bool(component, "inline-prompt")) {
                switch.inline_text = inline;
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                switch.font_size = font_size;
            }
            // 自适应宽度：`width` 缺省或写 `wrap_content` 时，内联胶囊按文字实测宽度撑开
            // （布局侧的估算只保证兄弟件不重叠，最终以渲染实测为准，避免估算偏差导致误截断）。
            switch.auto_width = matches!(
                component.attributes.get("width"),
                None | Some(AttrValue::WrapContent)
            );
            // 两侧外部标签图片（需解码，走带加载的 setter）
            if let Some(p) = get_attr_string(component, "active-image") {
                switch.set_active_image(&p);
            }
            if let Some(p) = get_attr_string(component, "inactive-image") {
                switch.set_inactive_image(&p);
            }

            tracing::debug!("Created Switch: checked={}, color={:?}", checked, switch.active_color);
            Some(Arc::new(Mutex::new(Box::new(switch) as Box<dyn Widget>)))
}

/// `"MouseArea"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_mouse_area(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut area = huiyu_gui_core::component::widget::mouse_area::MouseArea::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                area.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                area.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                area.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                area.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                area.border_radius = border_radius;
            }
            if let Some(enabled) = get_attr_bool(component, "enabled") {
                area.enabled = enabled;
            }
            if let Some(hover) = get_attr_bool(component, "hover-enabled") {
                area.hover_enabled = hover;
            }
            if let Some(btns) = get_attr_string(component, "accepted-buttons") {
                area.accepted_buttons = btns;
            }
            if let Some(throttle) = get_attr_float(component, "event-throttle") {
                area.event_throttle_ms = throttle.max(0.0) as u64;
            }
            tracing::debug!("Created MouseArea at ({}, {}) size ({}, {}), enabled={}, hover={}",
                layout.x, layout.y, layout.width, layout.height, area.enabled, area.hover_enabled);
            Some(Arc::new(Mutex::new(Box::new(area) as Box<dyn Widget>)))
}

/// `"Badge"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_badge(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut badge = huiyu_gui_core::component::widget::badge::Badge::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(value) = get_attr_string(component, "value") {
                badge.value = value;
            }
            if let Some(max) = get_attr_float(component, "max") {
                badge.max = Some(max as i64);
            }
            if let Some(is_dot) = get_attr_bool(component, "is-dot") {
                badge.is_dot = is_dot;
            }
            if let Some(hidden) = get_attr_bool(component, "hidden") {
                badge.hidden = hidden;
            }
            if let Some(badge_type) = get_attr_string(component, "type") {
                badge.badge_type = badge_type;
            }
            if let Some(show_zero) = get_attr_bool(component, "show-zero") {
                badge.show_zero = show_zero;
            }
            if let Some(color) = get_attr_color(component, "color") {
                badge.color = Some(color);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                badge.font_size = font_size;
            }
            // 自定义展示内容：前后缀文本、定位角、偏移、文字色、描边
            if let Some(prefix) = get_attr_string(component, "prefix") {
                badge.prefix = prefix;
            }
            if let Some(suffix) = get_attr_string(component, "suffix") {
                badge.suffix = suffix;
            }
            if let Some(corner) = get_attr_string(component, "corner") {
                badge.corner = corner;
            }
            if let Some(ox) = get_attr_float(component, "offset-x") {
                badge.offset_x = ox;
            }
            if let Some(oy) = get_attr_float(component, "offset-y") {
                badge.offset_y = oy;
            }
            if let Some(tc) = get_attr_color(component, "text-color") {
                badge.text_color = Some(tc);
            }
            if let Some(bc) = get_attr_color(component, "border-color") {
                badge.border_color = Some(bc);
            }
            if let Some(bw) = get_attr_float(component, "border-width") {
                badge.border_width = bw;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                badge.background_color = Some(bg);
            }

            // 子组件由 Badge 内部创建并渲染（不进入 WidgetRegistry），
            // 保证"先画内容、后画徽标标记"的 z-order；子树整体递归收集
            // `child_dsl_ids` 与 `children` 按索引对齐：内容子件不进主注册表，
            // 「按 DSL id 取值」的通道只能靠宿主自述 ⇒ 建件时一并旁挂模板上声明的 `id:`。
            let mut children = Vec::new();
            let mut child_dsl_ids = Vec::new();
            for (child_component, child_layout) in component.children.iter().zip(layout.children.iter()) {
                collect_badge_children(child_component, child_layout, dpi, &mut children, &mut child_dsl_ids);
            }
            badge.set_children(children, child_dsl_ids);

            tracing::debug!("Created Badge at ({}, {}) size ({}, {}), value={:?}, is_dot={}, children={}",
                layout.x, layout.y, layout.width, layout.height, badge.value, badge.is_dot,
                badge.content_count());
            Some(Arc::new(Mutex::new(Box::new(badge) as Box<dyn Widget>)))
}

/// `"Breadcrumb"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_breadcrumb(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::breadcrumb::Breadcrumb;
            let mut bc = Breadcrumb::new(layout.x, layout.y);
            bc.widget_width = layout.width.max(200.0);
            bc.widget_height = if layout.height > 1.0 { layout.height } else { 30.0 };
            if let Some(sep) = get_attr_string(component, "separator") {
                bc.set_separator(&sep);
            }
            for child in &component.children {
                if child.tag == "BreadcrumbItem" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    let href = get_attr_string(child, "href");
                    if !label.is_empty() {
                        bc.add_item(&label, href.as_deref());
                    }
                }
            }
            tracing::debug!("Created Breadcrumb with {} items", bc.get_item_count());
            Some(Arc::new(Mutex::new(Box::new(bc) as Box<dyn Widget>)))
}

/// `"Steps"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_steps(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::steps::Steps;
            let mut steps = Steps::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 80.0 });
            for child in &component.children {
                if child.tag == "Step" {
                    let label = get_attr_string(child, "label").unwrap_or_default();
                    if !label.is_empty() {
                        steps.add_step(&label);
                    }
                }
            }
            if let Some(cur) = get_attr_float(component, "current") {
                steps.go_to_step(cur as usize);
            }
            Some(Arc::new(Mutex::new(Box::new(steps) as Box<dyn Widget>)))
}

/// `"Upload"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_upload(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::upload::UploadComponent;
            let mut up = UploadComponent::new(
                layout.x, layout.y,
                layout.width.max(200.0),
                if layout.height > 1.0 { layout.height } else { 120.0 },
            );
            if let Some(mf) = get_attr_float(component, "max-files") {
                up.max_files = mf as usize;
            }
            if let Some(accept) = get_attr_string(component, "accept") {
                let exts: Vec<&str> = accept.split(',').map(|s| s.trim()).collect();
                up.set_allowed_extensions(exts);
            }
            // §84 配色可覆写（默认即原内置深色方案）
            if let Some(c) = get_attr_color(component, "bg-color") { up.bg_color = c; }
            if let Some(c) = get_attr_color(component, "bg-hover-color") { up.bg_hover_color = c; }
            if let Some(c) = get_attr_color(component, "border-color") { up.border_color = c; }
            if let Some(c) = get_attr_color(component, "border-active-color") { up.border_active_color = c; }
            if let Some(c) = get_attr_color(component, "icon-color") { up.icon_color = c; }
            if let Some(c) = get_attr_color(component, "icon-hover-color") { up.icon_hover_color = c; }
            if let Some(c) = get_attr_color(component, "hint-color") { up.hint_color = c; }
            Some(Arc::new(Mutex::new(Box::new(up) as Box<dyn Widget>)))
}

/// `"Label"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_label(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let color = get_attr_color(component, "color").unwrap_or(huiyu_gui_core::theme::get_theme().label_text_color);
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut label = huiyu_gui_core::component::widget::label::Label::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            label.set_font_size(font_size);
            label.set_color(color);
            label.border_width = border_width;
            label.border_color = border_color;
            label.border_radius = border_radius.unwrap_or(0.0);

            // 多行/自动换行开关：为 true 时按控件宽度对文本软换行（见 Label::render_multiline）。
            if let Some(multiline) = get_attr_bool(component, "multiline") {
                label.multiline = multiline;
            }

            // 多行行高：`line-height`（兼容下划线写法）。缺省 0 → 自动 `font_size + 4.0`；
            // 显式值同时参与渲染侧与布局估算侧（同源，见 Label::effective_line_height），
            // 用于长描述需要更大/更紧行距时撑开或收紧 wrap_content 盒高。
            if let Some(lh) = get_attr_float(component, "line-height").or_else(|| get_attr_float(component, "line_height")) {
                label.set_line_height(lh);
            }

            // 字距（advice §8）：`letter-spacing`（兼容下划线写法）。渲染侧逐字符推进，
            // 布局侧同步计入 wrap_content 宽（locate::calculate_content_size_with_context）。
            if let Some(ls) = get_attr_float(component, "letter-spacing").or_else(|| get_attr_float(component, "letter_spacing")) {
                label.set_letter_spacing(ls);
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                label.set_background_style(bg_color);
            }
            
            // 文字对齐取自主引擎**同一出口**（[`effective_h_align`] / [`effective_v_align`]，
            // 词表唯一来源 `locate.rs::gravity_pair`）： 定案 `gravity`/`align` 是
            // `h-align`+`v-align` 的双轴简写，此前这里只认逐轴声明，写 `gravity: center` 的
            // Label 文字仍贴左上——简写与逐轴不等价，正是「登记了但没人消费」的形态。
            // 回落档传**空串**：本控件的缺省方位由 `Label::DEFAULT_H_ALIGN` / `DEFAULT_V_ALIGN`
            // 单点决定（未声明 → `from_keyword("")` 返 None → 落到常量），要改默认只改常量、
            // 不必再来动工厂臂——那正是「缺省方位写两遍、日后漂移」的来源。
            // 布局轴（子件在容器里的落位）缺省是 left/top，与文本轴刻意分开——容器对齐只管
            // 「件放在盒子哪一侧」，不顺带决定「件内的字怎么排」。
            // 方位词 → 枚举的折算收在 `Label::resolve_align` 单点，此处不再各写一份词表。
            let (h_align, v_align) = huiyu_gui_core::component::widget::label::Label::resolve_align(
                &effective_h_align(component, ""),
                &effective_v_align(component, ""),
            );
            label.set_h_align(h_align);
            label.set_v_align(v_align);

            // M35 文本方向（DSL 静态腿）：`text-direction: ltr|rtl`。缺省 `Ltr` 零回归，
            // `direction` 这个名字已被「朝向」语义占用（Splitter/Tooltip 等），故另起此名。
            // 运行期 `{{}}` 绑定腿在 `Label::set_attr` 的 `text-direction` 分支，两处同源。
            if let Some(dir) = get_attr_string(component, "text-direction")
                .or_else(|| get_attr_string(component, "text_direction"))
            {
                label.set_text_direction(
                    huiyu_gui_core::component::widget::label::TextDirection::from_keyword(&dir),
                );
            }

            // 内容驱动轴：把「这一轴的盒尺寸是 wrap_content 撑出来的」这件事从 DSL 带到
            // 控件上。缺这两个位，运行期改文本（`set_text` / `text: {{字段}}` 绑定）就不知道
            // 自己能不能改写盒尺寸 —— 盒宽停在建件时那次布局量出的值，文字变长后越出自身盒
            // （并盖住兄弟）、变短后盒内留一大片空白（见 `Label::remeasure_content`）。
            // 位置必须在所有字形度量属性（font-size / letter-spacing / line-height /
            // multiline）**之后**：建件期的盒尺寸以布局层算好的 `layout.width/height`（含
            // padding/margin）为准，先挂标志会被那些 setter 触发一次「不含 padding」的重算
            // 而把它覆盖掉。只认 `AttrValue::WrapContent`：定长 / 百分比 / match_parent 的轴
            // 归布局所有，控件不得改写。
            label.auto_width = matches!(component.attributes.get("width"), Some(AttrValue::WrapContent));
            label.auto_height = matches!(component.attributes.get("height"), Some(AttrValue::WrapContent));
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    label.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("color") {
                    label.hover_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Label: text={}, font_size={}, h_align={:?}, v_align={:?}, border_width={:?}, border_radius={:?}", 
                text, font_size, label.h_align, label.v_align, border_width, label.border_radius);
            Some(Arc::new(Mutex::new(Box::new(label) as Box<dyn Widget>)))
}

/// `"Text"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_text(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let color = get_attr_color(component, "color").unwrap_or(huiyu_gui_core::theme::get_theme().label_text_color);
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut label = huiyu_gui_core::component::widget::label::Label::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            label.set_font_size(font_size);
            label.set_color(color);
            label.border_width = border_width;
            label.border_color = border_color;
            label.border_radius = border_radius.unwrap_or(0.0);

            // 多行/自动换行开关：为 true 时按控件宽度对文本软换行（见 Label::render_multiline）。
            if let Some(multiline) = get_attr_bool(component, "multiline") {
                label.multiline = multiline;
            }

            // 多行行高：`line-height`（兼容下划线写法）。缺省 0 → 自动 `font_size + 4.0`；
            // 显式值同时参与渲染侧与布局估算侧（同源，见 Label::effective_line_height），
            // 用于长描述需要更大/更紧行距时撑开或收紧 wrap_content 盒高。
            if let Some(lh) = get_attr_float(component, "line-height").or_else(|| get_attr_float(component, "line_height")) {
                label.set_line_height(lh);
            }

            // 字距（advice §8）：`letter-spacing`（兼容下划线写法）。渲染侧逐字符推进，
            // 布局侧同步计入 wrap_content 宽（locate::calculate_content_size_with_context）。
            if let Some(ls) = get_attr_float(component, "letter-spacing").or_else(|| get_attr_float(component, "letter_spacing")) {
                label.set_letter_spacing(ls);
            }

            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                label.set_background_style(bg_color);
            }
            
            // 文字对齐取自主引擎**同一出口**（[`effective_h_align`] / [`effective_v_align`]，
            // 词表唯一来源 `locate.rs::gravity_pair`）： 定案 `gravity`/`align` 是
            // `h-align`+`v-align` 的双轴简写，此前这里只认逐轴声明，写 `gravity: center` 的
            // Label 文字仍贴左上——简写与逐轴不等价，正是「登记了但没人消费」的形态。
            // 回落档传**空串**：本控件的缺省方位由 `Label::DEFAULT_H_ALIGN` / `DEFAULT_V_ALIGN`
            // 单点决定（未声明 → `from_keyword("")` 返 None → 落到常量），要改默认只改常量、
            // 不必再来动工厂臂——那正是「缺省方位写两遍、日后漂移」的来源。
            // 布局轴（子件在容器里的落位）缺省是 left/top，与文本轴刻意分开——容器对齐只管
            // 「件放在盒子哪一侧」，不顺带决定「件内的字怎么排」。
            // 方位词 → 枚举的折算收在 `Label::resolve_align` 单点，此处不再各写一份词表。
            let (h_align, v_align) = huiyu_gui_core::component::widget::label::Label::resolve_align(
                &effective_h_align(component, ""),
                &effective_v_align(component, ""),
            );
            label.set_h_align(h_align);
            label.set_v_align(v_align);

            // M35 文本方向（DSL 静态腿）：`text-direction: ltr|rtl`。缺省 `Ltr` 零回归，
            // `direction` 这个名字已被「朝向」语义占用（Splitter/Tooltip 等），故另起此名。
            // 运行期 `{{}}` 绑定腿在 `Label::set_attr` 的 `text-direction` 分支，两处同源。
            if let Some(dir) = get_attr_string(component, "text-direction")
                .or_else(|| get_attr_string(component, "text_direction"))
            {
                label.set_text_direction(
                    huiyu_gui_core::component::widget::label::TextDirection::from_keyword(&dir),
                );
            }

            // 内容驱动轴：把「这一轴的盒尺寸是 wrap_content 撑出来的」这件事从 DSL 带到
            // 控件上。缺这两个位，运行期改文本（`set_text` / `text: {{字段}}` 绑定）就不知道
            // 自己能不能改写盒尺寸 —— 盒宽停在建件时那次布局量出的值，文字变长后越出自身盒
            // （并盖住兄弟）、变短后盒内留一大片空白（见 `Label::remeasure_content`）。
            // 位置必须在所有字形度量属性（font-size / letter-spacing / line-height /
            // multiline）**之后**：建件期的盒尺寸以布局层算好的 `layout.width/height`（含
            // padding/margin）为准，先挂标志会被那些 setter 触发一次「不含 padding」的重算
            // 而把它覆盖掉。只认 `AttrValue::WrapContent`：定长 / 百分比 / match_parent 的轴
            // 归布局所有，控件不得改写。
            label.auto_width = matches!(component.attributes.get("width"), Some(AttrValue::WrapContent));
            label.auto_height = matches!(component.attributes.get("height"), Some(AttrValue::WrapContent));
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    label.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("color") {
                    label.hover_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Label: text={}, font_size={}, h_align={:?}, v_align={:?}, border_width={:?}, border_radius={:?}", 
                text, font_size, label.h_align, label.v_align, border_width, label.border_radius);
            Some(Arc::new(Mutex::new(Box::new(label) as Box<dyn Widget>)))
}

/// `"Input"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_input(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut input = huiyu_gui_core::component::widget::input::Input::new();
            input.x = layout.x;
            input.y = layout.y;
            input.width = layout.width;
            input.height = layout.height;
            
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                input.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                input.set_text(&value);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                input.font_size = font_size;
            }
            
            if let Some(prefix_icon) = get_attr_url(component, "prefix-icon") {
                input.prefix_icon = Some(prefix_icon);
            }
            if let Some(width) = get_attr_float(component, "prefix-icon-width") {
                input.prefix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "prefix-icon-height") {
                input.prefix_icon_height = height;
            }
            
            if let Some(suffix_icon) = get_attr_url(component, "suffix-icon") {
                input.suffix_icon = Some(suffix_icon);
            }
            if let Some(width) = get_attr_float(component, "suffix-icon-width") {
                input.suffix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "suffix-icon-height") {
                input.suffix_icon_height = height;
            }
            
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                input.is_clearable = clearable;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                input.is_readonly = readonly;
            }
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                input.is_disabled = disabled;
            }
            // focused：声明式初始聚焦（如内联编辑条的 `focused: {{rename_focused}}`）。
            // 建件期烘成 Bool 后在此落值，主表 Input 与浮层内容子件语义一致。
            if let Some(focused) = get_attr_bool(component, "focused") {
                input.set_focused(focused);
            }
            if let Some(password) = get_attr_bool(component, "password") {
                input.is_password = password;
            }
            // show-password：是否以明文呈现（初始态）；show-password-icon：是否显示右侧切换按钮（眼睛）。
            if let Some(revealed) = get_attr_bool(component, "show-password") {
                input.password_revealed = revealed;
            }
            if let Some(show_icon) = get_attr_bool(component, "show-password-icon") {
                input.show_password_icon = show_icon;
            }
            // 眼睛显隐图标可自定义字形（文本/emoji），明文/密文两态分别可配；未配置则回退内置程序化眼睛。
            if let Some(icon) = get_attr_string(component, "password-hidden-icon") {
                input.password_hidden_icon = Some(icon);
            }
            if let Some(icon) = get_attr_string(component, "password-visible-icon") {
                input.password_visible_icon = Some(icon);
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                input.maxlength = Some(maxlength as usize);
            }
            if let Some(minlength) = get_attr_float(component, "minlength") {
                input.minlength = Some(minlength as usize);
            }

            if let Some(border_width) = get_attr_float(component, "border-width") {
                input.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                input.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                input.border_radius = border_radius;
            }

            if let Some(bg) = get_attr_color_style(component, "background-color") {
                input.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                input.foreground_color = fg;
            }
            if let Some(pc) = get_attr_color(component, "placeholder-font-color") {
                input.placeholder_color = pc;
            }
            if let Some(pfs) = get_attr_float(component, "placeholder-font-size") {
                input.placeholder_font_size = pfs;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    input.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    input.hover_border_color = Some(color.clone());
                }
            }

            // ===== InputNumber：数字步进模式（复用 Input，仅追加数值约束与步进按钮）=====
            if component.tag == "InputNumber" {
                input.is_number = true;
                input.controls = get_attr_bool(component, "controls").unwrap_or(true);
                // 数值属性：兼容 Number 与字符串（如负数 "-10"）两种写法
                let num = |key: &str| -> Option<f64> {
                    get_attr_float(component, key)
                        .map(|v| v as f64)
                        .or_else(|| get_attr_string(component, key).and_then(|s| s.trim().parse::<f64>().ok()))
                };
                if let Some(v) = num("min") { input.min = v; }
                if let Some(v) = num("max") { input.max = v; }
                if let Some(v) = num("step") && v != 0.0 { input.step = v; }
                if let Some(v) = num("precision") { input.precision = Some(v as usize); }
                if let Some(v) = get_attr_string(component, "controls-position") { input.controls_position = v; }
                // value 以 Number 书写时（get_attr_string 不识别 Number），补一次数值读取
                if input.text.is_empty()
                    && let Some(v) = num("value") { input.set_text_number(v); }
                // 归一化初值到 [min,max] 并按精度格式化
                input.normalize_number();
                // 计算步进按钮宽度并把其占位预留进内边距（文本/光标/命中判定自动避让）
                let bw = input.height.clamp(24.0, 40.0);
                input.step_button_width = bw;
                if input.controls {
                    if input.controls_position == "right" {
                        input.padding_right += bw;
                    } else {
                        input.padding_left += bw;
                        input.padding_right += bw;
                    }
                }
                // 数字框默认无占位文案（除非显式配置）
                if input.placeholder == "Enter text..." {
                    input.placeholder.clear();
                }
            }
            
            tracing::debug!("Created Input: placeholder={:?}, prefix_icon={:?}, suffix_icon={:?}, clearable={}, readonly={}, border_width={:?}, border_radius={}", 
                           input.placeholder, input.prefix_icon, input.suffix_icon, input.is_clearable, input.is_readonly, input.border_width, input.border_radius);
            Some(Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)))
}

/// `"TextInput"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_text_input(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut input = huiyu_gui_core::component::widget::input::Input::new();
            input.x = layout.x;
            input.y = layout.y;
            input.width = layout.width;
            input.height = layout.height;
            
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                input.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                input.set_text(&value);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                input.font_size = font_size;
            }
            
            if let Some(prefix_icon) = get_attr_url(component, "prefix-icon") {
                input.prefix_icon = Some(prefix_icon);
            }
            if let Some(width) = get_attr_float(component, "prefix-icon-width") {
                input.prefix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "prefix-icon-height") {
                input.prefix_icon_height = height;
            }
            
            if let Some(suffix_icon) = get_attr_url(component, "suffix-icon") {
                input.suffix_icon = Some(suffix_icon);
            }
            if let Some(width) = get_attr_float(component, "suffix-icon-width") {
                input.suffix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "suffix-icon-height") {
                input.suffix_icon_height = height;
            }
            
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                input.is_clearable = clearable;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                input.is_readonly = readonly;
            }
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                input.is_disabled = disabled;
            }
            // focused：声明式初始聚焦（如内联编辑条的 `focused: {{rename_focused}}`）。
            // 建件期烘成 Bool 后在此落值，主表 Input 与浮层内容子件语义一致。
            if let Some(focused) = get_attr_bool(component, "focused") {
                input.set_focused(focused);
            }
            if let Some(password) = get_attr_bool(component, "password") {
                input.is_password = password;
            }
            // show-password：是否以明文呈现（初始态）；show-password-icon：是否显示右侧切换按钮（眼睛）。
            if let Some(revealed) = get_attr_bool(component, "show-password") {
                input.password_revealed = revealed;
            }
            if let Some(show_icon) = get_attr_bool(component, "show-password-icon") {
                input.show_password_icon = show_icon;
            }
            // 眼睛显隐图标可自定义字形（文本/emoji），明文/密文两态分别可配；未配置则回退内置程序化眼睛。
            if let Some(icon) = get_attr_string(component, "password-hidden-icon") {
                input.password_hidden_icon = Some(icon);
            }
            if let Some(icon) = get_attr_string(component, "password-visible-icon") {
                input.password_visible_icon = Some(icon);
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                input.maxlength = Some(maxlength as usize);
            }
            if let Some(minlength) = get_attr_float(component, "minlength") {
                input.minlength = Some(minlength as usize);
            }

            if let Some(border_width) = get_attr_float(component, "border-width") {
                input.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                input.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                input.border_radius = border_radius;
            }

            if let Some(bg) = get_attr_color_style(component, "background-color") {
                input.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                input.foreground_color = fg;
            }
            if let Some(pc) = get_attr_color(component, "placeholder-font-color") {
                input.placeholder_color = pc;
            }
            if let Some(pfs) = get_attr_float(component, "placeholder-font-size") {
                input.placeholder_font_size = pfs;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    input.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    input.hover_border_color = Some(color.clone());
                }
            }

            // ===== InputNumber：数字步进模式（复用 Input，仅追加数值约束与步进按钮）=====
            if component.tag == "InputNumber" {
                input.is_number = true;
                input.controls = get_attr_bool(component, "controls").unwrap_or(true);
                // 数值属性：兼容 Number 与字符串（如负数 "-10"）两种写法
                let num = |key: &str| -> Option<f64> {
                    get_attr_float(component, key)
                        .map(|v| v as f64)
                        .or_else(|| get_attr_string(component, key).and_then(|s| s.trim().parse::<f64>().ok()))
                };
                if let Some(v) = num("min") { input.min = v; }
                if let Some(v) = num("max") { input.max = v; }
                if let Some(v) = num("step") && v != 0.0 { input.step = v; }
                if let Some(v) = num("precision") { input.precision = Some(v as usize); }
                if let Some(v) = get_attr_string(component, "controls-position") { input.controls_position = v; }
                // value 以 Number 书写时（get_attr_string 不识别 Number），补一次数值读取
                if input.text.is_empty()
                    && let Some(v) = num("value") { input.set_text_number(v); }
                // 归一化初值到 [min,max] 并按精度格式化
                input.normalize_number();
                // 计算步进按钮宽度并把其占位预留进内边距（文本/光标/命中判定自动避让）
                let bw = input.height.clamp(24.0, 40.0);
                input.step_button_width = bw;
                if input.controls {
                    if input.controls_position == "right" {
                        input.padding_right += bw;
                    } else {
                        input.padding_left += bw;
                        input.padding_right += bw;
                    }
                }
                // 数字框默认无占位文案（除非显式配置）
                if input.placeholder == "Enter text..." {
                    input.placeholder.clear();
                }
            }
            
            tracing::debug!("Created Input: placeholder={:?}, prefix_icon={:?}, suffix_icon={:?}, clearable={}, readonly={}, border_width={:?}, border_radius={}", 
                           input.placeholder, input.prefix_icon, input.suffix_icon, input.is_clearable, input.is_readonly, input.border_width, input.border_radius);
            Some(Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)))
}

/// `"InputNumber"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_input_number(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut input = huiyu_gui_core::component::widget::input::Input::new();
            input.x = layout.x;
            input.y = layout.y;
            input.width = layout.width;
            input.height = layout.height;
            
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                input.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                input.set_text(&value);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                input.font_size = font_size;
            }
            
            if let Some(prefix_icon) = get_attr_url(component, "prefix-icon") {
                input.prefix_icon = Some(prefix_icon);
            }
            if let Some(width) = get_attr_float(component, "prefix-icon-width") {
                input.prefix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "prefix-icon-height") {
                input.prefix_icon_height = height;
            }
            
            if let Some(suffix_icon) = get_attr_url(component, "suffix-icon") {
                input.suffix_icon = Some(suffix_icon);
            }
            if let Some(width) = get_attr_float(component, "suffix-icon-width") {
                input.suffix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "suffix-icon-height") {
                input.suffix_icon_height = height;
            }
            
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                input.is_clearable = clearable;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                input.is_readonly = readonly;
            }
            if let Some(disabled) = get_attr_bool(component, "disabled") {
                input.is_disabled = disabled;
            }
            // focused：声明式初始聚焦（如内联编辑条的 `focused: {{rename_focused}}`）。
            // 建件期烘成 Bool 后在此落值，主表 Input 与浮层内容子件语义一致。
            if let Some(focused) = get_attr_bool(component, "focused") {
                input.set_focused(focused);
            }
            if let Some(password) = get_attr_bool(component, "password") {
                input.is_password = password;
            }
            // show-password：是否以明文呈现（初始态）；show-password-icon：是否显示右侧切换按钮（眼睛）。
            if let Some(revealed) = get_attr_bool(component, "show-password") {
                input.password_revealed = revealed;
            }
            if let Some(show_icon) = get_attr_bool(component, "show-password-icon") {
                input.show_password_icon = show_icon;
            }
            // 眼睛显隐图标可自定义字形（文本/emoji），明文/密文两态分别可配；未配置则回退内置程序化眼睛。
            if let Some(icon) = get_attr_string(component, "password-hidden-icon") {
                input.password_hidden_icon = Some(icon);
            }
            if let Some(icon) = get_attr_string(component, "password-visible-icon") {
                input.password_visible_icon = Some(icon);
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                input.maxlength = Some(maxlength as usize);
            }
            if let Some(minlength) = get_attr_float(component, "minlength") {
                input.minlength = Some(minlength as usize);
            }

            if let Some(border_width) = get_attr_float(component, "border-width") {
                input.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                input.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                input.border_radius = border_radius;
            }

            if let Some(bg) = get_attr_color_style(component, "background-color") {
                input.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                input.foreground_color = fg;
            }
            if let Some(pc) = get_attr_color(component, "placeholder-font-color") {
                input.placeholder_color = pc;
            }
            if let Some(pfs) = get_attr_float(component, "placeholder-font-size") {
                input.placeholder_font_size = pfs;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    input.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    input.hover_border_color = Some(color.clone());
                }
            }

            // ===== InputNumber：数字步进模式（复用 Input，仅追加数值约束与步进按钮）=====
            if component.tag == "InputNumber" {
                input.is_number = true;
                input.controls = get_attr_bool(component, "controls").unwrap_or(true);
                // 数值属性：兼容 Number 与字符串（如负数 "-10"）两种写法
                let num = |key: &str| -> Option<f64> {
                    get_attr_float(component, key)
                        .map(|v| v as f64)
                        .or_else(|| get_attr_string(component, key).and_then(|s| s.trim().parse::<f64>().ok()))
                };
                if let Some(v) = num("min") { input.min = v; }
                if let Some(v) = num("max") { input.max = v; }
                if let Some(v) = num("step") && v != 0.0 { input.step = v; }
                if let Some(v) = num("precision") { input.precision = Some(v as usize); }
                if let Some(v) = get_attr_string(component, "controls-position") { input.controls_position = v; }
                // value 以 Number 书写时（get_attr_string 不识别 Number），补一次数值读取
                if input.text.is_empty()
                    && let Some(v) = num("value") { input.set_text_number(v); }
                // 归一化初值到 [min,max] 并按精度格式化
                input.normalize_number();
                // 计算步进按钮宽度并把其占位预留进内边距（文本/光标/命中判定自动避让）
                let bw = input.height.clamp(24.0, 40.0);
                input.step_button_width = bw;
                if input.controls {
                    if input.controls_position == "right" {
                        input.padding_right += bw;
                    } else {
                        input.padding_left += bw;
                        input.padding_right += bw;
                    }
                }
                // 数字框默认无占位文案（除非显式配置）
                if input.placeholder == "Enter text..." {
                    input.placeholder.clear();
                }
            }
            
            tracing::debug!("Created Input: placeholder={:?}, prefix_icon={:?}, suffix_icon={:?}, clearable={}, readonly={}, border_width={:?}, border_radius={}", 
                           input.placeholder, input.prefix_icon, input.suffix_icon, input.is_clearable, input.is_readonly, input.border_width, input.border_radius);
            Some(Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)))
}

/// `"TextArea"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_text_area(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut textarea = huiyu_gui_core::component::widget::textarea::TextArea::new();
            textarea.x = layout.x;
            textarea.y = layout.y;
            textarea.width = layout.width;
            textarea.height = layout.height;

            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                textarea.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                // DSL 不处理转义，示例中以字面 \n 表达换行，这里还原为真实换行以演示多行
                textarea.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                textarea.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                textarea.is_readonly = readonly;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                textarea.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                textarea.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                textarea.border_radius = border_radius;
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                textarea.line_height = line_height;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                textarea.rows = rows as u32;
                textarea.height = textarea.calc_height_from_rows();
            }
            if let Some(wrap) = get_attr_bool(component, "wrap") {
                textarea.wrap = wrap;
            }
            // resize：右下角可拖拽调整尺寸的握把开关。update_region/#[view] 均经
            // create_widget 构建，静态布尔属性不会被通用 @event/绑定循环应用，必须显式读取。
            if let Some(resize) = get_attr_bool(component, "resize") {
                textarea.resize = resize;
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                textarea.maxlength = Some(maxlength as usize);
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                textarea.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                textarea.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 程序化改文本（set_text / 绑定回灌）后的视图行为，缺省 keep（零回归）。
            // 只认 caret / end / keep 三值，其余（含拼写错误）落回缺省 keep。
            if let Some(v) = get_attr_string(component, "scroll-on-set") {
                textarea.scroll_on_set = match v.trim().to_ascii_lowercase().as_str() {
                    "caret" | "end" => v.trim().to_ascii_lowercase(),
                    _ => "keep".to_string(),
                };
            }

            tracing::debug!("Created TextArea: placeholder={:?}, readonly={}, border_radius={}", 
                           textarea.placeholder, textarea.is_readonly, textarea.border_radius);
            Some(Arc::new(Mutex::new(Box::new(textarea) as Box<dyn Widget>)))
}

/// `"Textarea"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_textarea(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut textarea = huiyu_gui_core::component::widget::textarea::TextArea::new();
            textarea.x = layout.x;
            textarea.y = layout.y;
            textarea.width = layout.width;
            textarea.height = layout.height;

            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                textarea.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                // DSL 不处理转义，示例中以字面 \n 表达换行，这里还原为真实换行以演示多行
                textarea.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                textarea.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                textarea.is_readonly = readonly;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                textarea.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                textarea.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                textarea.border_radius = border_radius;
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                textarea.line_height = line_height;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                textarea.rows = rows as u32;
                textarea.height = textarea.calc_height_from_rows();
            }
            if let Some(wrap) = get_attr_bool(component, "wrap") {
                textarea.wrap = wrap;
            }
            // resize：右下角可拖拽调整尺寸的握把开关。update_region/#[view] 均经
            // create_widget 构建，静态布尔属性不会被通用 @event/绑定循环应用，必须显式读取。
            if let Some(resize) = get_attr_bool(component, "resize") {
                textarea.resize = resize;
            }
            if let Some(maxlength) = get_attr_float(component, "maxlength") {
                textarea.maxlength = Some(maxlength as usize);
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // `scroll-easing="off"` 关闭补间追及，`scroll-inertia="off"` 关闭松手滑行；
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                textarea.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                textarea.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            // 程序化改文本（set_text / 绑定回灌）后的视图行为，缺省 keep（零回归）。
            // 只认 caret / end / keep 三值，其余（含拼写错误）落回缺省 keep。
            if let Some(v) = get_attr_string(component, "scroll-on-set") {
                textarea.scroll_on_set = match v.trim().to_ascii_lowercase().as_str() {
                    "caret" | "end" => v.trim().to_ascii_lowercase(),
                    _ => "keep".to_string(),
                };
            }

            tracing::debug!("Created TextArea: placeholder={:?}, readonly={}, border_radius={}", 
                           textarea.placeholder, textarea.is_readonly, textarea.border_radius);
            Some(Arc::new(Mutex::new(Box::new(textarea) as Box<dyn Widget>)))
}

/// `"RichEditor"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_rich_editor(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut rich = huiyu_gui_core::component::widget::rich_text::RichEditor::new();
            rich.x = layout.x;
            rich.y = layout.y;
            rich.width = layout.width;
            rich.height = layout.height;

            if let Some(name) = get_attr_string(component, "name").or_else(|| get_attr_string(component, "id")) {
                rich.pub_name = name;
            }
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                rich.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                rich.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                rich.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                rich.is_readonly = readonly;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                rich.rows = rows as u32;
                rich.height = rich.calc_height_from_rows();
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                rich.line_height = line_height;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                rich.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                rich.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                rich.border_radius = border_radius;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                rich.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                rich.foreground_color = fg;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                rich.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                rich.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            tracing::debug!("Created RichEditor: name={:?}, placeholder={:?}, readonly={}",
                           rich.pub_name, rich.placeholder, rich.is_readonly);
            Some(Arc::new(Mutex::new(Box::new(rich) as Box<dyn Widget>)))
}

/// `"RichText"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_rich_text(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut rich = huiyu_gui_core::component::widget::rich_text::RichEditor::new();
            rich.x = layout.x;
            rich.y = layout.y;
            rich.width = layout.width;
            rich.height = layout.height;

            if let Some(name) = get_attr_string(component, "name").or_else(|| get_attr_string(component, "id")) {
                rich.pub_name = name;
            }
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                rich.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                rich.set_text(&value.replace("\\n", "\n"));
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                rich.font_size = font_size;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                rich.is_readonly = readonly;
            }
            if let Some(rows) = get_attr_float(component, "rows") {
                rich.rows = rows as u32;
                rich.height = rich.calc_height_from_rows();
            }
            if let Some(line_height) = get_attr_float(component, "line-height") {
                rich.line_height = line_height;
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                rich.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                rich.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                rich.border_radius = border_radius;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                rich.background_color = Some(bg);
            }
            if let Some(fg) = get_attr_color(component, "color") {
                rich.foreground_color = fg;
            }

            // 滚动渐进曲线 / 惯性开关（与 ScrollView/List 同一套语义，默认开）：
            // 两者同关时回到旧的即时落位。
            if let Some(v) = get_attr_string(component, "scroll-easing") {
                rich.smooth_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }
            if let Some(v) = get_attr_string(component, "scroll-inertia") {
                rich.inertia_enabled = !matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "off" | "none" | "false" | "no" | "0"
                );
            }

            tracing::debug!("Created RichEditor: name={:?}, placeholder={:?}, readonly={}",
                           rich.pub_name, rich.placeholder, rich.is_readonly);
            Some(Arc::new(Mutex::new(Box::new(rich) as Box<dyn Widget>)))
}

/// `"QrCode"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_qr_code(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut qr = huiyu_gui_core::component::widget::qr_code::QrCode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(level) = get_attr_string(component, "level") {
                qr.ec_level = match level.to_uppercase().as_str() {
                    "L" => qrcode::EcLevel::L,
                    "Q" => qrcode::EcLevel::Q,
                    "H" => qrcode::EcLevel::H,
                    _ => qrcode::EcLevel::M,
                };
            }
            if let Some(qz) = get_attr_float(component, "quiet-zone") {
                qr.quiet_zone = qz as u32;
            }
            if let Some(c) = get_attr_color(component, "color") {
                qr.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                qr.background_color = bg;
            }
            // data 放最后设置，触发按最终等级/内容编码
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                qr.set_data(&data);
            }
            tracing::debug!("Created QrCode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(qr) as Box<dyn Widget>)))
}

/// `"QRCode"` 控件构造（多 tag 别名臂自 core 外迁）。

/// `"Qrcode"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_qrcode(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut qr = huiyu_gui_core::component::widget::qr_code::QrCode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(level) = get_attr_string(component, "level") {
                qr.ec_level = match level.to_uppercase().as_str() {
                    "L" => qrcode::EcLevel::L,
                    "Q" => qrcode::EcLevel::Q,
                    "H" => qrcode::EcLevel::H,
                    _ => qrcode::EcLevel::M,
                };
            }
            if let Some(qz) = get_attr_float(component, "quiet-zone") {
                qr.quiet_zone = qz as u32;
            }
            if let Some(c) = get_attr_color(component, "color") {
                qr.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                qr.background_color = bg;
            }
            // data 放最后设置，触发按最终等级/内容编码
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                qr.set_data(&data);
            }
            tracing::debug!("Created QrCode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(qr) as Box<dyn Widget>)))
}

/// `"Barcode"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_barcode(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut bar = huiyu_gui_core::component::widget::barcode::Barcode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(c) = get_attr_color(component, "color") {
                bar.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                bar.background_color = bg;
            }
            if let Some(st) = get_attr_bool(component, "show-text") {
                bar.show_text = st;
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                bar.font_size = fs;
            }
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                bar.set_data(&data);
            }
            tracing::debug!("Created Barcode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(bar) as Box<dyn Widget>)))
}

/// `"BarCode"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_bar_code(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut bar = huiyu_gui_core::component::widget::barcode::Barcode::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(c) = get_attr_color(component, "color") {
                bar.color = c;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                bar.background_color = bg;
            }
            if let Some(st) = get_attr_bool(component, "show-text") {
                bar.show_text = st;
            }
            if let Some(fs) = get_attr_float(component, "font-size") {
                bar.font_size = fs;
            }
            if let Some(data) = get_attr_string(component, "data")
                .or_else(|| get_attr_string(component, "value"))
                .or_else(|| get_attr_string(component, "text")) {
                bar.set_data(&data);
            }
            tracing::debug!("Created Barcode at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(bar) as Box<dyn Widget>)))
}

/// `"BARCODE"` 控件构造（多 tag 别名臂自 core 外迁）。

/// `"Progress"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_progress(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut progress = huiyu_gui_core::component::widget::progress::Progress::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(min) = get_attr_float(component, "min")
                && let Some(max) = get_attr_float(component, "max") {
                    progress.set_range(min, max);
                }
            if let Some(value) = get_attr_float(component, "value") {
                progress.set_value(value);
            }
            if let Some(show_percentage) = get_attr_bool(component, "show-percentage") {
                progress.show_percentage = show_percentage;
            }
            if let Some(indeterminate) = get_attr_bool(component, "indeterminate") {
                progress.indeterminate = indeterminate;
            }
            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => progress.orientation = huiyu_gui_core::component::widget::common::LayoutDirection::Vertical,
                    _ => progress.orientation = huiyu_gui_core::component::widget::common::LayoutDirection::Horizontal,
                }
            }
            if let Some(status) = get_attr_string(component, "status") {
                match status.to_lowercase().as_str() {
                    "success" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Success,
                    "warning" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Warning,
                    "error" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Error,
                    _ => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Normal,
                }
            }
            if let Some(color) = get_attr_color(component, "fill-color") {
                progress.fill_color = Some(color);
            }
            if let Some(color) = get_attr_color(component, "track-color") {
                progress.track_color = Some(color);
            }
            if let Some(thickness) = get_attr_float(component, "bar-thickness") {
                progress.bar_thickness = thickness;
            }
            // 圆角半径（倒角）：值不超过条形厚度一半，渲染时自动收敛
            if let Some(radius) = get_attr_float(component, "border-radius") {
                progress.border_radius = radius;
            }
            // 百分比文字位置：start / center / end（默认 center）
            if let Some(pos) = get_attr_string(component, "text-position") {
                progress.text_position = pos.to_lowercase();
            }

            tracing::debug!("Created Progress at ({}, {}) size ({}, {}), value={}, range=[{}, {}]",
                layout.x, layout.y, layout.width, layout.height, progress.value, progress.min_value, progress.max_value);
            Some(Arc::new(Mutex::new(Box::new(progress) as Box<dyn Widget>)))
}

/// `"ProgressBar"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_progress_bar(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut progress = huiyu_gui_core::component::widget::progress::Progress::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(min) = get_attr_float(component, "min")
                && let Some(max) = get_attr_float(component, "max") {
                    progress.set_range(min, max);
                }
            if let Some(value) = get_attr_float(component, "value") {
                progress.set_value(value);
            }
            if let Some(show_percentage) = get_attr_bool(component, "show-percentage") {
                progress.show_percentage = show_percentage;
            }
            if let Some(indeterminate) = get_attr_bool(component, "indeterminate") {
                progress.indeterminate = indeterminate;
            }
            if let Some(direction) = get_attr_string(component, "orientation") {
                match direction.to_lowercase().as_str() {
                    "vertical" | "v" => progress.orientation = huiyu_gui_core::component::widget::common::LayoutDirection::Vertical,
                    _ => progress.orientation = huiyu_gui_core::component::widget::common::LayoutDirection::Horizontal,
                }
            }
            if let Some(status) = get_attr_string(component, "status") {
                match status.to_lowercase().as_str() {
                    "success" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Success,
                    "warning" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Warning,
                    "error" => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Error,
                    _ => progress.status = huiyu_gui_core::component::widget::progress::ProgressStatus::Normal,
                }
            }
            if let Some(color) = get_attr_color(component, "fill-color") {
                progress.fill_color = Some(color);
            }
            if let Some(color) = get_attr_color(component, "track-color") {
                progress.track_color = Some(color);
            }
            if let Some(thickness) = get_attr_float(component, "bar-thickness") {
                progress.bar_thickness = thickness;
            }
            // 圆角半径（倒角）：值不超过条形厚度一半，渲染时自动收敛
            if let Some(radius) = get_attr_float(component, "border-radius") {
                progress.border_radius = radius;
            }
            // 百分比文字位置：start / center / end（默认 center）
            if let Some(pos) = get_attr_string(component, "text-position") {
                progress.text_position = pos.to_lowercase();
            }

            tracing::debug!("Created Progress at ({}, {}) size ({}, {}), value={}, range=[{}, {}]",
                layout.x, layout.y, layout.width, layout.height, progress.value, progress.min_value, progress.max_value);
            Some(Arc::new(Mutex::new(Box::new(progress) as Box<dyn Widget>)))
}

/// `"Radio"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_radio(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut radio = huiyu_gui_core::component::widget::radio::RadioGroup::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<huiyu_gui_core::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                let tag_lower = child.tag.to_lowercase();
                if tag_lower == "option" || tag_lower == "radio" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    
                    if !label.is_empty() {
                        options.push(huiyu_gui_core::component::widget::select::SelectOption::new(&label, &value));
                        tracing::debug!("Added radio option: label={}, value={}", label, value);
                    }
                }
            }
            radio.set_options(options);

            if let Some(font_size) = get_attr_float(component, "font-size") {
                radio.font_size = font_size;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                radio.direction = match direction.to_lowercase().as_str() {
                    "vertical" | "v" => huiyu_gui_core::component::widget::radio::RadioDirection::Vertical,
                    _ => huiyu_gui_core::component::widget::radio::RadioDirection::Horizontal,
                };
            }
            if let Some(item_height) = get_attr_float(component, "item-height") {
                radio.item_height = item_height;
            }
            if let Some(radio_size) = get_attr_float(component, "radio-size") {
                radio.radio_size = radio_size;
            }
            if let Some(spacing) = get_attr_float(component, "spacing") {
                radio.spacing = spacing;
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                radio.border_color = Some(border_color);
            }

            tracing::debug!("Created RadioGroup at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, radio.options.len());
            Some(Arc::new(Mutex::new(Box::new(radio) as Box<dyn Widget>)))
}

/// `"RadioGroup"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_radio_group(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut radio = huiyu_gui_core::component::widget::radio::RadioGroup::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<huiyu_gui_core::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                let tag_lower = child.tag.to_lowercase();
                if tag_lower == "option" || tag_lower == "radio" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    
                    if !label.is_empty() {
                        options.push(huiyu_gui_core::component::widget::select::SelectOption::new(&label, &value));
                        tracing::debug!("Added radio option: label={}, value={}", label, value);
                    }
                }
            }
            radio.set_options(options);

            if let Some(font_size) = get_attr_float(component, "font-size") {
                radio.font_size = font_size;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                radio.direction = match direction.to_lowercase().as_str() {
                    "vertical" | "v" => huiyu_gui_core::component::widget::radio::RadioDirection::Vertical,
                    _ => huiyu_gui_core::component::widget::radio::RadioDirection::Horizontal,
                };
            }
            if let Some(item_height) = get_attr_float(component, "item-height") {
                radio.item_height = item_height;
            }
            if let Some(radio_size) = get_attr_float(component, "radio-size") {
                radio.radio_size = radio_size;
            }
            if let Some(spacing) = get_attr_float(component, "spacing") {
                radio.spacing = spacing;
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                radio.border_color = Some(border_color);
            }

            tracing::debug!("Created RadioGroup at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, radio.options.len());
            Some(Arc::new(Mutex::new(Box::new(radio) as Box<dyn Widget>)))
}
