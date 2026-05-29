use tracing::debug;
use crate::tree::tokenizer::{AttrValue, Component};

fn convert_to_px(value: f32, unit: Option<&str>, dpi: f32) -> f32 {
    match unit {
        Some("hx") => value * dpi / 96.0,
        Some("dp") => value * dpi / 160.0,
        Some("pt") => value * dpi / 72.0,
        Some("px") => value,
        _ => value,
    }
}

#[derive(Debug, Clone, Default)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub resizable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
    pub closeable: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub always_on_top: bool,
    pub maximized: bool,
    pub visible: bool,
    pub fullscreen: bool,
    pub focused: bool,
}

impl WindowConfig {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            width: 800,
            height: 600,
            x: -1,
            y: -1,
            min_width: 0,
            min_height: 0,
            max_width: 0,
            max_height: 0,
            resizable: true,
            minimizable: true,
            maximizable: true,
            closeable: true,
            decorations: true,
            transparent: false,
            always_on_top: false,
            maximized: false,
            visible: true,
            fullscreen: false,
            focused: true,
        }
    }

    pub fn from_component(component: &Component) -> Self {
        Self::from_component_with_dpi(component, 96.0)
    }

    pub fn from_component_with_dpi(component: &Component, dpi: f32) -> Self {
        let mut config = Self::new();
        
        if let Some(AttrValue::String(title)) = component.attributes.get("title") {
            config.title = title.clone();
        }
        if let Some(AttrValue::Number(width, unit)) = component.attributes.get("width") {
            config.width = *width as u32;
        }
        if let Some(AttrValue::Number(height, unit)) = component.attributes.get("height") {
            config.height = *height as u32;
        }
        if let Some(AttrValue::Number(x, unit)) = component.attributes.get("x") {
            config.x = *x as i32;
        }
        if let Some(AttrValue::Number(y, unit)) = component.attributes.get("y") {
            config.y = *y as i32;
        }
        if let Some(AttrValue::Number(min_width, unit)) = component.attributes.get("min_width")
            .or_else(|| component.attributes.get("min-width")) {
            config.min_width = *min_width as u32;
        }
        if let Some(AttrValue::Number(min_height, unit)) = component.attributes.get("min_height")
            .or_else(|| component.attributes.get("min-height")) {
            config.min_height = *min_height as u32;
        }
        if let Some(AttrValue::Number(max_width, unit)) = component.attributes.get("max_width")
            .or_else(|| component.attributes.get("max-width")) {
            config.max_width = *max_width as u32;
        }
        if let Some(AttrValue::Number(max_height, unit)) = component.attributes.get("max_height")
            .or_else(|| component.attributes.get("max-height")) {
            config.max_height = *max_height as u32;
        }
        if let Some(AttrValue::Bool(resizable)) = component.attributes.get("resizable") {
            config.resizable = *resizable;
        }
        if let Some(AttrValue::Bool(minimizable)) = component.attributes.get("minimizable") {
            config.minimizable = *minimizable;
        }
        if let Some(AttrValue::Bool(maximizable)) = component.attributes.get("maximizable") {
            config.maximizable = *maximizable;
        }
        if let Some(AttrValue::Bool(closeable)) = component.attributes.get("closeable") {
            config.closeable = *closeable;
        }
        if let Some(AttrValue::Bool(decorations)) = component.attributes.get("decorations") {
            config.decorations = *decorations;
        }
        if let Some(AttrValue::Bool(transparent)) = component.attributes.get("transparent") {
            config.transparent = *transparent;
        }
        if let Some(AttrValue::Bool(always_on_top)) = component.attributes.get("always_on_top") {
            config.always_on_top = *always_on_top;
        }
        if let Some(AttrValue::Bool(maximized)) = component.attributes.get("maximized") {
            config.maximized = *maximized;
        }
        if let Some(AttrValue::Bool(visible)) = component.attributes.get("visible") {
            config.visible = *visible;
        }
        if let Some(AttrValue::Bool(fullscreen)) = component.attributes.get("fullscreen") {
            config.fullscreen = *fullscreen;
        }
        if let Some(AttrValue::Bool(focused)) = component.attributes.get("focused") {
            config.focused = *focused;
        }
        
        config
    }
}

