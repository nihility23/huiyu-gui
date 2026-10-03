//! 甯冨眬瀹氫綅妯″潡
//! 
/// 瀹炵幇缁勪欢鐨勫竷灞€瀹氫綅绠楁硶锛岃礋璐ｆ牴鎹粍浠跺睘鎬у拰鐖跺鍣ㄧ害鏉燂紝
/// 璁＄畻姣忎釜缁勪欢鐨勪綅缃拰灏哄銆傛敮鎸佸绉嶅竷灞€妯″紡鍜岀獥鍙ｉ厤缃€?

use tracing::debug;
use crate::tree::tokenizer::{AttrValue, Component};

/// 灏嗘暟鍊艰浆鎹负鍍忕礌鍊硷紙鏍规嵁鍗曚綅绫诲瀷锛?
fn convert_to_px(value: f32, unit: Option<&str>) -> f32 {
    match unit {
        Some("hx") => value,
        Some("dp") => value * 96.0 / 160.0,
        Some("pt") => value * 96.0 / 72.0,
        Some("px") => value,
        _ => value,
    }
}

/// 鍒ゆ柇缁勪欢鏄惁涓烘诞鍔ㄧ粍浠讹紙涓嶅弬涓庡竷灞€璁＄畻锛屽彧鍦?Overlay 灞傚畾浣嶅睍绀猴級
fn is_floating_component(tag: &str) -> bool {
    matches!(tag, "Popup" | "Dialog" | "FileDialog" | "MessageBox" | "ProgressDialog" | "AnimalDialog")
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
        let mut config = Self::new();
        
        if let Some(AttrValue::String(title)) = component.attributes.get("title") {
            config.title = title.clone();
        }
        if let Some(AttrValue::Number(width, unit)) = component.attributes.get("width") {
            config.width = convert_to_px(*width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(height, unit)) = component.attributes.get("height") {
            config.height = convert_to_px(*height, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(x, unit)) = component.attributes.get("x") {
            config.x = convert_to_px(*x, unit.as_deref()) as i32;
        }
        if let Some(AttrValue::Number(y, unit)) = component.attributes.get("y") {
            config.y = convert_to_px(*y, unit.as_deref()) as i32;
        }
        if let Some(AttrValue::Number(min_width, unit)) = component.attributes.get("min_width")
            .or_else(|| component.attributes.get("min-width")) {
            config.min_width = convert_to_px(*min_width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(min_height, unit)) = component.attributes.get("min_height")
            .or_else(|| component.attributes.get("min-height")) {
            config.min_height = convert_to_px(*min_height, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(max_width, unit)) = component.attributes.get("max_width")
            .or_else(|| component.attributes.get("max-width")) {
            config.max_width = convert_to_px(*max_width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(max_height, unit)) = component.attributes.get("max_height")
            .or_else(|| component.attributes.get("max-height")) {
            config.max_height = convert_to_px(*max_height, unit.as_deref()) as u32;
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

    pub fn from_component_with_dpi(component: &Component, _dpi: f32) -> Self {
        Self::from_component(component)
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
}

pub fn locate(tree: &Vec<Component>) -> Vec<LayoutResult> {
    locate_impl(tree)
}

pub fn locate_with_dpi(tree: &Vec<Component>, _dpi: f32) -> Vec<LayoutResult> {
    locate(tree)
}

fn locate_impl(tree: &Vec<Component>) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    for (i, component) in tree.iter().enumerate() {
        if component.tag == "Window" {
            let config = WindowConfig::from_component(component);
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: config.width as f32,
                    parent_height: config.height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                };
                let result = locate_component(child, &context, child_idx, 0);
                children_layouts.push(result);
            }
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: config.width as f32,
                height: config.height as f32,
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: 800.0,
                parent_height: 600.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
            };
            let result = locate_component(component, &context, i, 0);
            results.push(result);
        }
    }
    results
}

pub fn locate_with_window_config(tree: &Vec<Component>) -> LocateResult {
    locate_with_window_config_and_size(tree, 0, 0)
}

pub fn locate_with_window_config_and_dpi(tree: &Vec<Component>, width: u32, height: u32, _dpi: f32) -> LocateResult {
    locate_with_window_config_and_size(tree, width, height)
}

pub fn locate_with_window_config_and_size(tree: &Vec<Component>, width: u32, height: u32) -> LocateResult {
    tracing::debug!("=== locate_with_window_config_and_size ===");
    tracing::debug!("Window size: {}x{}", width, height);
    
    let mut window_config: Option<WindowConfig> = None;
    let mut results = Vec::new();
    
    tracing::debug!("Root context: width={}, height={}", width, height);
    
    for (i, component) in tree.iter().enumerate() {
        tracing::debug!("Processing root component {}: {}", i, component.tag);
        if component.tag == "Window" {
            let mut config = WindowConfig::from_component(component);
            let final_width = if width > 0 { width } else { config.width };
            let final_height = if height > 0 { height } else { config.height };
            config.width = final_width;
            config.height = final_height;
            window_config = Some(config);
            
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: final_width as f32,
                    parent_height: final_height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                };
                let result = locate_component(child, &context, child_idx, 0);
                tracing::debug!("Layout {}: x={}, y={}, width={}, height={}", child.id, result.x, result.y, result.width, result.height);
                children_layouts.push(result);
            }
            
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: final_width as f32,
                height: final_height as f32,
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
            };
            let result = locate_component(component, &context, i, 0);
            tracing::debug!("Layout {}: x={}, y={}, width={}, height={}", component.id, result.x, result.y, result.width, result.height);
            results.push(result);
        }
    }
    
    LocateResult {
        layouts: results,
        window_config,
    }
}

