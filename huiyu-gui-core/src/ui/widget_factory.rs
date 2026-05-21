use std::sync::{Arc, Mutex};
use once_cell::sync::Lazy;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::{WidgetRegistry, WidgetPtr, create_widget};

static WIDGET_REGISTRY: Lazy<Arc<Mutex<WidgetRegistry>>> = Lazy::new(|| {
    Arc::new(Mutex::new(WidgetRegistry::new()))
});

pub struct WidgetFactory;

impl WidgetFactory {
    pub fn get_registry() -> Arc<Mutex<WidgetRegistry>> {
        Arc::clone(&WIDGET_REGISTRY)
    }

    pub fn clear_registry() {
        if let Ok(mut registry) = WIDGET_REGISTRY.lock() {
            registry.clear();
        }
    }

    pub fn build_widgets(components: &[Component], layout_results: &[LayoutResult]) {
        if let Ok(mut registry) = WIDGET_REGISTRY.lock() {
            registry.clear();
            tracing::debug!("Building widgets, components: {}, layouts: {}", components.len(), layout_results.len());
            Self::build_widgets_recursive(components, layout_results, &mut registry);
            tracing::debug!("Widget registry size: {}", registry.len());
        }
    }

    fn build_widgets_recursive(
        components: &[Component], 
        layout_results: &[LayoutResult], 
        registry: &mut WidgetRegistry
    ) {
        for (component, layout) in components.iter().zip(layout_results.iter()) {
            if let Some(widget) = create_widget(component, layout) {
                registry.insert(layout.id, widget);
                tracing::debug!("Inserted widget id={} for tag={}", layout.id, component.tag);
            }
            
            if !component.children.is_empty() && !layout.children.is_empty() {
                Self::build_widgets_recursive(&component.children, &layout.children, registry);
            }
        }
    }

    pub fn render_tree(render: &mut dyn Render, components: &[Component], layout_results: &[LayoutResult]) {
        if let Ok(registry) = WIDGET_REGISTRY.lock() {
            tracing::debug!("Rendering tree, registry size: {}", registry.len());
            Self::render_widgets_recursive(render, components, layout_results, &registry);
        }
    }

    fn render_widgets_recursive(
        render: &mut dyn Render, 
        components: &[Component], 
        layout_results: &[LayoutResult], 
        registry: &WidgetRegistry
    ) {
        for (component, layout) in components.iter().zip(layout_results.iter()) {
            tracing::debug!("Rendering component: {} at ({}, {}) size ({}, {})", 
                           component.tag, layout.x, layout.y, layout.width, layout.height);
            
            if let Some(widget_ptr) = registry.get(layout.id) {
                tracing::debug!("Found widget in registry for id={}", layout.id);
                if let Ok(widget) = widget_ptr.lock() {
                    widget.render(render);
                }
            } else {
                tracing::debug!("Widget not in registry, using layout render for id={}", layout.id);
                Self::render_layout_component(render, component, layout);
            }
            
            if !component.children.is_empty() && !layout.children.is_empty() {
                Self::render_widgets_recursive(render, &component.children, &layout.children, registry);
            }
        }
    }

    fn render_layout_component(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        let tag = component.tag.as_str();
        tracing::debug!("render_layout_component called for tag={}", tag);
        
        match tag {
            "VLayout" | "HLayout" | "LinearLayout" => {
                Self::render_layout(render, component, layout);
            }
            _ => {
                Self::render_default(render, component, layout);
            }
        }
    }