#[derive(Debug, Clone)]
pub struct LocateResult {
    pub layouts: Vec<LayoutResult>,
    pub window_config: Option<WindowConfig>,
}

#[derive(Debug, Clone)]
pub struct WindowDefinition {
    pub config: WindowConfig,
    pub components: Vec<Component>,
    pub layouts: Vec<LayoutResult>,
}

#[derive(Debug, Clone)]
pub struct MultiWindowResult {
    pub windows: Vec<WindowDefinition>,
    pub non_window_layouts: Vec<LayoutResult>,
}

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub id: u64,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub children: Vec<LayoutResult>,
}

struct LayoutContext {
    parent_x: f32,
    parent_y: f32,
    parent_width: f32,
    parent_height: f32,
    parent_padding: (f32, f32, f32, f32), // left, top, right, bottom
    dpi: f32,
}

pub fn locate(tree: &Vec<Component>) -> Vec<LayoutResult> {
    locate_with_dpi(tree, 96.0)
}

pub fn locate_with_dpi(tree: &Vec<Component>, dpi: f32) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    println!("=== Layout Results ===");
    for (i, component) in tree.iter().enumerate() {
        let context = LayoutContext {
            parent_x: 0.0,
            parent_y: 0.0,
            parent_width: 800.0,
            parent_height: 600.0,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
            dpi,
        };
        let result = locate_component(component, &context, i, 0);
        results.push(result);
    }
    results
}

pub fn locate_with_window_config(tree: &Vec<Component>) -> LocateResult {
    locate_with_window_config_and_dpi(tree, 0, 0, 96.0)
}

pub fn locate_with_window_config_and_dpi(tree: &Vec<Component>, width: u32, height: u32, dpi: f32) -> LocateResult {
    let mut window_config: Option<WindowConfig> = None;
    let mut results = Vec::new();
    
    for (i, component) in tree.iter().enumerate() {
        if component.tag == "Window" {
            let mut config = WindowConfig::from_component_with_dpi(component, dpi);
            if width > 0 && config.width == 800 {
                config.width = width;
            }
            if height > 0 && config.height == 600 {
                config.height = height;
            }
            window_config = Some(config);
            
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: if let Some(ref config) = window_config { config.width as f32 } else { 800.0 },
                    parent_height: if let Some(ref config) = window_config { config.height as f32 } else { 600.0 },
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    dpi,
                };
                let result = locate_component(child, &context, child_idx, 0);
                children_layouts.push(result);
            }
            
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: if let Some(ref config) = window_config { config.width as f32 } else { 800.0 },
                height: if let Some(ref config) = window_config { config.height as f32 } else { 600.0 },
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: if width > 0 { width as f32 } else { 800.0 },
                parent_height: if height > 0 { height as f32 } else { 600.0 },
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                dpi,
            };
            let result = locate_component(component, &context, i, 0);
            results.push(result);
        }
    }
    
    LocateResult {
        layouts: results,
        window_config,
    }
}

pub fn locate_with_window_config_and_size(tree: &Vec<Component>, width: u32, height: u32) -> LocateResult {
    locate_with_window_config_and_dpi(tree, width, height, 96.0)
}

pub fn locate_with_size(components: &[Component], width: u32, height: u32) -> Vec<LayoutResult> {
    locate_with_size_and_dpi(components, width, height, 96.0)
}

pub fn locate_with_size_and_dpi(components: &[Component], width: u32, height: u32, dpi: f32) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    
    for (i, component) in components.iter().enumerate() {
        let context = LayoutContext {
            parent_x: 0.0,
            parent_y: 0.0,
            parent_width: width as f32,
            parent_height: height as f32,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
            dpi,
        };
        let result = locate_component(component, &context, i, 0);
        results.push(result);
    }
    
    results
}

pub fn locate_multi_window(tree: &Vec<Component>) -> MultiWindowResult {
    locate_multi_window_with_dpi(tree, 96.0)
}