pub fn locate_with_size(components: &[Component], width: u32, height: u32) -> Vec<LayoutResult> {
    locate_with_size_impl(components, width, height)
}

pub fn locate_with_size_and_dpi(components: &[Component], width: u32, height: u32, _dpi: f32) -> Vec<LayoutResult> {
    locate_with_size(components, width, height)
}

fn locate_with_size_impl(components: &[Component], width: u32, height: u32) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    
    for (i, component) in components.iter().enumerate() {
        if component.tag == "Window" {
            // Window 缁勪欢闇€瑕佺壒娈婂鐞嗭細浣跨敤瀹為檯绐楀彛灏哄浣滀负瀛愮粍浠剁殑鐖朵笂涓嬫枃锛?
            // 鑰屼笉鏄?Window 鑷韩鐨?width/height 灞炴€?
            let config = WindowConfig::from_component(component);
            let final_width = if width > 0 { width } else { config.width };
            let final_height = if height > 0 { height } else { config.height };
            
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: final_width as f32,
                    parent_height: final_height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                };
                let result = locate_component(child, &context, child_idx, 0);
                children_layouts.push(result);
            }
            
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: final_width as f32,
                height: final_height as f32,
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: width as f32,
                parent_height: height as f32,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
            };
            let result = locate_component(component, &context, i, 0);
            results.push(result);
        }
    }
    
    results
}

pub fn locate_multi_window(tree: &Vec<Component>) -> MultiWindowResult {
    locate_multi_window_impl(tree)
}

pub fn locate_multi_window_with_dpi(tree: &Vec<Component>, _dpi: f32) -> MultiWindowResult {
    locate_multi_window(tree)
}

