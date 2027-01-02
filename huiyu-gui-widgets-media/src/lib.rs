#![allow(unused_variables)] // 统一构造签名 fn(&Component,&LayoutResult,f32) 的必然结果
//! `huiyu-gui-widgets-media`：`media` 域控件构造工厂集合。
//!
//! 由 core `create_widget_inner` 按控件域外迁而来，通过阶段 1 的
//! [`register_widget_factory`] 注册到统一构造表；`huiyu-gui-widgets` 装配层按序调用各域 `register()`。

use huiyu_gui_core::component::widget::widget_trait::{
    Widget, WidgetPtr, register_widget_factory,
    get_attr_bool,
    get_attr_color,
    get_attr_color_style,
    get_attr_float,
    get_attr_string,
    get_attr_url,
    surface_static_stream_attrs,
    video_stream_attr
};
#[cfg(feature = "3d")]
use huiyu_gui_core::component::widget::widget_trait::attr_to_text;
use huiyu_gui_core::ui::builder::parse_color;
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};
use std::sync::{Arc, Mutex};

/// 本域负责的内置 tag 清单（供装配层与 catalog 门禁核验）。
pub const DOMAIN_TAGS: &[&str] = &[
    "Image",
    "Video",
    "Audio",
    "Preview",
    "FrameAnimation",
    "Timer",
    "PathAnimation",
    "BehaviorAnimation",
    "Canvas",
    "Html",
    "Surface",
    "Mask",
    "Chart",
    #[cfg(feature = "3d")]
    "Scene3D",
    "SpriteAnimation",
    "SpriteAnim",
    "PropertyAnimation",
    "PropAnim",
];

/// 将本域所有内置 tag 的构造函数登记进 core 全局工厂表（幂等）。
pub fn register() {
    register_widget_factory("Image", construct_image);
    register_widget_factory("Video", construct_video);
    register_widget_factory("Audio", construct_audio);
    register_widget_factory("Preview", construct_preview);
    register_widget_factory("FrameAnimation", construct_frame_animation);
    register_widget_factory("Timer", construct_timer);
    register_widget_factory("PathAnimation", construct_path_animation);
    register_widget_factory("BehaviorAnimation", construct_behavior_animation);
    register_widget_factory("Canvas", construct_canvas);
    register_widget_factory("Html", construct_html);
    register_widget_factory("Surface", construct_surface);
    register_widget_factory("Mask", construct_mask);
    register_widget_factory("Chart", construct_chart);
    #[cfg(feature = "3d")]
    register_widget_factory("Scene3D", construct_scene3_d);
    register_widget_factory("SpriteAnimation", construct_sprite_animation);
    register_widget_factory("SpriteAnim", construct_sprite_anim);
    register_widget_factory("PropertyAnimation", construct_property_animation);
    register_widget_factory("PropAnim", construct_prop_anim);
}