pub fn locate_multi_window_with_dpi(tree: &Vec<Component>, dpi: f32) -> MultiWindowResult {
    let mut windows = Vec::new();
    let mut non_window_layouts = Vec::new();
    
    for component in tree.iter() {
        if component.tag == "Window" {
            let config = WindowConfig::from_component_with_dpi(component, dpi);
            let mut layouts = Vec::new();
            
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: config.width as f32,
                    parent_height: config.height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    dpi,
                };
                let result = locate_component(child, &context, child_idx, 0);
                layouts.push(result);
            }
            
            windows.push(WindowDefinition {
                config,
                components: component.children.clone(),
                layouts,
            });
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: 800.0,
                parent_height: 600.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                dpi,
            };
            let result = locate_component(component, &context, non_window_layouts.len(), 0);
            non_window_layouts.push(result);
        }
    }
    
    MultiWindowResult {
        windows,
        non_window_layouts,
    }
}

fn locate_component(component: &Component, context: &LayoutContext, index: usize, depth: usize) -> LayoutResult {
    let (x, y, width, mut height) = calculate_position_and_size(component, context);
    
    let id = component.id;
    let name = component.tag.clone();
    
    let has_weight = component.attributes.get("weight").is_some();
    let is_height_zero = height.abs() < 0.0001;
    
    let mut effective_height = height;
    if has_weight && is_height_zero && context.parent_height > 0.0 {
        let borders = get_borders(component);
        let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3 - borders.1 - borders.3;
        let margins = get_margins(component);
        effective_height = available_height - margins.1 - margins.3;
    }
    
    let child_context = LayoutContext {
        parent_x: x,
        parent_y: y,
        parent_width: width,
        parent_height: effective_height,
        parent_padding: get_padding_with_dpi(component, context.dpi),
        dpi: context.dpi,
    };
    
    let (children_results, actual_height) = calculate_children_layout(component, &child_context, depth + 1);
    
    if has_weight && is_height_zero && actual_height > 0.0 {
        height = actual_height;
    }
    
    let indent = "  ".repeat(depth);
    println!("{}{}[{}]: id={}, x={}, y={}, width={}, height={}", 
             indent, name, index, id, x, y, width, height);
    
    LayoutResult {
        id,
        name,
        x,
        y,
        width,
        height,
        children: children_results,
    }
}