fn locate_multi_window_impl(tree: &Vec<Component>) -> MultiWindowResult {
    let mut windows = Vec::new();
    let mut non_window_layouts = Vec::new();
    
    for component in tree.iter() {
        if component.tag == "Window" {
            let config = WindowConfig::from_component(component);
            let mut layouts = Vec::new();
            
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: config.width as f32,
                    parent_height: config.height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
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

fn locate_component(component: &Component, context: &LayoutContext, _index: usize, depth: usize) -> LayoutResult {
    // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庣埗瀹瑰櫒甯冨眬璁＄畻
    if is_floating_component(&component.tag) {
        let fx = get_attr_as_float(component, "x", 0.0);
        let fy = get_attr_as_float(component, "y", 0.0);
        let fw = get_attr_as_float(component, "width", 200.0);
        let fh = get_attr_as_float(component, "height", 150.0);

        return LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x: fx,
            y: fy,
            width: fw,
            height: fh,
            children: Vec::new(),
        };
    }

    let (x, y, mut width, mut height) = calculate_position_and_size(component, context);
    
    let id = component.id;
    let name = component.tag.clone();
    
    let has_weight = component.attributes.get("weight").is_some();
    let is_height_zero = height.abs() < 0.0001;
    let is_width_zero = width.abs() < 0.0001;
    
    // 甯?weight 涓斿搴︽樉寮忎负 0锛堝 `width: 0 weight: 1`锛夛細calculate_position_and_size
    // 鍐呯殑 get_dimension 浼氭寜鍘熷 Number(0) 鐩存帴杩斿洖 0锛屽拷鐣ョ埗瀹瑰櫒鎸夋潈閲嶇畻鍑虹殑瀹為檯瀹藉害锛?
    // 瀵艰嚧璇ュ瓙缁勪欢锛堝強 ScrollView 杩欑被瀹瑰櫒鍐呭锛夊搴﹀缂╀负 0 鑰屼笉鍙銆備笌涓嬫柟楂樺害瀵圭О澶勭悊锛?
    // 鍥炴敹鐖朵笂涓嬫枃锛坈ontext.parent_width 宸插惈鐖剁骇鏉冮噸鍒嗛厤缁撴灉锛変綔涓烘湁鏁堝搴︺€?
    let mut effective_width = width;
    if has_weight && is_width_zero && context.parent_width > 0.0 {
        let margins = get_margins(component);
        let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2;
        effective_width = (available_width - margins.0 - margins.2).max(0.0);
    }
    
    let mut effective_height = height;
    if has_weight && is_height_zero && context.parent_height > 0.0 {
        let margins = get_margins(component);
        let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3;
        effective_height = available_height - margins.1 - margins.3;
    }
    
    let child_context = LayoutContext {
        parent_x: x,
        parent_y: y,
        parent_width: effective_width,
        parent_height: effective_height,
        parent_padding: get_padding(component),
    };
    
    let (children_results, actual_height) = calculate_children_layout(component, &child_context, depth + 1);
    
    if has_weight && is_width_zero {
        width = effective_width;
    }
    
    if has_weight && is_height_zero {
        height = if effective_height > 0.0 {
            effective_height
        } else if actual_height > 0.0 {
            actual_height
        } else {
            0.0
        };
    }
    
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

    if parent.tag == "GridLayout" {
        return calculate_grid_layout(parent, context, depth);
    }

    if parent.tag == "FrameLayout" {
        return calculate_frame_layout(parent, context, depth);
    }

    if parent.tag == "List" {
        return calculate_list_layout(parent, context, depth);
    }

    if parent.tag == "Form" {
        return calculate_form_layout(parent, context, depth);
    }
    
    let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2;
    let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));

    // 缁熻闈炴诞鍔ㄥ瓙缁勪欢鏁伴噺锛堢敤浜庨棿璺濊绠楋級
    let non_floating_count = parent.children.iter().filter(|c| !is_floating_component(&c.tag)).count();

    let mut fixed_width = 0.0;
    let mut fixed_height = 0.0;
    let mut total_weight_x = 0;
    let mut total_weight_y = 0;
    let weight_border_width = 0.0;
    let weight_border_height = 0.0;
    let mut match_parent_count_x = 0;
    let mut match_parent_count_y = 0;

    for child in &parent.children {
        // 娴姩缁勪欢涓嶅弬涓庡昂瀵歌绠?
        if is_floating_component(&child.tag) {
            continue;
        }
        
        // TabPage/TabItem 鐢?TabControl 鍐呴儴绠＄悊甯冨眬锛屼笉鍙備笌鐖跺鍣ㄧ殑灏哄璁＄畻
        if child.tag == "TabPage" || child.tag == "TabItem" {
            continue;
        }

        match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                total_weight_x += w;
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref());
                if px_value.abs() > 0.0001 {
                    fixed_width += px_value;
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_x += w;
                    } else {
                        total_weight_x += 1;
                    }
                }
            }
            Some(AttrValue::MatchParent) => {
                match_parent_count_x += 1;
            }
            Some(AttrValue::WrapContent) => {
                let content_size = calculate_content_size(child, "width");
                fixed_width += content_size;
                debug!("DEBUG [{}] Child {}: width=WrapContent, content_size={}, added to fixed_width", depth, child.tag, content_size);
            }
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_x += w;
                } else {
                    fixed_width += calculate_content_size(child, "width");
                }
            }
        }
        
        match child.attributes.get("height") {
            Some(AttrValue::Weight(w)) => {
                total_weight_y += w;
                debug!("DEBUG [{}] Child {}: height=Weight({}), added to total_weight_y", depth, child.tag, w);
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref());
                if px_value.abs() > 0.0001 {
                    fixed_height += px_value;
                    debug!("DEBUG [{}] Child {}: height=Number({}), added to fixed_height", depth, child.tag, v);
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_y += w;
                        debug!("DEBUG [{}] Child {}: height=0, weight={}, added to total_weight_y", depth, child.tag, w);
                    } else {
                        total_weight_y += 1;
                        debug!("DEBUG [{}] Child {}: height=0, no weight, added 1 to total_weight_y", depth, child.tag);
                    }
                }
            }
            Some(AttrValue::MatchParent) => {
                match_parent_count_y += 1;
                debug!("DEBUG [{}] Child {}: height=MatchParent, match_parent_count_y={}", depth, child.tag, match_parent_count_y);
            }
            Some(AttrValue::WrapContent) => {
                let content_size = calculate_content_size(child, "height");
                fixed_height += content_size;
                debug!("DEBUG [{}] Child {}: height=WrapContent, content_size={}, added to fixed_height", depth, child.tag, content_size);
            }
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_y += w;
                    debug!("[{}] Child {}: no height, weight={}, added to total_weight_y", depth, child.tag, w);
                } else {
                    let content_size = calculate_content_size(child, "height");
                    fixed_height += content_size;
                    debug!("[{}] Child {}: no height, no weight, content_size={}", depth, child.tag, content_size);
                }
            }
        }
    }
    
    if non_floating_count > 1 && space > 0.0 {
        fixed_width += space * (non_floating_count - 1) as f32;
        fixed_height += space * (non_floating_count - 1) as f32;
    }
    
    let weight_available_width = (available_width - fixed_width - weight_border_width).max(0.0);
    let weight_available_height = (available_height - fixed_height - weight_border_height).max(0.0);
    
    let match_parent_unit_width = if match_parent_count_x > 0 {
        weight_available_width / match_parent_count_x as f32
    } else {
        0.0
    };
    let match_parent_unit_height = if match_parent_count_y > 0 {
        weight_available_height / match_parent_count_y as f32
    } else {
        0.0
    };
    
    let mut results = Vec::new();
    
    let is_vertical = parent.tag == "VLayout";
    let mut offset_x = 0.0f32;
    let mut offset_y = 0.0f32;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));
    
    for child in &parent.children {
        if !is_vertical {
            let _width_contribution = match child.attributes.get("width") {
                Some(AttrValue::Number(v, unit)) if v.abs() > 0.0001 => {
                    let px_value = convert_to_px(*v, unit.as_deref());
                    px_value
                }
                Some(AttrValue::MatchParent) => 0.0,
                Some(AttrValue::Weight(_)) => 0.0,
                _ => {
                    calculate_content_size(child, "width")
                }
            };
        }
        
        if is_vertical {
            let _height_contribution = match child.attributes.get("height") {
                Some(AttrValue::Number(v, unit)) if v.abs() > 0.0001 => {
                    let px_value = convert_to_px(*v, unit.as_deref());
                    px_value
                }
                Some(AttrValue::MatchParent) => 0.0,
                Some(AttrValue::Weight(_)) => 0.0,
                _ => {
                    calculate_content_size(child, "height")
                }
            };
        }
    }
    
    let available_width_without_border = available_width;
    let available_height_without_border = available_height;
    
    for (i, child) in parent.children.iter().enumerate() {
        // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庡竷灞€鍋忕Щ
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);

            let child_result = LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: fx,
                y: fy,
                width: fw,
                height: fh,
                children: Vec::new(),
            };
            results.push(child_result);
            continue;
        }
        
        // TabPage/TabItem 鐢?TabControl 鍐呴儴绠＄悊甯冨眬锛屼笉鍙備笌鐖跺鍣ㄧ殑甯冨眬璁＄畻
        if child.tag == "TabPage" || child.tag == "TabItem" {
            continue;
        }

        let child_borders = get_borders(child);
        let child_width = match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                if total_weight_x > 0 {
                    weight_available_width * (*w as f32) / (total_weight_x as f32)
                } else {
                    calculate_content_size(child, "width")
                }
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = convert_to_px(*v, unit.as_deref());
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
                    match_parent_unit_width.max(0.0)
                };
                debug!("DEBUG [{}] Child {}: width=MatchParent, is_vertical={}, result={}",
                         depth, child.tag, is_vertical, w);
                w
            }
            Some(AttrValue::WrapContent) => {
                let w = calculate_content_size(child, "width");
                debug!("DEBUG [{}] Child {}: width=WrapContent, result={}", depth, child.tag, w);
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
                let px_value = convert_to_px(*v, unit.as_deref());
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
                    match_parent_unit_height.max(0.0)
                } else {
                    available_height_without_border.max(0.0)
                };
                debug!("DEBUG [{}] Child {}: height=MatchParent, is_vertical={}, result={}", depth, child.tag, is_vertical, h);
                h
            }
            Some(AttrValue::WrapContent) => {
                let h = calculate_content_size(child, "height");
                debug!("DEBUG [{}] Child {}: height=WrapContent, result={}", depth, child.tag, h);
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
            parent_x: context.parent_x + context.parent_padding.0 + offset_x,
            parent_y: context.parent_y + context.parent_padding.1 + offset_y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding(child),
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
        
        let child_margins = get_margins(child);
        if is_vertical {
            debug!("DEBUG [{}] After child {}: offset_y={}, child_height={}, borders=({},{}), margins=({},{}), space={}",
                     depth, child.tag, offset_y, child_height, child_borders.1, child_borders.3, child_margins.1, child_margins.3, space);
            offset_y += child_height + child_margins.1 + child_margins.3;
            // 浠呭綋鍚庣画杩樻湁闈炴诞鍔ㄥ瓙缁勪欢鏃舵墠娣诲姞闂磋窛
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag));
            if has_next_non_floating {
                offset_y += space;
            }
            debug!("DEBUG [{}] New offset_y={}", depth, offset_y);
        } else {
            offset_x += child_width + child_margins.0 + child_margins.2;
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag));
            if has_next_non_floating {
                offset_x += space;
            }
        }
    }
    
    let actual_height = if is_vertical { offset_y } else { available_height };
    (results, actual_height)
}