/// `"Image"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_image(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut image = huiyu_gui_core::component::widget::image::Image::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(src) = get_attr_string(component, "src") {
                image.set_src(&src);
            }
            if let Some(fit) = get_attr_string(component, "fit") {
                // 统一词表解析；非法值告警后不动 fit，保留 Image::new 的 Fill 默认（原兜底口径）。
                if let Some(f) = huiyu_gui_ui::tree::attr_enum::parse_enum_opt::<huiyu_gui_core::component::widget::image::ImageFit>(
                    &fit, "Image.fit",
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
            // 换色 / 阴影（advice §2 / §12 O4）：与运行期 `set_attr` 共用同一份解析口径，
            // 静态声明、`{{}}` 绑定、VisualState 覆盖三条腿观感一致。
            if let Some(t) = get_attr_string(component, "tint") {
                image.set_tint(&t);
            }
            if let Some(raw) = get_attr_string(component, "box-shadow") {
                image.set_box_shadow(&raw);
            }
            if let Some(rot) = get_attr_float(component, "rotate") {
                image.set_rotate(rot);
            }
            
            tracing::debug!("Created Image");
            Some(Arc::new(Mutex::new(Box::new(image) as Box<dyn Widget>)))
}

/// `"Video"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_video(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut video = huiyu_gui_core::component::widget::video::Video::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // handle（原生 <video> 叠加层句柄）：仅 Web 端读取；优先 .ui 声明的 id，
            // 缺省以组件数字 id 兜底保证全局唯一（与 Html 同款）。
            if let Some(id) = get_attr_string(component, "id") {
                video.handle = id;
            } else {
                video.handle = format!("video_{}", component.id);
            }
            // 先设控制属性，最后设 src 触发加载（加载时读取当前 autoplay/loop/volume/fps）
            if let Some(fit) = get_attr_string(component, "fit") {
                video.set_attr("fit", &fit);
            }
            // A3：stream 同时接受 DSL 布尔与字符串两种写法（见 video_stream_attr）。
            if let Some(v) = video_stream_attr(component) {
                video.set_attr("stream", if v { "true" } else { "false" });
            }
            if let Some(bg) = get_attr_string(component, "background-color") {
                video.set_attr("background-color", &bg);
            }
            if let Some(v) = get_attr_bool(component, "autoplay") {
                video.set_attr("autoplay", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_bool(component, "loop") {
                video.set_attr("loop", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_float(component, "volume") {
                video.set_attr("volume", &v.to_string());
            }
            if let Some(v) = get_attr_float(component, "fps") {
                video.set_attr("fps", &v.to_string());
            }
            video.has_time_cb = component.attributes.contains_key("@time");
            video.has_ended_cb = component.attributes.contains_key("@ended");
            if let Some(src) = get_attr_string(component, "src") {
                video.set_attr("src", &src);
            }
            tracing::debug!("Created Video");
            Some(Arc::new(Mutex::new(Box::new(video) as Box<dyn Widget>)))
}

/// `"Audio"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_audio(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut audio = huiyu_gui_core::component::widget::audio::Audio::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(v) = get_attr_bool(component, "autoplay") {
                audio.set_attr("autoplay", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_bool(component, "loop") {
                audio.set_attr("loop", if v { "true" } else { "false" });
            }
            if let Some(v) = get_attr_float(component, "volume") {
                audio.set_attr("volume", &v.to_string());
            }
            audio.has_time_cb = component.attributes.contains_key("@time");
            audio.has_ended_cb = component.attributes.contains_key("@ended");
            if let Some(src) = get_attr_string(component, "src") {
                audio.set_attr("src", &src);
            }
            tracing::debug!("Created Audio");
            Some(Arc::new(Mutex::new(Box::new(audio) as Box<dyn Widget>)))
}

/// `"Preview"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_preview(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut preview = huiyu_gui_core::component::widget::preview::Preview::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // 先设控制属性（fit / 底色 / 工具栏 / 起始页），再设 src 登记加载入口，
            // 最后用显式 type 覆盖按扩展名的探测结果（渲染在 render() 里惰性发生，顺序不影响时机）。
            if let Some(fit) = get_attr_string(component, "fit") {
                preview.set_attr("fit", &fit);
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                preview.background_color = Some(bg);
            }
            if let Some(st) = get_attr_bool(component, "show-toolbar") {
                preview.show_toolbar = st;
            }
            if let Some(page) = get_attr_float(component, "page") {
                preview.page = page.max(0.0) as u32;
            }
            if let Some(src) = get_attr_string(component, "src") {
                preview.set_src(&src);
            }
            if let Some(t) = get_attr_string(component, "type") {
                preview.set_attr("type", &t);
            }
            tracing::debug!("Created Preview");
            Some(Arc::new(Mutex::new(Box::new(preview) as Box<dyn Widget>)))
}

/// `"FrameAnimation"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_frame_animation(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut fa = huiyu_gui_core::component::widget::frame_animation::FrameAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(running) = get_attr_bool(component, "running") {
                fa.running = running;
            }

            // 注册 @triggered 回调
            if let Some(handler) = component.attributes.get("@triggered")
                .or(component.attributes.get("@trigger"))
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                fa.on_triggered = Some(handler);
            }

            tracing::debug!("Created FrameAnimation at ({}, {}) running={}", layout.x, layout.y, fa.running);
            Some(Arc::new(Mutex::new(Box::new(fa) as Box<dyn Widget>)))
}

