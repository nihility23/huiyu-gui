use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicU64, Ordering};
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
use crate::ui::view::View;

static VIEW_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub type ViewId = u64;

pub type ViewRef = Arc<Mutex<Box<dyn View>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    Click,
    Focus,
    Blur,
    Change,
    Input,
    Clear,
    Select,
}

impl EventType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "click" => Some(EventType::Click),
            "focus" => Some(EventType::Focus),
            "blur" => Some(EventType::Blur),
            "change" => Some(EventType::Change),
            "input" => Some(EventType::Input),
            "clear" => Some(EventType::Clear),
            "select" => Some(EventType::Select),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CallbackEvent {
    pub event_type: EventType,
    pub widget_id: u64,
    pub value: Option<String>,
    pub old_value: Option<String>,
}

impl CallbackEvent {
    pub fn new(event_type: EventType, widget_id: u64) -> Self {
        Self {
            event_type,
            widget_id,
            value: None,
            old_value: None,
        }
    }

    pub fn with_value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }

    pub fn with_old_value(mut self, old_value: String) -> Self {
        self.old_value = Some(old_value);
        self
    }
}

pub struct ViewInfo {
    pub id: ViewId,
    pub view_name: String,
    pub components: Vec<Component>,
    pub layout_results: Vec<LayoutResult>,
    pub widget_registry: Arc<Mutex<WidgetRegistry>>,
    pub view_ref: Option<ViewRef>,
    pub callback_handlers: HashMap<(u64, EventType), String>,
}

impl ViewInfo {
    pub fn new(id: ViewId, view_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>, widget_registry: Arc<Mutex<WidgetRegistry>>) -> Self {
        Self {
            id,
            view_name,
            components,
            layout_results,
            widget_registry,
            view_ref: None,
            callback_handlers: HashMap::new(),
        }
    }

    pub fn with_view(id: ViewId, view_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>, widget_registry: Arc<Mutex<WidgetRegistry>>, view_ref: ViewRef, callback_handlers: HashMap<(u64, EventType), String>) -> Self {
        Self {
            id,
            view_name,
            components,
            layout_results,
            widget_registry,
            view_ref: Some(view_ref),
            callback_handlers,
        }
    }

    pub fn with_components(id: ViewId, view_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>, widget_registry: Arc<Mutex<WidgetRegistry>>, callback_handlers: HashMap<(u64, EventType), String>) -> Self {
        Self {
            id,
            view_name,
            components,
            layout_results,
            widget_registry,
            view_ref: None,
            callback_handlers,
        }
    }

    pub fn get_id(&self) -> ViewId {
        self.id
    }

    pub fn get_view_name(&self) -> &str {
        &self.view_name
    }

    pub fn get_components(&self) -> &[Component] {
        &self.components
    }

    pub fn get_layout_results(&self) -> &[LayoutResult] {
        &self.layout_results
    }

    pub fn get_widget_registry(&self) -> Arc<Mutex<WidgetRegistry>> {
        Arc::clone(&self.widget_registry)
    }

    pub fn get_view_ref(&self) -> Option<ViewRef> {
        self.view_ref.clone()
    }

    pub fn get_callback_handler(&self, widget_id: u64, event_type: EventType) -> Option<&String> {
        self.callback_handlers.get(&(widget_id, event_type))
    }
}

pub struct ViewRegistry {
    views: HashMap<ViewId, ViewInfo>,
}

impl ViewRegistry {
    pub fn new() -> Self {
        Self {
            views: HashMap::new(),
        }
    }

    pub fn register(&mut self, view_info: ViewInfo) -> ViewId {
        let id = view_info.get_id();
        self.views.insert(id, view_info);
        id
    }

    pub fn unregister(&mut self, id: ViewId) -> Option<ViewInfo> {
        self.views.remove(&id)
    }

    pub fn get(&self, id: ViewId) -> Option<&ViewInfo> {
        self.views.get(&id)
    }

    pub fn get_mut(&mut self, id: ViewId) -> Option<&mut ViewInfo> {
        self.views.get_mut(&id)
    }

    pub fn get_widget_registry(&self, id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
        self.views.get(&id).map(|v| v.get_widget_registry())
    }

    pub fn trigger_event(&self, view_id: ViewId, widget_id: u64, event_type: EventType) -> bool {
        let event = CallbackEvent::new(event_type, widget_id);
        self.trigger_event_with_callback(view_id, event)
    }