/// 将 Form 级配置（label-width / label-position / inline / show-message /
/// hide-required-asterisk）下沉到其直接子 FormItem 上未显式设置的项。
/// 这样布局引擎与 widget 构建都能从 FormItem 自身读到一致的有效值，
/// 无需在两者间传递父容器上下文。
pub fn propagate_form_attrs(tree: &mut Vec<Component>) {
    for node in tree.iter_mut() {
        if node.tag == "Form" {
            let lw = node.attributes.get("label-width").cloned();
            let lp = node.attributes.get("label-position").cloned();
            let inline = node.attributes.get("inline").cloned();
            let show_msg = node.attributes.get("show-message").cloned();
            let hide_ast = node.attributes.get("hide-required-asterisk").cloned();
            for item in node.children.iter_mut() {
                if item.tag != "FormItem" {
                    continue;
                }
                if let Some(v) = lw.clone() {
                    item.attributes.entry("label-width".to_string()).or_insert(v);
                }
                if let Some(v) = lp.clone() {
                    item.attributes.entry("label-position".to_string()).or_insert(v);
                }
                if let Some(v) = inline.clone() {
                    item.attributes.entry("inline".to_string()).or_insert(v);
                }
                if let Some(v) = show_msg.clone() {
                    item.attributes.entry("show-message".to_string()).or_insert(v);
                }
                if let Some(v) = hide_ast.clone() {
                    item.attributes.entry("hide-required-asterisk".to_string()).or_insert(v);
                }
            }
        }
        propagate_form_attrs(&mut node.children);
    }
}