/// `"Timer"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_timer(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut tm = huiyu_gui_core::component::widget::timer::Timer::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 固定频率模式（毫秒），缺省 1000ms
            if let Some(interval) = get_attr_float(component, "interval") {
                tm.set_interval(interval.max(1.0) as u64);
            }
            // crontab 模式：声明即生效，**覆盖 interval**（两模式互斥，不做静默降级）
            if let Some(expr) = get_attr_string(component, "cron") {
                tm.set_cron(&expr);
                if let Some(err) = tm.cron_error() {
                    tracing::warn!("Timer 的 cron 表达式无法解析，该定时器将永不触发: {err}");
                }
            }
            if let Some(repeat) = get_attr_bool(component, "repeat") {
                tm.repeat = repeat;
            }
            // 时区偏移（分钟，东正西负）：未声明则按设备本地时区解释表达式
            if let Some(offset) = get_attr_float(component, "timezone-offset") {
                tm.set_timezone_offset(Some(offset as i32));
            }
            // 注册 @triggered 回调（与 FrameAnimation 同款，兼容 @trigger 写法）
            if let Some(handler) = component.attributes.get("@triggered")
                .or(component.attributes.get("@trigger"))
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                tm.on_triggered = Some(handler);
            }
            // `running: true` 字面量在此烤入；`running: {{flag}}` 形态取不到布尔，
            // 留待绑定回放经 `Timer::set_attr` 置位（与 FrameAnimation 同一双路径）。
            if get_attr_bool(component, "running").unwrap_or(false) {
                tm.start();
            }

            tracing::debug!("Created Timer at ({}, {}) mode={} interval={}ms cron={:?} running={}",
                layout.x, layout.y, if tm.is_cron_mode() { "cron" } else { "interval" },
                tm.interval_ms, tm.cron, tm.is_running());
            Some(Arc::new(Mutex::new(Box::new(tm) as Box<dyn Widget>)))
}

/// `"PathAnimation"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_path_animation(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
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

            let mut pa = huiyu_gui_core::component::widget::path_animation::PathAnimation::new(path_source);

            if let Some(target) = get_attr_string(component, "target") {
                pa.target = Some(target);
            }
            if let Some(duration) = get_attr_float(component, "duration") {
                pa.duration_ms = duration as u64;
            }
            if let Some(easing_str) = get_attr_string(component, "easing")
                && let Some(easing) = huiyu_gui_core::component::widget::property_animation::EasingCurve::from_dsl(&easing_str) {
                    pa.easing = easing;
                }
            if let Some(rot) = get_attr_bool(component, "rotate-along") {
                pa.rotate_along = rot;
            }
            if let Some(repeat) = get_attr_bool(component, "repeat") {
                pa.looping = repeat;
            }
            if let Some(auto_start) = get_attr_bool(component, "auto-start") {
                pa.auto_start = auto_start;
            }
            if let Some(handler) = component.attributes.get("@finished")
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                pa.on_finished = Some(handler);
            }
            if pa.auto_start {
                pa.start();
            }

            tracing::debug!("Created PathAnimation target={:?} duration={}ms rotate_along={}",
                pa.target, pa.duration_ms, pa.rotate_along);
            Some(Arc::new(Mutex::new(Box::new(pa) as Box<dyn Widget>)))
}

/// `"BehaviorAnimation"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_behavior_animation(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            // 行为联动动画（非可视）
            let mut ba = huiyu_gui_core::component::widget::behavior_animation::BehaviorAnimation::new();
            if let Some(src) = get_attr_string(component, "source") {
                ba.source = Some(src);
            }
            if let Some(sp) = get_attr_string(component, "source-property")
                && let Some(p) = huiyu_gui_core::component::widget::behavior_animation::SourceProperty::from_dsl(&sp) {
                    ba.source_property = p;
                }
            if let Some(rng) = get_attr_string(component, "source-range")
                && let Some(r) = huiyu_gui_core::component::widget::behavior_animation::BehaviorAnimation::parse_range(&rng) {
                    ba.source_range = r;
                }
            if let Some(tgt) = get_attr_string(component, "target") {
                ba.target = Some(tgt);
            }
            if let Some(tp) = get_attr_string(component, "target-property")
                && let Some(p) = huiyu_gui_core::component::widget::behavior_animation::TargetProperty::from_dsl(&tp) {
                    ba.target_property = p;
                }
            if let Some(rng) = get_attr_string(component, "target-range")
                && let Some(r) = huiyu_gui_core::component::widget::behavior_animation::BehaviorAnimation::parse_range(&rng) {
                    ba.target_range = r;
                }
            if let Some(curve_str) = get_attr_string(component, "curve")
                && let Some(c) = huiyu_gui_core::component::widget::property_animation::EasingCurve::from_dsl(&curve_str) {
                    ba.curve = c;
                }

            tracing::debug!("Created BehaviorAnimation source={:?}({:?}) target={:?}({:?})",
                ba.source, ba.source_property, ba.target, ba.target_property);
            Some(Arc::new(Mutex::new(Box::new(ba) as Box<dyn Widget>)))
}