    pub fn trigger_event_with_callback(&self, view_id: ViewId, event: CallbackEvent) -> bool {
        if let Some(view_info) = self.views.get(&view_id) {
            if let Some(handler_name) = view_info.get_callback_handler(event.widget_id, event.event_type) {
                if let Some(view_ref) = view_info.get_view_ref() {
                    if let Ok(mut view) = view_ref.lock() {
                        tracing::info!("Triggering {:?} handler '{}' for widget {} with value {:?}",
                            event.event_type, handler_name, event.widget_id, event.value);
                        view.as_mut().on_callback(handler_name, &event);
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn clear(&mut self) {
        self.views.clear();
    }

    pub fn len(&self) -> usize {
        self.views.len()
    }

    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }
}

static VIEW_REGISTRY: Lazy<Arc<Mutex<ViewRegistry>>> = Lazy::new(|| {
    Arc::new(Mutex::new(ViewRegistry::new()))
});

pub struct WidgetFactory;

impl WidgetFactory {
    pub fn get_view_registry() -> Arc<Mutex<ViewRegistry>> {
        Arc::clone(&VIEW_REGISTRY)
    }

    pub fn get_widget_registry(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
        if let Ok(registry) = VIEW_REGISTRY.lock() {
            registry.get_widget_registry(view_id)
        } else {
            None
        }
    }

    pub fn clear_registry() {
        if let Ok(mut registry) = VIEW_REGISTRY.lock() {
            registry.clear();
        }
    }

    pub fn register_view<V: View + 'static>(view: Box<V>) -> ViewId {
        let ui_content = view.get_ui_content();
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(ui_content);
        let layout_results = huiyu_gui_ui::tree::locate::locate(&components);
        
        let view_name = std::any::type_name::<V>().to_string();
        Self::register_view_with_box(view_name, view as Box<dyn View>, components, layout_results)
    }

    pub fn register_view_from_box(view: Box<dyn View>) -> ViewId {
        let ui_content = view.get_ui_content();
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(ui_content);
        let layout_results = huiyu_gui_ui::tree::locate::locate(&components);
        
        Self::register_view_with_box("dynamic_view".to_string(), view, components, layout_results)
    }

    pub fn register_view_with_box(view_name: String, view: Box<dyn View>, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId {
        let widget_registry = Arc::new(Mutex::new(WidgetRegistry::new()));
        let mut callback_handlers = HashMap::new();
        
        if let Ok(mut reg) = widget_registry.lock() {
            Self::build_widgets_recursive(&components, &layout_results, &mut reg, &mut callback_handlers);
        }
        
        let view_ref = Arc::new(Mutex::new(view));
        let view_id = VIEW_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
        let view_info = ViewInfo::with_view(view_id, view_name, components, layout_results, widget_registry, view_ref, callback_handlers);
        
        if let Ok(mut registry) = VIEW_REGISTRY.lock() {
            registry.register(view_info);
        }
        
        view_id
    }

    pub fn register_view_with_components(view_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId {
        let widget_registry = Arc::new(Mutex::new(WidgetRegistry::new()));
        let mut callback_handlers = HashMap::new();
        
        if let Ok(mut reg) = widget_registry.lock() {
            Self::build_widgets_recursive(&components, &layout_results, &mut reg, &mut callback_handlers);
        }
        
        let view_id = VIEW_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
        let view_info = ViewInfo::with_components(view_id, view_name, components, layout_results, widget_registry, callback_handlers);
        
        if let Ok(mut registry) = VIEW_REGISTRY.lock() {
            registry.register(view_info);
        }
        
        view_id
    }

    pub fn build_widgets_for_view(view_id: ViewId, components: &[Component], layout_results: &[LayoutResult]) {
        if let Ok(mut view_registry) = VIEW_REGISTRY.lock() {
            if let Some(view_info) = view_registry.get_mut(view_id) {
                if let Ok(mut widget_registry) = view_info.widget_registry.lock() {
                    widget_registry.clear();
                    view_info.callback_handlers.clear();
                    tracing::debug!("Building widgets for view {}, components: {}, layouts: {}", view_id, components.len(), layout_results.len());
                    Self::build_widgets_recursive(components, layout_results, &mut widget_registry, &mut view_info.callback_handlers);
                    tracing::debug!("Widget registry size: {}", widget_registry.len());
                }
            }
        }
    }

    fn build_widgets_recursive(
        components: &[Component], 
        layout_results: &[LayoutResult], 
        registry: &mut WidgetRegistry,
        callback_handlers: &mut HashMap<(u64, EventType), String>,
    ) {
        for (component, layout) in components.iter().zip(layout_results.iter()) {
            if let Some(widget) = create_widget(component, layout) {
                registry.insert(layout.id, widget);
                tracing::debug!("Inserted widget id={} for tag={}", layout.id, component.tag);
            }
            
            for (attr_name, attr_value) in &component.attributes {
                if attr_name.starts_with('@') {
                    let event_name = &attr_name[1..];
                    if let Some(event_type) = EventType::from_str(event_name) {
                        if let AttrValue::String(handler) = attr_value {
                            callback_handlers.insert((layout.id, event_type), handler.clone());
                            tracing::debug!("Registered {:?} handler for widget id={}: {}", event_type, layout.id, handler);
                        }
                    }
                }
            }
            
            if !component.children.is_empty() && !layout.children.is_empty() {
                Self::build_widgets_recursive(&component.children, &layout.children, registry, callback_handlers);
            }
        }
    }

    pub fn render_tree_for_view(render: &mut dyn Render, view_id: ViewId) {
        if let Ok(view_registry) = VIEW_REGISTRY.lock() {
            if let Some(view_info) = view_registry.get(view_id) {
                if let Ok(widget_registry) = view_info.widget_registry.lock() {
                    tracing::debug!("Rendering tree for view {}, registry size: {}", view_id, widget_registry.len());
                    Self::render_widgets_recursive(render, &view_info.components, &view_info.layout_results, &widget_registry);
                }
            }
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