/// 计算 Form 容器的直接子级（FormItem）布局。
/// Form 为纵向（或 inline 横向）容器，每个 FormItem 占一行；行内按 label-width
/// 与 label-position 划分出标签区与字段区，字段子组件经 locate_component 定位到
/// 标签右侧/下方的内容区。FormItem 组件自身负责渲染标签文本、必填星号与错误提示。
fn calculate_form_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let padding = context.parent_padding;
    let borders = get_borders(parent);
    let available_width = (context.parent_width - padding.0 - padding.2 - borders.0 - borders.2).max(0.0);
    let start_x = context.parent_x + padding.0 + borders.0;
    let start_y = context.parent_y + padding.1 + borders.1;

    let inline = matches!(parent.attributes.get("inline"), Some(AttrValue::Bool(true)));
    let gap = get_attr_as_float(parent, "space", 0.0).max(get_attr_as_float(parent, "gap", 0.0));

    let mut results = Vec::new();
    let mut cur_x = start_x;
    let mut cur_y = start_y;
    let mut max_row_height = 0.0f32;

    for child in &parent.children {
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);
            results.push(LayoutResult { id: child.id, name: child.tag.clone(), x: fx, y: fy, width: fw, height: fh, children: Vec::new() });
            continue;
        }

        if child.tag != "FormItem" {
            let ctx = LayoutContext {
                parent_x: cur_x,
                parent_y: cur_y,
                parent_width: available_width,
                parent_height: 0.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
            };
            let r = locate_component(child, &ctx, results.len(), depth);
            let (rw, rh) = (r.width, r.height);
            max_row_height = max_row_height.max(rh);
            results.push(r);
            if inline {
                cur_x += rw + if gap > 0.0 { gap } else { 18.0 };
            } else {
                cur_y += rh + if gap > 0.0 { gap } else { 6.0 };
            }
            continue;
        }

        let lw = get_attr_as_float(child, "label-width", 80.0);
        let label_position = get_attr_as_string(child, "label-position").unwrap_or_else(|| "right".to_string());
        let field = child.children.iter().find(|c| !is_floating_component(&c.tag));

        let field_h = field.map(|f| get_dimension(f, "height", available_width, 34.0)).unwrap_or(34.0).max(28.0);
        let label_h = if label_position == "top" { 26.0 } else { 0.0 };
        let error_h = 20.0;
        let auto_row_h = get_attr_as_float(child, "height", 0.0);
        let row_h = if auto_row_h > 0.0 { auto_row_h } else { label_h + field_h + error_h + 6.0 };

        let row_w = if inline {
            let field_w = field.map(|f| get_dimension(f, "width", available_width, 220.0)).unwrap_or(220.0);
            let content_w = if label_position == "top" { field_w } else { lw + field_w };
            (content_w + 16.0).max(120.0)
        } else {
            available_width
        };

        let (fx, fy, fw, fh) = if label_position == "top" {
            (cur_x, cur_y + label_h, row_w, field_h)
        } else {
            (cur_x + lw, cur_y, (row_w - lw).max(0.0), field_h)
        };

        let mut child_results = Vec::new();
        if let Some(f) = field {
            let fctx = LayoutContext {
                parent_x: fx,
                parent_y: fy,
                parent_width: fw,
                parent_height: fh,
                parent_padding: get_padding(f),
            };
            child_results.push(locate_component(f, &fctx, 0, depth));
        }

        results.push(LayoutResult {
            id: child.id,
            name: child.tag.clone(),
            x: cur_x,
            y: cur_y,
            width: row_w,
            height: row_h,
            children: child_results,
        });

        max_row_height = max_row_height.max(row_h);
        if inline {
            cur_x += row_w + if gap > 0.0 { gap } else { 18.0 };
        } else {
            cur_y += row_h + if gap > 0.0 { gap } else { 6.0 };
        }
    }

    let actual_height = if inline { max_row_height } else { cur_y - start_y };
    (results, actual_height)
}

fn calculate_box_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    let h_align = get_attr_as_string(parent, "h-align").unwrap_or_else(|| "left".to_string());
    let v_align = get_attr_as_string(parent, "v-align").unwrap_or_else(|| "top".to_string());
    
    let mut results = Vec::new();
    let mut max_child_height = 0.0f32;
    let mut _total_child_width = 0.0f32;
    
    let mut child_sizes: Vec<(f32, f32)> = Vec::new();
    for child in &parent.children {
        // 娴姩缁勪欢涓嶅弬涓庡昂瀵歌绠楋紝鍗犱綅淇濇寔绱㈠紩瀵归綈
        if is_floating_component(&child.tag) {
            child_sizes.push((0.0, 0.0));
            continue;
        }

        let child_margins = get_margins(child);
        
        let child_width = get_dimension(child, "width", 
            available_width,
            available_height);
        let child_height = get_dimension(child, "height",
            available_width,
            available_height);
        
        child_sizes.push((child_width, child_height));
        _total_child_width += child_width + child_margins.0 + child_margins.2;
        max_child_height = max_child_height.max(child_height + child_margins.1 + child_margins.3);
    }
    
    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;
    
    for (i, child) in parent.children.iter().enumerate() {
        // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍?
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);

            let child_result = LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: fx,
                y: fy,
                width: fw,
                height: fh,
                children: Vec::new(),
            };
            results.push(child_result);
            continue;
        }

        let (child_width, child_height) = child_sizes[i];
        let child_margins = get_margins(child);
        
        let x = match h_align.to_lowercase().as_str() {
            "center" => start_x + (available_width - child_width - child_margins.0 - child_margins.2) / 2.0 + child_margins.0,
            "right" => start_x + available_width - child_width - child_margins.2,
            _ => start_x + child_margins.0,
        };
        
        let y = match v_align.to_lowercase().as_str() {
            "center" => start_y + (available_height - child_height - child_margins.1 - child_margins.3) / 2.0 + child_margins.1,
            "bottom" => start_y + available_height - child_height - child_margins.3,
            _ => start_y + child_margins.1,
        };
        
        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding(child),
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
    }
    
    (results, max_child_height)
}