/// `"Canvas"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_canvas(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut canvas = huiyu_gui_core::component::widget::canvas::Canvas::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 传递 UI 声明的 id 名，供多画布场景按 id 分发各自的绘制逻辑
            if let Some(id) = get_attr_string(component, "id") {
                canvas.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                canvas.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                canvas.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                canvas.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                canvas.border_radius = border_radius;
            }

            tracing::debug!("Created Canvas at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(canvas) as Box<dyn Widget>)))
}

/// `"Html"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_html(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut html = huiyu_gui_core::component::widget::html::Html::new(
                layout.x, layout.y, layout.width, layout.height
            );
            // handle（webview 句柄）：优先 .ui 声明的 id；缺省以组件数字 id 兜底，保证全局唯一。
            if let Some(id) = get_attr_string(component, "id") {
                html.handle = id;
            } else {
                html.handle = format!("html_{}", component.id);
            }
            // url/src 同义：均为「外链 URL 或本地 html 文件路径」，落地到同一字段（HtmlContent::Url）。
            // src 贴合 <iframe src>/Video 命名习惯；二者皆给时以 url 为准（url 支持 {{}} 绑定，src 为静态路径）。
            if let Some(u) = get_attr_url(component, "url") {
                html.url = u;
            } else if let Some(s) = get_attr_url(component, "src") {
                html.url = s;
            }
            if let Some(h) = get_attr_string(component, "html") {
                html.html = h;
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                html.background_color = bg;
            }
            if let Some(v) = get_attr_bool(component, "visible") {
                html.visible = v;
            }
            // new-window：target=_blank/window.open 处置策略（same|deny），缺省 same。
            if let Some(nw) = get_attr_string(component, "new-window") {
                html.new_window = nw;
            }
            // hosts：逗号分隔导航白名单（空=不限）。
            if let Some(hs) = get_attr_string(component, "hosts") {
                html.hosts = hs;
            }
            tracing::debug!("Created Html handle={} at ({}, {}) size ({}, {})",
                html.handle, layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(html) as Box<dyn Widget>)))
}

/// `"Surface"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_surface(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut surface = huiyu_gui_core::component::widget::surface::Surface::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 传递 UI 声明的 id 名，供多曲面场景按 id 分发各自的绘制逻辑
            if let Some(id) = get_attr_string(component, "id") {
                surface.id = id;
            }
            if let Some(bg_color) = get_attr_color_style(component, "background-color") {
                surface.background_color = Some(bg_color);
            }
            if let Some(border_color) = get_attr_color_style(component, "border-color") {
                surface.border_color = Some(border_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                surface.border_width = Some(border_width);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                surface.border_radius = border_radius;
            }
            if let Some(on_top) = get_attr_bool(component, "z-order-on-top") {
                surface.z_order_on_top = on_top;
            }
            // 流层合成次序：below-ui=true ⇒ 视频画在 UI 之下（UI 上打洞透出），
            // 使 Passthrough overlay 上的协作光标等 UI 内容不被视频帧抹掉。须在 set_attr("stream")
            // 触发挂接之前落地，否则 stream 臂按默认 false 建层、声明不生效。
            if let Some(below) = get_attr_bool(component, "below-ui") {
                surface.below_ui = below;
            }
            // `advice §4.3` / `§6.3` 前置：静态 `fit:` / `stream:` 也须在建件期落地。
            // 顺序有讲究——先 fit 再 stream，挂接时才能把正确的适配模式一并登记进层。
            // 走 `set_attr` 而非直写字段：与运行期绑定重放共用同一条入口，
            // 「id 未就绪 ⇒ 只记意图、首次 `set_size` 补挂」的兜底也因此自动继承。
            let (static_fit, static_stream) = surface_static_stream_attrs(component);
            if let Some(raw) = static_fit {
                surface.set_attr("fit", &raw);
            }
            if static_stream {
                surface.set_attr("stream", "true");
            }

            tracing::debug!("Created Surface at ({}, {}) size ({}, {})",
                layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(surface) as Box<dyn Widget>)))
}