fn calculate_children_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    if parent.tag == "BoxLayout" {
        return calculate_box_layout(parent, context, depth);
    }
    
    let parent_borders = get_borders_with_dpi(parent, context.dpi);
    let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    println!("DEBUG [{}] Parent: {} - parent_height={}, parent_padding={:?}, parent_borders={:?}, available_height={}", 
             depth, parent.tag, context.parent_height, context.parent_padding, parent_borders, available_height);
    
    let space = get_attr_as_float_with_dpi(parent, "space", 0.0, context.dpi)
        .max(get_attr_as_float_with_dpi(parent, "gap", 0.0, context.dpi));
    
    let mut fixed_width = 0.0;
    let mut fixed_height = 0.0;
    let mut total_weight_x = 0;
    let mut total_weight_y = 0;
    let mut weight_border_width = 0.0;
    let mut weight_border_height = 0.0;
    
    for child in &parent.children {
        let child_borders = get_borders_with_dpi(child, context.dpi);
        
        match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                total_weight_x += w;
                weight_border_width += child_borders.0 + child_borders.2;
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref(), context.dpi);
                if px_value.abs() > 0.0001 {
                    fixed_width += px_value + child_borders.0 + child_borders.2;
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_x += w;
                        weight_border_width += child_borders.0 + child_borders.2;
                    } else {
                        total_weight_x += 1;
                        weight_border_width += child_borders.0 + child_borders.2;
                    }
                }
            }
            Some(AttrValue::MatchParent) => (),
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_x += w;
                    weight_border_width += child_borders.0 + child_borders.2;
                } else {
                    fixed_width += calculate_content_size(child, "width");
                }
            }
        }
        
        match child.attributes.get("height") {
            Some(AttrValue::Weight(w)) => {
                total_weight_y += w;
                weight_border_height += child_borders.1 + child_borders.3;
                debug!("DEBUG [{}] Child {}: height=Weight({}), borders=({},{}), added to total_weight_y and weight_border_height", depth, child.tag, w, child_borders.1, child_borders.3);
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref(), context.dpi);
                if px_value.abs() > 0.0001 {
                    fixed_height += px_value + child_borders.1 + child_borders.3;
                    debug!("DEBUG [{}] Child {}: height=Number({}), borders=({},{}), added to fixed_height", depth, child.tag, v, child_borders.1, child_borders.3);
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_y += w;
                        weight_border_height += child_borders.1 + child_borders.3;
                        debug!("DEBUG [{}] Child {}: height=0, weight={}, borders=({},{}), added to total_weight_y and weight_border_height", depth, child.tag, w, child_borders.1, child_borders.3);
                    } else {
                        total_weight_y += 1;
                        weight_border_height += child_borders.1 + child_borders.3;
                        debug!("DEBUG [{}] Child {}: height=0, no weight, added 1 to total_weight_y", depth, child.tag);
                    }
                }
            }
            Some(AttrValue::MatchParent) => debug!("DEBUG [{}] Child {}: height=MatchParent", depth, child.tag),
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_y += w;
                    weight_border_height += child_borders.1 + child_borders.3;
                    debug!("[{}] Child {}: no height, weight={}, added to total_weight_y", depth, child.tag, w);
                } else {
                    let content_size = calculate_content_size(child, "height");
                    fixed_height += content_size;
                    debug!("[{}] Child {}: no height, no weight, content_size={}", depth, child.tag, content_size);
                }
            }
        }
    }
    
    if parent.children.len() > 1 && space > 0.0 {
        fixed_width += space * (parent.children.len() - 1) as f32;
        fixed_height += space * (parent.children.len() - 1) as f32;
    }
    
    let weight_available_width = (available_width - fixed_width - weight_border_width).max(0.0);
    let weight_available_height = (available_height - fixed_height - weight_border_height).max(0.0);
    
    println!("DEBUG [{}] weight_available_height={}, available_height={}, fixed_height={}, weight_border_height={}",
             depth, weight_available_height, available_height, fixed_height, weight_border_height);
    
    let mut results = Vec::new();
    let mut actual_height: f32 = available_height;
    
    let is_vertical = parent.tag == "VLayout";
    let mut offset_x = 0.0f32;
    let mut offset_y = 0.0f32;
    let mut used_width = 0.0f32;
    let mut used_height = 0.0f32;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));
    
    let is_vertical = parent.tag == "VLayout";
    
    for child in &parent.children {
        let child_borders = get_borders(child);
        
        if !is_vertical {
            let width_contribution = match child.attributes.get("width") {
                Some(AttrValue::Number(v, _)) if v.abs() > 0.0001 => {
                    *v + child_borders.0 + child_borders.2
                }
                Some(AttrValue::MatchParent) => 0.0,
                Some(AttrValue::Weight(_)) => 0.0,
                _ => {
                    calculate_content_size(child, "width") + child_borders.0 + child_borders.2
                }
            };
            used_width += width_contribution;
        }
        
        if is_vertical {
            let height_contribution = match child.attributes.get("height") {
                Some(AttrValue::Number(v, _)) if v.abs() > 0.0001 => {
                    *v + child_borders.1 + child_borders.3
                }
                Some(AttrValue::MatchParent) => 0.0,
                Some(AttrValue::Weight(_)) => 0.0,
                _ => {
                    calculate_content_size(child, "height") + child_borders.1 + child_borders.3
                }
            };
            used_height += height_contribution;
            
            println!("DEBUG [{}] Child {}: borders=({},{},{},{}), height_contribution={}, used_height={}", 
                     depth, child.tag, child_borders.0, child_borders.1, child_borders.2, child_borders.3, 
                     height_contribution, used_height);
        }
    }
    
    if parent.children.len() > 1 && space > 0.0 {
        if is_vertical {
            used_height += space * (parent.children.len() - 1) as f32;
        } else {
            used_width += space * (parent.children.len() - 1) as f32;
        }
    }
    
    let available_width_without_border = available_width;
    let available_height_without_border = available_height;
    
    println!("DEBUG [{}] available_width_without_border={}, used_width={}, available_height_without_border={}, used_height={}", 
             depth, available_width_without_border, used_width, available_height_without_border, used_height);
    
    for (i, child) in parent.children.iter().enumerate() {
        let child_borders = get_borders_with_dpi(child, context.dpi);
        let child_width = match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                if total_weight_x > 0 {
                    weight_available_width * (*w as f32) / (total_weight_x as f32)
                } else {
                    calculate_content_size(child, "width")
                }
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref(), context.dpi);
                if px_value.abs() > 0.0001 {
                    px_value
                } else if total_weight_x > 0 {
                    weight_available_width / (total_weight_x as f32)
                } else {
                    calculate_content_size(child, "width")
                }
            }
            Some(AttrValue::MatchParent) => {
                let w = if is_vertical {
                    available_width_without_border.max(0.0)
                } else {
                    (available_width_without_border - used_width - child_borders.0 - child_borders.2).max(0.0)
                };
                debug!("DEBUG [{}] Child {}: width=MatchParent, is_vertical={}, borders=({},{}), result={}",
                         depth, child.tag, is_vertical, child_borders.0, child_borders.2, w);
                w
            }
            _ => calculate_content_size(child, "width"),
        };
        
        let child_height = match child.attributes.get("height") {
            Some(AttrValue::Weight(w)) => {
                let h = if total_weight_y > 0 {
                    weight_available_height * (*w as f32) / (total_weight_y as f32)
                } else {
                    weight_available_height / (parent.children.len() as f32)
                };
                debug!("DEBUG [{}] Child {}: height=Weight({}), total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, w, total_weight_y, weight_available_height, h);
                h
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref(), context.dpi);
                let h = if px_value.abs() > 0.0001 {
                    px_value
                } else if total_weight_y > 0 {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        weight_available_height * (*w as f32) / (total_weight_y as f32)
                    } else {
                        weight_available_height / (total_weight_y as f32)
                    }
                } else {
                    weight_available_height / (parent.children.len() as f32)
                };
                debug!("DEBUG [{}] Child {}: height=Number({}), total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, v, total_weight_y, weight_available_height, h);
                h
            }
            Some(AttrValue::MatchParent) => {
                let h = if is_vertical {
                    (available_height_without_border - used_height - child_borders.1 - child_borders.3).max(0.0)
                } else {
                    available_height_without_border.max(0.0)
                };
                debug!("DEBUG [{}] Child {}: height=MatchParent, is_vertical={}, borders=({},{}), result={}", depth, child.tag, is_vertical, child_borders.1, child_borders.3, h);
                h
            }
            _ => {
                let h = if total_weight_y > 0 {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        weight_available_height * (*w as f32) / (total_weight_y as f32)
                    } else {
                        weight_available_height / (total_weight_y as f32)
                    }
                } else {
                    weight_available_height / (parent.children.len() as f32)
                };
                debug!("DEBUG [{}] Child {}: no height attr, total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, total_weight_y, weight_available_height, h);
                h
            }
        };
        
        let child_context = LayoutContext {
            parent_x: context.parent_x + context.parent_padding.0 + parent_borders.0 + offset_x,
            parent_y: context.parent_y + context.parent_padding.1 + parent_borders.1 + offset_y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding_with_dpi(child, context.dpi),
            dpi: context.dpi,
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
        
        let child_margins = get_margins_with_dpi(child, context.dpi);
        if is_vertical {
            debug!("DEBUG [{}] After child {}: offset_y={}, child_height={}, borders=({},{}), margins=({},{}), space={}",
                     depth, child.tag, offset_y, child_height, child_borders.1, child_borders.3, child_margins.1, child_margins.3, space);
            offset_y += child_height + child_borders.1 + child_borders.3 + child_margins.1 + child_margins.3;
            if i < parent.children.len() - 1 {
                offset_y += space;
            }
            debug!("DEBUG [{}] New offset_y={}", depth, offset_y);
        } else {
            offset_x += child_width + child_borders.0 + child_borders.2 + child_margins.0 + child_margins.2;
            if i < parent.children.len() - 1 {
                offset_x += space;
            }
        }
    }
    
    (results, actual_height)
}