// GridLayout: arrange non-floating children into an equal-cell grid (row-major flow).
// Attributes:
//   columns / cols : number of columns (default: derived from rows, or 1 row of all children)
//   rows           : number of rows (optional)
//   space / gap / spacing : gap between cells
//   column-width / col-width : fixed cell width (optional)
//   row-height              : fixed cell height (optional)
fn calculate_grid_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;

    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;

    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0))
        .max(get_attr_as_float(parent, "spacing", 0.0));

    // Collect grid cells (non-floating children participate in the grid flow).
    let cell_count = parent.children.iter().filter(|c| !is_floating_component(&c.tag)).count();

    let columns = get_attr_as_float(parent, "columns", 0.0)
        .max(get_attr_as_float(parent, "cols", 0.0)) as usize;
    let rows_attr = get_attr_as_float(parent, "rows", 0.0) as usize;

    let cols = if columns > 0 {
        columns
    } else if rows_attr > 0 {
        if rows_attr >= cell_count { cell_count.max(1) } else { (cell_count + rows_attr - 1) / rows_attr }
    } else {
        cell_count.max(1)
    };
    let rows = if rows_attr > 0 {
        rows_attr
    } else {
        (cell_count + cols - 1) / cols
    };

    let col_w = get_attr_as_float(parent, "column-width", 0.0)
        .max(get_attr_as_float(parent, "col-width", 0.0));
    let row_h = get_attr_as_float(parent, "row-height", 0.0);

    let cell_width = if col_w > 0.0 {
        col_w
    } else if cols > 0 {
        ((available_width - space * (cols.saturating_sub(1)) as f32) / cols as f32).max(0.0)
    } else {
        0.0
    };
    let cell_height = if row_h > 0.0 {
        row_h
    } else if rows > 0 {
        ((available_height - space * (rows.saturating_sub(1)) as f32) / rows as f32).max(0.0)
    } else {
        0.0
    };

    let mut results = Vec::new();
    let mut grid_index = 0usize;

    for child in &parent.children {
        // Floating component: use its own x/y as absolute coordinates.
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);
            results.push(LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: fx,
                y: fy,
                width: fw,
                height: fh,
                children: Vec::new(),
            });
            continue;
        }

        let r = grid_index / cols;
        let c = grid_index % cols;
        let x = start_x + c as f32 * (cell_width + space);
        let y = start_y + r as f32 * (cell_height + space);

        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: cell_width,
            parent_height: cell_height,
            parent_padding: get_padding(child),
        };

        let child_result = locate_component(child, &child_context, grid_index, depth);
        results.push(child_result);
        grid_index += 1;
    }

    let total_height = if rows > 0 {
        rows as f32 * cell_height + space * (rows.saturating_sub(1)) as f32
    } else {
        0.0
    };
    (results, total_height)
}

// FrameLayout (stacking / overlay layout, like Android's FrameLayout):
// all non-floating children are stacked into the SAME content area of the container,
// each resolved to its own size. Children are emitted in .ui declaration order and the
// later-declared child visually overlaps the earlier ones (single render pass => z-order
// follows declaration order). A child may align itself within the frame via its own
// h-align / v-align attributes; container-level h-align / v-align act as the default,
// falling back to top-left.
fn calculate_frame_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;

    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;

    let frame_h_align = get_attr_as_string(parent, "h-align").unwrap_or_else(|| "left".to_string());
    let frame_v_align = get_attr_as_string(parent, "v-align").unwrap_or_else(|| "top".to_string());

    let mut results = Vec::new();
    let mut max_child_height = 0.0f32;

    for (i, child) in parent.children.iter().enumerate() {
        // Floating component: use its own x/y as absolute coordinates.
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);
            results.push(LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: fx,
                y: fy,
                width: fw,
                height: fh,
                children: Vec::new(),
            });
            continue;
        }

        let child_margins = get_margins(child);
        let child_width = get_dimension(child, "width", available_width, available_height);
        let child_height = get_dimension(child, "height", available_width, available_height);

        // Child's own h-align/v-align overrides the container default.
        let h_align = get_attr_as_string(child, "h-align").unwrap_or_else(|| frame_h_align.clone());
        let v_align = get_attr_as_string(child, "v-align").unwrap_or_else(|| frame_v_align.clone());

        let x = match h_align.to_lowercase().as_str() {
            "center" => start_x + (available_width - child_width - child_margins.0 - child_margins.2) / 2.0 + child_margins.0,
            "right" => start_x + available_width - child_width - child_margins.2,
            _ => start_x + child_margins.0,
        };
        let y = match v_align.to_lowercase().as_str() {
            "center" => start_y + (available_height - child_height - child_margins.1 - child_margins.3) / 2.0 + child_margins.1,
            "bottom" => start_y + available_height - child_height - child_margins.3,
            _ => start_y + child_margins.1,
        };

        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding(child),
        };

        let child_result = locate_component(child, &child_context, i, depth);
        max_child_height = max_child_height.max(child_height + child_margins.1 + child_margins.3);
        results.push(child_result);
    }

    (results, max_child_height)
}