/// `"Mask"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_mask(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::mask::{Mask, MaskCutout};
            let mut mask = Mask::new(
                layout.x, layout.y, layout.width, layout.height
            );
            if let Some(id) = get_attr_string(component, "id") {
                mask.id = id;
            }
            if let Some(c) = get_attr_color(component, "color").or_else(|| get_attr_color(component, "background-color")) {
                mask.color = c;
            }
            if let Some(r) = get_attr_float(component, "radius") {
                mask.radius = r;
            }
            if let Some(cc) = get_attr_bool(component, "close-on-click") {
                mask.close_on_click = cc;
            }
            if let Some(v) = get_attr_bool(component, "visible") {
                mask.visible = v;
            }
            // 可选镂空区（聚光灯）：子节点 MaskCutout 的 x/y 为相对遮罩左上角偏移
            for child in &component.children {
                if child.tag == "MaskCutout" {
                    let cx = get_attr_float(child, "x").unwrap_or(0.0);
                    let cy = get_attr_float(child, "y").unwrap_or(0.0);
                    let cw = get_attr_float(child, "width").unwrap_or(0.0);
                    let ch = get_attr_float(child, "height").unwrap_or(0.0);
                    let mut cutout = MaskCutout::new(cx, cy, cw, ch);
                    if let Some(r) = get_attr_float(child, "radius") { cutout.radius = r; }
                    if let Some(bc) = get_attr_color_style(child, "border-color") { cutout.border_color = Some(bc); }
                    if let Some(bw) = get_attr_float(child, "border-width") { cutout.border_width = bw; }
                    mask.cutout = Some(cutout);
                }
            }

            tracing::debug!("Created Mask at ({}, {}) size ({}, {}), cutout={}, close_on_click={}",
                layout.x, layout.y, layout.width, layout.height, mask.cutout.is_some(), mask.close_on_click);
            Some(Arc::new(Mutex::new(Box::new(mask) as Box<dyn Widget>)))
}

/// `"Chart"` 控件构造（自 core create_widget_inner 按域外迁）。
pub fn construct_chart(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::chart::{Chart, ChartType, ValuePosition, split_list, split_numbers, split_points, split_matrix};
            let mut chart = Chart::new(layout.x, layout.y, layout.width, layout.height);

            if let Some(t) = get_attr_string(component, "type") {
                chart.chart_type = ChartType::from_dsl(&t);
            }
            if let Some(title) = get_attr_string(component, "title") {
                chart.title = Some(title);
            }
            if let Some(cats) = get_attr_string(component, "categories") {
                chart.categories = split_list(&cats);
            }
            if let Some(vals) = get_attr_string(component, "values") {
                chart.values = split_numbers(&vals);
            }
            if let Some(vals) = get_attr_string(component, "values2") {
                chart.values2 = split_numbers(&vals);
            }
            if let Some(vals) = get_attr_string(component, "values3") {
                chart.values3 = split_numbers(&vals);
            }
            if let Some(vals) = get_attr_string(component, "values4") {
                chart.values4 = split_numbers(&vals);
            }
            // 分组柱 / 堆叠柱的系列槽位别名（`b1`..`b4` / `s1`..`s4`）与 values..values4 同槽位
            for (keys, slot) in [
                (["b1", "s1"], 0usize),
                (["b2", "s2"], 1),
                (["b3", "s3"], 2),
                (["b4", "s4"], 3),
            ] {
                if let Some(raw) = keys.iter().find_map(|k| get_attr_string(component, k)) {
                    let nums = split_numbers(&raw);
                    match slot {
                        0 => chart.values = nums,
                        1 => chart.values2 = nums,
                        2 => chart.values3 = nums,
                        _ => chart.values4 = nums,
                    }
                }
            }
            if let Some(raw) = get_attr_string(component, "names")
                .or_else(|| get_attr_string(component, "bar-names"))
            {
                chart.legend_names = split_list(&raw);
            }
            if let Some(raw) = get_attr_string(component, "bar-colors") {
                chart.colors = split_list(&raw).iter().filter_map(|s| parse_color(s)).collect();
            }
            if let Some(raw) = get_attr_string(component, "line-values") {
                chart.line_values = split_numbers(&raw);
            }
            if let Some(raw) = get_attr_string(component, "line-name") {
                chart.line_name = Some(raw);
            }
            if let Some(c) = get_attr_color(component, "line-color") {
                chart.line_color = Some(c);
            }
            if let Some(w) = get_attr_float(component, "label-width") {
                chart.label_width = w;
            }
            if let Some(pts) = get_attr_string(component, "points") {
                chart.points = split_points(&pts);
            }
            if let Some(colors) = get_attr_string(component, "colors") {
                chart.colors = split_list(&colors).iter().filter_map(|s| parse_color(s)).collect();
            }
            if let Some(bg) = get_attr_color(component, "background-color") {
                chart.background_color = bg;
            }
            if let Some(m) = get_attr_float(component, "max-value") {
                chart.max_value = Some(m);
            }
            if let Some(name) = get_attr_string(component, "series-name") {
                chart.series_name = Some(name);
            }
            if let Some(name) = get_attr_string(component, "series-name2") {
                chart.series_name2 = Some(name);
            }
            if let Some(name) = get_attr_string(component, "series-name3") {
                chart.series_name3 = Some(name);
            }
            if let Some(sv) = get_attr_bool(component, "show-value") {
                chart.show_value = sv;
            }
            if let Some(vp) = get_attr_string(component, "value-position") {
                chart.value_position = ValuePosition::from_dsl(&vp);
            }
            if let Some(m) = get_attr_string(component, "matrix") {
                chart.matrix = split_matrix(&m);
            }
            if let Some(cy) = get_attr_string(component, "categories-y") {
                chart.categories_y = split_list(&cy);
            }
            if let Some(bs) = get_attr_string(component, "bubble-size") {
                chart.sizes = split_numbers(&bs);
            }

            tracing::debug!("Created Chart type={:?} at ({}, {}) size ({}, {}), values={:?}, categories={:?}",
                chart.chart_type, layout.x, layout.y, layout.width, layout.height, chart.values, chart.categories);
            Some(Arc::new(Mutex::new(Box::new(chart) as Box<dyn Widget>)))
}