fn calculate_box_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders_with_dpi(parent, context.dpi);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    let h_align = get_attr_as_string(parent, "h-align").unwrap_or_else(|| "left".to_string());
    let v_align = get_attr_as_string(parent, "v-align").unwrap_or_else(|| "top".to_string());
    
    let mut results = Vec::new();
    let mut max_child_height = 0.0f32;
    let mut total_child_width = 0.0f32;
    
    let mut child_sizes: Vec<(f32, f32)> = Vec::new();
    for child in &parent.children {
        let child_margins = get_margins_with_dpi(child, context.dpi);
        let child_borders = get_borders_with_dpi(child, context.dpi);
        
        let child_width = get_dimension_with_dpi(child, "width", 
            available_width - child_margins.0 - child_margins.2 - child_borders.0 - child_borders.2,
            available_height, context.dpi);
        let child_height = get_dimension_with_dpi(child, "height",
            available_width,
            available_height - child_margins.1 - child_margins.3 - child_borders.1 - child_borders.3, context.dpi);
        
        child_sizes.push((child_width, child_height));
        total_child_width += child_width + child_margins.0 + child_margins.2 + child_borders.0 + child_borders.2;
        max_child_height = max_child_height.max(child_height + child_margins.1 + child_margins.3 + child_borders.1 + child_borders.3);
    }
    
    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;
    
    for (i, child) in parent.children.iter().enumerate() {
        let (child_width, child_height) = child_sizes[i];
        let child_margins = get_margins_with_dpi(child, context.dpi);
        let child_borders = get_borders_with_dpi(child, context.dpi);
        
        let x = match h_align.to_lowercase().as_str() {
            "center" => start_x + (available_width - child_width - child_margins.0 - child_margins.2 - child_borders.0 - child_borders.2) / 2.0 + child_margins.0 + child_borders.0,
            "right" => start_x + available_width - child_width - child_margins.2 - child_borders.2,
            _ => start_x + child_margins.0 + child_borders.0,
        };
        
        let y = match v_align.to_lowercase().as_str() {
            "center" => start_y + (available_height - child_height - child_margins.1 - child_margins.3 - child_borders.1 - child_borders.3) / 2.0 + child_margins.1 + child_borders.1,
            "bottom" => start_y + available_height - child_height - child_margins.3 - child_borders.3,
            _ => start_y + child_margins.1 + child_borders.1,
        };
        
        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding_with_dpi(child, context.dpi),
            dpi: context.dpi,
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
    }
    
    (results, max_child_height)
}