fn calculate_list_layout(parent: &Component, context: &LayoutContext, _depth: usize) -> (Vec<LayoutResult>, f32) {
    let mut results = Vec::new();

    for child in &parent.children {
        if child.tag == "ListItemLayout" {
            let child_result = LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: context.parent_x,
                y: context.parent_y,
                width: context.parent_width,
                height: context.parent_height,
                children: Vec::new(),
            };
            results.push(child_result);
        }
    }

    (results, context.parent_height)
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
    let margins = get_margins(component);
    
    let available_width = context.parent_width - padding.0 - padding.2;
    let available_height = context.parent_height - padding.1 - padding.3;
    
    let x = context.parent_x + padding.0 + margins.0;
    let y = context.parent_y + padding.1 + margins.1;
    
    let width = get_dimension(component, "width", available_width - margins.0 - margins.2, available_height);
    let height = get_dimension(component, "height", available_width, available_height - margins.1 - margins.3);
    
    (x, y, width, height)
}

fn get_dimension(component: &Component, attr_name: &str, available_width: f32, available_height: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            convert_to_px(*value, unit.as_deref())
        }
        Some(AttrValue::Weight(_)) => {
            if attr_name == "width" {
                available_width
            } else {
                available_height
            }
        }
        Some(AttrValue::MatchParent) => {
            if attr_name == "width" {
                available_width
            } else {
                available_height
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

/// 灏?CSS 椋庢牸鐨勭洅瀛愮畝鍐欏€硷紙1~4 涓級灞曞紑涓哄洓杈?(left, top, right, bottom)銆?
/// 浠呭綋灞炴€т负 AttrValue::Values 涓斿叏閮ㄥ厓绱犻兘鏄暟瀛楁椂鐢熸晥锛屽惁鍒欒繑鍥?None銆?
/// 鍊间釜鏁伴伒寰?CSS 绾﹀畾锛?
/// - 1 鍊?鈫?鍥涜竟鐩稿悓
/// - 2 鍊?鈫?[鍨傜洿(涓?涓?, 姘村钩(宸?鍙?]
/// - 3 鍊?鈫?[涓? 宸?鍙? 涓媇
/// - 4 鍊?鈫?[涓? 鍙? 涓? 宸
fn expand_box_shorthand(attr: &AttrValue) -> Option<(f32, f32, f32, f32)> {
    let vs = match attr {
        AttrValue::Values(vs) => vs,
        _ => return None,
    };
    if vs.is_empty() || vs.len() > 4 {
        return None;
    }
    let mut nums: Vec<f32> = Vec::with_capacity(vs.len());
    for v in vs {
        match v {
            AttrValue::Number(n, u) => nums.push(convert_to_px(*n, u.as_deref())),
            _ => return None, // 鍚潪鏁板瓧鍊硷紝涓嶅綋浣滅洅瀛愮畝鍐?
        }
    }
    let (top, right, bottom, left) = match nums.len() {
        1 => (nums[0], nums[0], nums[0], nums[0]),
        2 => (nums[0], nums[1], nums[0], nums[1]),
        3 => (nums[0], nums[1], nums[2], nums[1]),
        4 => (nums[0], nums[1], nums[2], nums[3]),
        _ => unreachable!(),
    };
    Some((left, top, right, bottom))
}

fn get_padding(component: &Component) -> (f32, f32, f32, f32) {
    let padding_left = get_attr_as_float(component, "padding-left", 0.0)
        .max(get_attr_as_float(component, "padding_left", 0.0));
    let padding_top = get_attr_as_float(component, "padding-top", 0.0)
        .max(get_attr_as_float(component, "padding_top", 0.0));
    let padding_right = get_attr_as_float(component, "padding-right", 0.0)
        .max(get_attr_as_float(component, "padding_right", 0.0));
    let padding_bottom = get_attr_as_float(component, "padding-bottom", 0.0)
        .max(get_attr_as_float(component, "padding_bottom", 0.0));
    
    if padding_left == 0.0 && padding_top == 0.0 && padding_right == 0.0 && padding_bottom == 0.0 {
        // 绠€鍐欏舰寮忥細鏀寔 CSS 椋庢牸鐨?1~4 涓€硷紙濡?padding: 10px 20px锛?
        if let Some(v) = component.attributes.get("padding") {
            if let Some(box4) = expand_box_shorthand(v) {
                return box4;
            }
        }
        let padding = get_attr_as_float(component, "padding", 0.0);
        if padding > 0.0 {
            return (padding, padding, padding, padding);
        }
    }
    
    (padding_left, padding_top, padding_right, padding_bottom)
}

fn get_margins(component: &Component) -> (f32, f32, f32, f32) {
    let margin_left = get_attr_as_float(component, "margin-left", 0.0)
        .max(get_attr_as_float(component, "margin_left", 0.0));
    let margin_top = get_attr_as_float(component, "margin-top", 0.0)
        .max(get_attr_as_float(component, "margin_top", 0.0));
    let margin_right = get_attr_as_float(component, "margin-right", 0.0)
        .max(get_attr_as_float(component, "margin_right", 0.0));
    let margin_bottom = get_attr_as_float(component, "margin-bottom", 0.0)
        .max(get_attr_as_float(component, "margin_bottom", 0.0));
    
    if margin_left == 0.0 && margin_top == 0.0 && margin_right == 0.0 && margin_bottom == 0.0 {
        // 绠€鍐欏舰寮忥細鏀寔 CSS 椋庢牸鐨?1~4 涓€硷紙濡?margin: 10px 20px锛?
        if let Some(v) = component.attributes.get("margin") {
            if let Some(box4) = expand_box_shorthand(v) {
                return box4;
            }
        }
        let margin = get_attr_as_float(component, "margin", 0.0);
        if margin > 0.0 {
            return (margin, margin, margin, margin);
        }
    }
    
    (margin_left, margin_top, margin_right, margin_bottom)
}

fn get_attr_as_float(component: &Component, attr_name: &str, default: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            convert_to_px(*value, unit.as_deref())
        }
        _ => default,
    }
}