/// `"Scene3D"` 控件构造（自 core create_widget_inner 按域外迁）。
#[cfg(feature = "3d")]
pub fn construct_scene3_d(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            use huiyu_gui_core::component::widget::scene3d::{EntityDesc, LightDesc, Scene3D};
            let mut s3d = Scene3D::new(layout.x, layout.y, layout.width.max(200.0), if layout.height > 1.0 { layout.height } else { 200.0 });
            // 字符串 id 供 WidgetFactory::with_scene3d_by_id 命令式定位（参照 Tree）。
            if let Some(s3d_id) = get_attr_string(component, "id") {
                s3d.id = s3d_id;
            }
            // 子标签先解析：<Entity3D>/<Light> 存在时丢弃未被定制的隐式实体/默认光占位
            for child in &component.children {
                if child.tag == "Entity3D" {
                    let mut e = EntityDesc::default();
                    for key in ["name", "mesh", "model", "texture", "normal-texture", "mr-texture", "color", "metallic", "roughness",
                        "emissive", "unlit", "uv-tiling", "uv-offset", "position", "scale",
                        "rotation-offset", "auto-rotate"] {
                        if let Some(v) = attr_to_text(child.attributes.get(key)) {
                            e.set_attr(key, &v);
                        }
                    }
                    s3d.add_entity(e);
                } else if child.tag == "Light" {
                    let mut l = LightDesc::default();
                    for key in ["type", "direction", "position", "color", "intensity", "range"] {
                        if let Some(v) = attr_to_text(child.attributes.get(key)) {
                            l.set_attr(key, &v);
                        }
                    }
                    s3d.add_light(l);
                }
            }
            // 顶层属性（场景级 + 隐式实体级，与 set_attr 同一入口）
            let attr_keys = ["name", "mesh", "model", "texture", "normal-texture", "mr-texture", "color", "metallic", "roughness",
                "emissive", "unlit", "uv-tiling", "uv-offset",
                "camera-fov", "camera-distance", "camera-position", "camera-target",
                "camera-near", "camera-far",
                "auto-rotate", "rotation-speed", "rotation-axis",
                "orbit",
                "light-direction", "light-intensity", "ambient-intensity", "background",
                "env-top", "env-horizon", "env-ground", "env-intensity",
                "shadow", "msaa", "z-order"];
            for key in &attr_keys {
                if let Some(text) = attr_to_text(component.attributes.get(*key)) {
                    s3d.apply_attr(key, &text);
                }
            }
            tracing::debug!("Created Scene3D entities={} lights={} at ({},{}) size ({},{})",
                s3d.entities.len(), s3d.lights.len(), s3d.x, s3d.y, s3d.width, s3d.height);
            Some(Arc::new(Mutex::new(Box::new(s3d) as Box<dyn Widget>)))
}