fn get_attr_as_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        _ => None,
    }
}

fn calculate_position_and_size(component: &Component, context: &LayoutContext) -> (f32, f32, f32, f32) {
    let padding = context.parent_padding;
    let margins = get_margins_with_dpi(component, context.dpi);
    
    let available_width = context.parent_width - padding.0 - padding.2;
    let available_height = context.parent_height - padding.1 - padding.3;
    
    let x = context.parent_x + padding.0 + margins.0;
    let y = context.parent_y + padding.1 + margins.1;
    
    let width = get_dimension_with_dpi(component, "width", available_width - margins.0 - margins.2, available_height, context.dpi);
    let height = get_dimension_with_dpi(component, "height", available_width, available_height - margins.1 - margins.3, context.dpi);
    
    (x, y, width, height)
}

fn get_dimension_with_dpi(component: &Component, attr_name: &str, available_width: f32, available_height: f32, dpi: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            let val = *value;
            match unit {
                Some(u) if u == "hx" => val * dpi / 96.0,
                Some(u) if u == "dp" => val * dpi / 160.0,
                Some(u) if u == "pt" => val * dpi / 72.0,
                Some(u) if u == "px" => val,
                _ => val,
            }
        }
        Some(AttrValue::Weight(_)) => {
            if attr_name == "width" {
                available_width
            } else {
                available_height
            }
        }
        Some(AttrValue::MatchParent) => {
            let margins = get_margins_with_dpi(component, dpi);
            if attr_name == "width" {
                available_width - margins.0 - margins.2
            } else {
                available_height - margins.1 - margins.3
            }
        }
        Some(AttrValue::WrapContent) => {
            calculate_content_size(component, attr_name)
        }
        _ => {
            calculate_content_size(component, attr_name)
        }
    }
}