    fn render_layout(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        tracing::debug!("render_layout called for tag={}", component.tag);
        let bg_color = Self::get_attr_color(component, "background")
            .unwrap_or(Color::rgba(30, 30, 35, 255));

        let rect = Rectangle::new(layout.x as i32, layout.y as i32, layout.width as i32, layout.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        if let Some((border_width, border_color)) = Self::parse_border(component) {
            tracing::debug!("Drawing border for tag={}", component.tag);
            Self::draw_border(render, layout.x, layout.y, layout.width, layout.height, border_width, border_color);
        }
    }

    fn render_default(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        let bg_color = Color::rgba(40, 40, 45, 200);

        let rect = Rectangle::new(layout.x as i32, layout.y as i32, layout.width as i32, layout.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        Self::draw_border(render, layout.x, layout.y, layout.width, layout.height, 1.0, Color::rgb(80, 80, 90));

        let text = component.tag.clone();
        let text_shape = Text::new((layout.x + 5.0) as i32, (layout.y + 15.0) as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 180))));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape, draw_attr)));
    }

    fn draw_border(render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, border_width: f32, color: Color) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));

        let top = Rectangle::new(x as i32, y as i32, width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));

        let bottom = Rectangle::new(x as i32, (y + height - border_width) as i32, width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));

        let left = Rectangle::new(x as i32, y as i32, border_width as i32, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));

        let right = Rectangle::new((x + width - border_width) as i32, y as i32, border_width as i32, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
    }

    fn parse_border(component: &Component) -> Option<(f32, Color)> {
        match component.attributes.get("border") {
            Some(AttrValue::Border(width_val, _style_val, color_val)) => {
                let width = match width_val.as_ref() {
                    AttrValue::Number(v, _) => *v,
                    _ => 1.0,
                };
                let color = match color_val.as_ref() {
                    AttrValue::Color(c) => Self::parse_color(c).unwrap_or(Color::rgb(255, 0, 0)),
                    AttrValue::String(s) => Self::parse_color(s).unwrap_or(Color::rgb(255, 0, 0)),
                    _ => Color::rgb(255, 0, 0),
                };
                tracing::debug!("Parsed border from AttrValue::Border: width={}, color=({},{},{})", width, color.red, color.green, color.blue);
                return Some((width, color));
            }
            Some(AttrValue::String(border)) => {
                tracing::debug!("Found border attribute: {}", border);
                let parts: Vec<&str> = border.split_whitespace().collect();
                let mut width = 1.0;
                let mut color = Color::rgb(255, 0, 0);
                
                for part in parts {
                    if part.ends_with("px") {
                        width = part.trim_end_matches("px").parse().unwrap_or(1.0);
                    } else if part == "solid" || part == "dashed" || part == "dotted" {
                    } else {
                        if let Some(c) = Self::parse_color(part) {
                            color = c;
                        }
                    }
                }
                
                tracing::debug!("Parsed border: width={}, color=({},{},{})", width, color.red, color.green, color.blue);
                return Some((width, color));
            }
            _ => {}
        }
        
        if let Some(border_color) = Self::get_attr_color(component, "border-color") {
            let border_width = Self::get_attr_float(component, "border-width").unwrap_or(1.0);
            return Some((border_width, border_color));
        }
        
        None
    }

    fn get_attr_string(component: &Component, key: &str) -> Option<String> {
        match component.attributes.get(key) {
            Some(AttrValue::String(s)) => Some(s.clone()),
            Some(AttrValue::Color(c)) => Some(c.clone()),
            Some(AttrValue::Url(u)) => Some(u.clone()),
            _ => None,
        }
    }

    fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
        match component.attributes.get(key) {
            Some(AttrValue::Number(v, _)) => Some(*v),
            _ => None,
        }
    }

    fn get_attr_color(component: &Component, key: &str) -> Option<Color> {
        match component.attributes.get(key) {
            Some(AttrValue::Color(c)) => Self::parse_color(c),
            Some(AttrValue::String(s)) => Self::parse_color(s),
            _ => None,
        }
    }

    fn parse_color(value: &str) -> Option<Color> {
        let value = value.trim();
        if value.starts_with('#') {
            let hex = value.trim_start_matches('#');
            match hex.len() {
                6 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    Some(Color::rgb(r, g, b))
                }
                8 => {
                    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                    let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                    Some(Color::rgba(r, g, b, a))
                }
                _ => None,
            }
        } else {
            match value {
                "red" => Some(Color::rgb(255, 0, 0)),
                "green" => Some(Color::rgb(0, 255, 0)),
                "blue" => Some(Color::rgb(0, 0, 255)),
                "white" => Some(Color::rgb(255, 255, 255)),
                "black" => Some(Color::rgb(0, 0, 0)),
                "transparent" => Some(Color::rgba(0, 0, 0, 0)),
                _ => None,
            }
        }
    }
}