/// `"SpriteAnimation"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_sprite_animation(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut anim = huiyu_gui_core::component::widget::sprite_animation::SpriteAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 帧网格参数：无论是否有 src 都读取，供占位色块按 total-frames 逐帧变化
            let cols = get_attr_float(component, "columns")
                .or(get_attr_float(component, "cols"))
                .unwrap_or(1.0) as u32;
            let rows = get_attr_float(component, "rows")
                .unwrap_or(1.0) as u32;
            let total = get_attr_float(component, "total-frames")
                .or(get_attr_float(component, "frames"))
                .unwrap_or((cols * rows) as f32) as u32;

            // 精灵图模式
            if let Some(src) = get_attr_string(component, "src") {
                anim.set_sprite_sheet(&src, cols, rows, total);
            } else {
                // 无精灵图：仍把网格/总帧数应用到动画，使占位色块能逐帧推进。
                // 否则 total_frames 保持默认 1，tick 中 next(1) >= 1 恒真、循环归 0，色块不变。
                anim.frame_columns = cols.max(1);
                anim.frame_rows = rows.max(1);
                anim.total_frames = total.max(1).min(anim.frame_columns * anim.frame_rows);
            }

            // 逐帧图片模式（逗号分隔）
            if let Some(frames) = get_attr_string(component, "frame-paths") {
                for path in frames.split(',') {
                    let path = path.trim();
                    if !path.is_empty() {
                        anim.add_frame_path(path);
                    }
                }
            }

            // 播放参数
            if let Some(fps) = get_attr_float(component, "fps") {
                anim.set_fps(fps as u32);
            }
            if let Some(loop_play) = get_attr_bool(component, "loop") {
                anim.loop_play = loop_play;
            }
            if let Some(auto_play) = get_attr_bool(component, "auto-play") {
                anim.auto_play = auto_play;
            }
            if let Some(flip_h) = get_attr_bool(component, "flip-horizontal") {
                anim.flip_horizontal = flip_h;
            }
            if let Some(flip_v) = get_attr_bool(component, "flip-vertical") {
                anim.flip_vertical = flip_v;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                anim.background_color = Some(bg);
            }

            // 自动播放
            if anim.auto_play {
                anim.play();
            }

            tracing::debug!("Created SpriteAnimation at ({}, {}) size ({}, {}), fps={}, loop={}, frames={}",
                layout.x, layout.y, layout.width, layout.height, anim.fps, anim.loop_play, anim.total_frames);
            Some(Arc::new(Mutex::new(Box::new(anim) as Box<dyn Widget>)))
}

/// `"SpriteAnim"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_sprite_anim(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut anim = huiyu_gui_core::component::widget::sprite_animation::SpriteAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 帧网格参数：无论是否有 src 都读取，供占位色块按 total-frames 逐帧变化
            let cols = get_attr_float(component, "columns")
                .or(get_attr_float(component, "cols"))
                .unwrap_or(1.0) as u32;
            let rows = get_attr_float(component, "rows")
                .unwrap_or(1.0) as u32;
            let total = get_attr_float(component, "total-frames")
                .or(get_attr_float(component, "frames"))
                .unwrap_or((cols * rows) as f32) as u32;

            // 精灵图模式
            if let Some(src) = get_attr_string(component, "src") {
                anim.set_sprite_sheet(&src, cols, rows, total);
            } else {
                // 无精灵图：仍把网格/总帧数应用到动画，使占位色块能逐帧推进。
                // 否则 total_frames 保持默认 1，tick 中 next(1) >= 1 恒真、循环归 0，色块不变。
                anim.frame_columns = cols.max(1);
                anim.frame_rows = rows.max(1);
                anim.total_frames = total.max(1).min(anim.frame_columns * anim.frame_rows);
            }

            // 逐帧图片模式（逗号分隔）
            if let Some(frames) = get_attr_string(component, "frame-paths") {
                for path in frames.split(',') {
                    let path = path.trim();
                    if !path.is_empty() {
                        anim.add_frame_path(path);
                    }
                }
            }

            // 播放参数
            if let Some(fps) = get_attr_float(component, "fps") {
                anim.set_fps(fps as u32);
            }
            if let Some(loop_play) = get_attr_bool(component, "loop") {
                anim.loop_play = loop_play;
            }
            if let Some(auto_play) = get_attr_bool(component, "auto-play") {
                anim.auto_play = auto_play;
            }
            if let Some(flip_h) = get_attr_bool(component, "flip-horizontal") {
                anim.flip_horizontal = flip_h;
            }
            if let Some(flip_v) = get_attr_bool(component, "flip-vertical") {
                anim.flip_vertical = flip_v;
            }
            if let Some(bg) = get_attr_color_style(component, "background-color") {
                anim.background_color = Some(bg);
            }

            // 自动播放
            if anim.auto_play {
                anim.play();
            }

            tracing::debug!("Created SpriteAnimation at ({}, {}) size ({}, {}), fps={}, loop={}, frames={}",
                layout.x, layout.y, layout.width, layout.height, anim.fps, anim.loop_play, anim.total_frames);
            Some(Arc::new(Mutex::new(Box::new(anim) as Box<dyn Widget>)))
}