fn get_dimension(component: &Component, attr_name: &str, available_width: f32, available_height: f32) -> f32 {
    get_dimension_with_dpi(component, attr_name, available_width, available_height, 96.0)
}

fn get_padding(component: &Component) -> (f32, f32, f32, f32) {
    get_padding_with_dpi(component, 96.0)
}

fn get_padding_with_dpi(component: &Component, dpi: f32) -> (f32, f32, f32, f32) {
    let padding_left = get_attr_as_float_with_dpi(component, "padding-left", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "padding_left", 0.0, dpi));
    let padding_top = get_attr_as_float_with_dpi(component, "padding-top", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "padding_top", 0.0, dpi));
    let padding_right = get_attr_as_float_with_dpi(component, "padding-right", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "padding_right", 0.0, dpi));
    let padding_bottom = get_attr_as_float_with_dpi(component, "padding-bottom", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "padding_bottom", 0.0, dpi));
    
    if padding_left == 0.0 && padding_top == 0.0 && padding_right == 0.0 && padding_bottom == 0.0 {
        let padding = get_attr_as_float_with_dpi(component, "padding", 0.0, dpi);
        if padding > 0.0 {
            return (padding, padding, padding, padding);
        }
    }
    
    (padding_left, padding_top, padding_right, padding_bottom)
}

fn get_margins(component: &Component) -> (f32, f32, f32, f32) {
    get_margins_with_dpi(component, 96.0)
}

fn get_margins_with_dpi(component: &Component, dpi: f32) -> (f32, f32, f32, f32) {
    let margin_left = get_attr_as_float_with_dpi(component, "margin-left", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "margin_left", 0.0, dpi));
    let margin_top = get_attr_as_float_with_dpi(component, "margin-top", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "margin_top", 0.0, dpi));
    let margin_right = get_attr_as_float_with_dpi(component, "margin-right", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "margin_right", 0.0, dpi));
    let margin_bottom = get_attr_as_float_with_dpi(component, "margin-bottom", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "margin_bottom", 0.0, dpi));
    
    if margin_left == 0.0 && margin_top == 0.0 && margin_right == 0.0 && margin_bottom == 0.0 {
        let margin = get_attr_as_float_with_dpi(component, "margin", 0.0, dpi);
        if margin > 0.0 {
            return (margin, margin, margin, margin);
        }
    }
    
    (margin_left, margin_top, margin_right, margin_bottom)
}

fn get_attr_as_float_with_dpi(component: &Component, attr_name: &str, default: f32, dpi: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            convert_to_px(*value, unit.as_deref(), dpi)
        }
        _ => default,
    }
}

fn get_attr_as_float(component: &Component, attr_name: &str, default: f32) -> f32 {
    get_attr_as_float_with_dpi(component, attr_name, default, 96.0)
}

fn get_font_size(component: &Component) -> f32 {
    get_attr_as_float(component, "font_size", 14.0)
}

fn get_borders(component: &Component) -> (f32, f32, f32, f32) {
    get_borders_with_dpi(component, 96.0)
}