fn get_borders(component: &Component) -> (f32, f32, f32, f32) {
    let border_left = get_attr_as_float(component, "border-left", 0.0)
        .max(get_attr_as_float(component, "border_left", 0.0));
    let border_top = get_attr_as_float(component, "border-top", 0.0)
        .max(get_attr_as_float(component, "border_top", 0.0));
    let border_right = get_attr_as_float(component, "border-right", 0.0)
        .max(get_attr_as_float(component, "border_right", 0.0));
    let border_bottom = get_attr_as_float(component, "border-bottom", 0.0)
        .max(get_attr_as_float(component, "border_bottom", 0.0));
    
    if border_left == 0.0 && border_top == 0.0 && border_right == 0.0 && border_bottom == 0.0 {
        let border = match component.attributes.get("border") {
            Some(AttrValue::Number(v, unit)) => convert_to_px(*v, unit.as_deref()),
            Some(AttrValue::Border(width_val, _, _)) => {
                match width_val.as_ref() {
                    AttrValue::Number(v, unit) => convert_to_px(*v, unit.as_deref()),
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
    
    let font_size = get_attr_as_float(component, "font_size", 14.0);
    let margins = get_margins(component);
    let paddings = get_padding(component);
    let _borders = get_borders(component);
    
    match tag {
        "Label" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = text.len() as f32 * font_size * 0.6;
                    text_width + paddings.0 + paddings.2 + margins.0 + margins.2
                } else {
                    font_size + paddings.1 + paddings.3 + margins.1 + margins.3
                }
            } else {
                if dimension == "width" { 100.0 } else { font_size + paddings.1 + paddings.3 + margins.1 + margins.3 }
            }
        }
        "Input" => {
            if dimension == "width" { 
                200.0 + margins.0 + margins.2 
            } else { 
                font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 16.0
            }
        }
        "Button" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = text.len() as f32 * font_size * 0.6;
                    text_width + paddings.0 + paddings.2 + margins.0 + margins.2 + 20.0
                } else {
                    font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 8.0
                }
            } else {
                if dimension == "width" { 80.0 + margins.0 + margins.2 } else { font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 8.0 }
            }
        }
        "HLayout" | "VLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" => {
            // 内容尺寸必须与真实定位路径(calculate_children_layout)一致：
            // 子组件是从 padding+border 内侧开始排布的，且沿主轴累加时会加入 space/gap。
            // 若此处只累加子组件尺寸而漏掉容器自身 padding/border 与子间距，
            // wrap_content 容器算出的高度/宽度会小于内容实际占据范围，
            // 导致子组件（及其文字）溢出到容器背景之外。
            let children: Vec<&Component> = component.children.iter()
                .filter(|c| !is_floating_component(&c.tag))
                .collect();
            let space = get_attr_as_float(component, "space", 0.0)
                .max(get_attr_as_float(component, "gap", 0.0));
            let total_space = if children.len() > 1 { space * (children.len() - 1) as f32 } else { 0.0 };
            let extra_w = paddings.0 + paddings.2 + _borders.0 + _borders.2;
            let extra_h = paddings.1 + paddings.3 + _borders.1 + _borders.3;

            if dimension == "width" {
                if tag == "HLayout" {
                    let mut total_width = extra_w + total_space;
                    for child in &children {
                        let child_width = get_dimension(child, "width", 800.0, 600.0);
                        total_width += child_width;
                    }
                    total_width.max(100.0)
                } else {
                    let mut max_width: f32 = 0.0;
                    for child in &children {
                        let child_width = get_dimension(child, "width", 800.0, 600.0);
                        max_width = max_width.max(child_width);
                    }
                    (max_width + extra_w).max(100.0)
                }
            } else {
                if tag == "VLayout" {
                    let mut total_height = extra_h + total_space;
                    for child in &children {
                        let child_height = get_dimension(child, "height", 800.0, 600.0);
                        total_height += child_height;
                    }
                    total_height.max(50.0)
                } else {
                    let mut max_height: f32 = 0.0;
                    for child in &children {
                        let child_height = get_dimension(child, "height", 800.0, 600.0);
                        max_height = max_height.max(child_height);
                    }
                    (max_height + extra_h).max(50.0)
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
        "List" => {
            let item_height = get_attr_as_float(component, "item_height", 50.0);
            let item_count = component.attributes.get("item-count")
                .or(component.attributes.get("count"))
                .and_then(|v| match v {
                    AttrValue::Number(n, _) => Some(*n as usize),
                    _ => None,
                })
                .unwrap_or(0);

            if dimension == "width" {
                200.0 + margins.0 + margins.2
            } else {
                let content_height = item_count as f32 * item_height;
                content_height.max(100.0) + margins.1 + margins.3
            }
        }
        "Select" => {
            // Select wrap_content: font_size + vertical_padding * 2
            let vertical_padding = 8.0;
            if dimension == "width" {
                150.0 + margins.0 + margins.2
            } else {
                font_size + vertical_padding * 2.0 + margins.1 + margins.3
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