/// `"PropertyAnimation"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_property_animation(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut pa = huiyu_gui_core::component::widget::property_animation::PropertyAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 目标控件
            if let Some(target) = get_attr_string(component, "target") {
                pa.target = Some(target);
            }

            // Scene3D 实体名（仅当 property.is_entity3d() 时参与路由）
            if let Some(entity) = get_attr_string(component, "entity") {
                pa.entity = Some(entity);
            }

            // 动画属性
            if let Some(prop_str) = get_attr_string(component, "property")
                && let Some(prop) = huiyu_gui_core::component::widget::property_animation::AnimatableProperty::from_dsl(&prop_str) {
                    pa.property = prop;
                }

            // from / to
            if let Some(from) = get_attr_float(component, "from") {
                pa.from = from;
            }
            if let Some(to) = get_attr_float(component, "to") {
                pa.to = to;
            }

            // duration
            if let Some(duration) = get_attr_float(component, "duration") {
                pa.duration_ms = duration as u64;
            }

            // easing
            if let Some(easing_str) = get_attr_string(component, "easing")
                && let Some(easing) = huiyu_gui_core::component::widget::property_animation::EasingCurve::from_dsl(&easing_str) {
                    pa.easing = easing;
                }

            // loop / reverse / auto-start
            if let Some(looping) = get_attr_bool(component, "loop") {
                pa.looping = looping;
            }
            if let Some(reverse) = get_attr_bool(component, "reverse") {
                pa.reverse = reverse;
            }
            if let Some(auto_start) = get_attr_bool(component, "auto-start") {
                pa.auto_start = auto_start;
            }

            // @finished 回调
            if let Some(handler) = component.attributes.get("@finished")
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                pa.on_finished = Some(handler);
            }

            // 自动开始
            if pa.auto_start {
                pa.start();
            }

            tracing::debug!("Created PropertyAnimation target={:?} property={:?} from={} to={} duration={}ms",
                pa.target, pa.property, pa.from, pa.to, pa.duration_ms);
            Some(Arc::new(Mutex::new(Box::new(pa) as Box<dyn Widget>)))
}

/// `"PropAnim"` 控件构造（多 tag 别名臂自 core 外迁）。
pub fn construct_prop_anim(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
            let mut pa = huiyu_gui_core::component::widget::property_animation::PropertyAnimation::new(
                layout.x, layout.y, layout.width, layout.height
            );

            // 目标控件
            if let Some(target) = get_attr_string(component, "target") {
                pa.target = Some(target);
            }

            // Scene3D 实体名（仅当 property.is_entity3d() 时参与路由）
            if let Some(entity) = get_attr_string(component, "entity") {
                pa.entity = Some(entity);
            }

            // 动画属性
            if let Some(prop_str) = get_attr_string(component, "property")
                && let Some(prop) = huiyu_gui_core::component::widget::property_animation::AnimatableProperty::from_dsl(&prop_str) {
                    pa.property = prop;
                }

            // from / to
            if let Some(from) = get_attr_float(component, "from") {
                pa.from = from;
            }
            if let Some(to) = get_attr_float(component, "to") {
                pa.to = to;
            }

            // duration
            if let Some(duration) = get_attr_float(component, "duration") {
                pa.duration_ms = duration as u64;
            }

            // easing
            if let Some(easing_str) = get_attr_string(component, "easing")
                && let Some(easing) = huiyu_gui_core::component::widget::property_animation::EasingCurve::from_dsl(&easing_str) {
                    pa.easing = easing;
                }

            // loop / reverse / auto-start
            if let Some(looping) = get_attr_bool(component, "loop") {
                pa.looping = looping;
            }
            if let Some(reverse) = get_attr_bool(component, "reverse") {
                pa.reverse = reverse;
            }
            if let Some(auto_start) = get_attr_bool(component, "auto-start") {
                pa.auto_start = auto_start;
            }

            // @finished 回调
            if let Some(handler) = component.attributes.get("@finished")
                .and_then(|v| match v {
                    AttrValue::String(s) => Some(s.clone()),
                    _ => None,
                }) {
                pa.on_finished = Some(handler);
            }

            // 自动开始
            if pa.auto_start {
                pa.start();
            }

            tracing::debug!("Created PropertyAnimation target={:?} property={:?} from={} to={} duration={}ms",
                pa.target, pa.property, pa.from, pa.to, pa.duration_ms);
            Some(Arc::new(Mutex::new(Box::new(pa) as Box<dyn Widget>)))
}