fn get_borders_with_dpi(component: &Component, dpi: f32) -> (f32, f32, f32, f32) {
    let border_left = get_attr_as_float_with_dpi(component, "border-left", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "border_left", 0.0, dpi));
    let border_top = get_attr_as_float_with_dpi(component, "border-top", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "border_top", 0.0, dpi));
    let border_right = get_attr_as_float_with_dpi(component, "border-right", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "border_right", 0.0, dpi));
    let border_bottom = get_attr_as_float_with_dpi(component, "border-bottom", 0.0, dpi)
        .max(get_attr_as_float_with_dpi(component, "border_bottom", 0.0, dpi));
    
    if border_left == 0.0 && border_top == 0.0 && border_right == 0.0 && border_bottom == 0.0 {
        let border = match component.attributes.get("border") {
            Some(AttrValue::Number(v, unit)) => convert_to_px(*v, unit.as_deref(), dpi),
            Some(AttrValue::Border(width_val, _, _)) => {
                match width_val.as_ref() {
                    AttrValue::Number(v, unit) => convert_to_px(*v, unit.as_deref(), dpi),
                    _ => 1.0,
                }
            }
            _ => 0.0,
        };
        if border > 0.0 {
            return (border, border, border, border);
        }
    }
    
    (border_left, border_top, border_right, border_bottom)
}

fn calculate_content_size(component: &Component, dimension: &str) -> f32 {
    let tag = component.tag.as_str();
    
    let font_size = get_font_size(component);
    let margins = get_margins(component);
    let paddings = get_padding(component);
    let borders = get_borders(component);
    
    match tag {
        "Label" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = text.len() as f32 * font_size * 0.6;
                    text_width + paddings.0 + paddings.2 + borders.0 + borders.2 + margins.0 + margins.2
                } else {
                    font_size + paddings.1 + paddings.3 + borders.1 + borders.3 + margins.1 + margins.3
                }
            } else {
                if dimension == "width" { 100.0 } else { font_size + paddings.1 + paddings.3 + borders.1 + borders.3 + margins.1 + margins.3 }
            }
        }
        "Input" => {
            if dimension == "width" { 
                200.0 + margins.0 + margins.2 
            } else { 
                font_size + paddings.1 + paddings.3 + borders.1 + borders.3 + margins.1 + margins.3 + 16.0
            }
        }
        "Button" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = text.len() as f32 * font_size * 0.6;
                    text_width + paddings.0 + paddings.2 + borders.0 + borders.2 + margins.0 + margins.2 + 20.0
                } else {
                    font_size + paddings.1 + paddings.3 + borders.1 + borders.3 + margins.1 + margins.3 + 8.0
                }
            } else {
                if dimension == "width" { 80.0 + margins.0 + margins.2 } else { font_size + paddings.1 + paddings.3 + borders.1 + borders.3 + margins.1 + margins.3 + 8.0 }
            }
        }
        "HLayout" | "VLayout" | "BoxLayout" => {
            let children = &component.children;
            if dimension == "width" {
                if tag == "HLayout" {
                    let mut total_width = 0.0;
                    for child in children {
                        let child_width = get_dimension(child, "width", 800.0, 600.0);
                        total_width += child_width;
                    }
                    total_width.max(100.0)
                } else {
                    let mut max_width: f32 = 0.0;
                    for child in children {
                        let child_width = get_dimension(child, "width", 800.0, 600.0);
                        max_width = max_width.max(child_width);
                    }
                    max_width.max(100.0)
                }
            } else {
                if tag == "VLayout" {
                    let mut total_height = 0.0;
                    for child in children {
                        let child_height = get_dimension(child, "height", 800.0, 600.0);
                        total_height += child_height;
                    }
                    total_height.max(50.0)
                } else {
                    let mut max_height: f32 = 0.0;
                    for child in children {
                        let child_height = get_dimension(child, "height", 800.0, 600.0);
                        max_height = max_height.max(child_height);
                    }
                    max_height.max(50.0)
                }
            }
        }
        "Tree" => {
            let row_height = component.attributes.get("row_height")
                .and_then(|v| if let AttrValue::Number(h, _) = v { Some(*h) } else { None })
                .unwrap_or(25.0);
            
            if dimension == "width" {
                200.0 + margins.0 + margins.2
            } else {
                let node_count = count_tree_nodes(component);
                let content_height = node_count as f32 * row_height;
                content_height.max(100.0) + margins.1 + margins.3
            }
        }
        _ => {
            if dimension == "width" { 100.0 } else { 50.0 }
        }
    }
}

fn count_tree_nodes(component: &Component) -> usize {
    let mut count = 0;
    for child in &component.children {
        count += 1 + count_tree_nodes(child);
    }
    count
}