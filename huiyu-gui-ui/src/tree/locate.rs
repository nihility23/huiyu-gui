//! 甯冨眬瀹氫綅妯″潡
//! 
/// 瀹炵幇缁勪欢鐨勫竷灞€瀹氫綅绠楁硶锛岃礋璐ｆ牴鎹粍浠跺睘鎬у拰鐖跺鍣ㄧ害鏉燂紝
/// 璁＄畻姣忎釜缁勪欢鐨勪綅缃拰灏哄銆傛敮鎸佸绉嶅竷灞€妯″紡鍜岀獥鍙ｉ厤缃€?

use tracing::{debug, warn};
use crate::style::gravity::Gravity;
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

/// 解析尺寸类 Number 值（width / height）为像素：
/// - 单位为 `%`（如 `width: 30%`）→ 按父级可用空间 `available * value / 100` 换算（对齐 CSS 百分比语义，
///   基准为父容器内容区，即已扣除 padding/border/margin 后的 available）；
/// - 其它单位/无单位 → 走 [`convert_to_px`]（px/dp/pt/hx）。
fn resolve_number_px(value: f32, unit: Option<&str>, available: f32) -> f32 {
    if unit == Some("%") {
        available * (value / 100.0)
    } else {
        convert_to_px(value, unit)
    }
}

/// 兼容解析布尔属性值：支持 Bool、字符串("true"/"1"/"false"/"0")、数字(非 0 视为真)
fn attr_bool(value: &AttrValue) -> Option<bool> {
    match value {
        AttrValue::Bool(b) => Some(*b),
        AttrValue::String(s) => match s.as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        AttrValue::Number(n, _) => Some(*n != 0.0),
        _ => None,
    }
}

/// 按属性名读取布尔属性并做兼容解析
fn get_bool_attr(component: &Component, key: &str) -> Option<bool> {
    component.attributes.get(key).and_then(attr_bool)
}

/// 判断组件是否为浮动组件（不参与布局计算，只在 Overlay 层定位展示）
fn is_floating_component(tag: &str) -> bool {
    matches!(tag, "Popup" | "ContextMenu" | "Dialog" | "Drawer" | "FloatLayout" | "FileDialog" | "MessageBox" | "ProgressDialog" | "AnimalDialog" | "SpeedDial")
}

/// 判断组件是否声明 `hidden: true`（框架级通用显隐位，所有组件默认可书写、默认 false）。
///
/// 语义类比 CSS `display:none`：命中即「不渲染、不占布局空间、不创建控件、不参与交互」，
/// 且**级联**——其整棵子树一并跳过（`locate_component` 对 hidden 节点直接返回零尺寸空布局，
/// 不再向下递归，宿主/主递归两侧均以「布局树无对应子项」为准自然截断，无需各处重复判定子树）。
///
/// **Badge 例外**：`Badge` 早已用 `hidden` 表达「隐藏徽标标记、内容照常显示」的自有语义
/// （见 `badge.rs::is_mark_visible`），与本通用显隐位完全不同且已有页面/文档依赖，故此处
/// 按 tag 排除 Badge，避免把「整个徽标组件消失」误接到旧写法上造成破坏性变更；其余组件
/// 一律按通用语义生效。
pub fn is_hidden_component(component: &Component) -> bool {
    if component.tag == "Badge" {
        return false;
    }
    get_bool_attr(component, "hidden").unwrap_or(false)
}

/// 解析 `gravity` / `align` 这对**双轴复合快捷写法**，拆成水平/垂直两个轴的取值。
///
/// 定位：`h-align`/`v-align` 是逐轴的定形写法，`gravity`/`align` 只是它们的一行式简写
/// （二者同义，推荐 `gravity`），不引入第三套对齐语义。词表的**唯一来源**是 [`Gravity`]
/// （`style::gravity`）——该枚举此前是无人消费的历史遗留代码，此处救活复用，避免另造
/// 第二套词汇（两套词汇迟早分叉，正是 M29·G0 要堵的那类「登记了但没人消费」的洞）。
///
/// 值形态：
/// - 单值 `gravity: center` → 两轴都定；`gravity: bottom` 只钉垂直轴，水平轴保持未声明，
///   由调用方继续回落容器默认（这样简写不会把另一轴强行拽回 left/top）。
/// - 组合值 `gravity: "left|bottom"` → 逐轴各定其一。分隔符兼容 `|` 与空格。
/// - 连字符写法归一为下划线后再查表（`center-vertical` ≡ `center_vertical`）。
/// - 大小写不敏感。
///
/// 词法硬约束：`|` **不在**主词法器的标识符字符类内，裸写 `gravity: left|bottom` 会落到
/// `tokenizer.rs` 的「未识别字符」分支**直接 panic**（不是静默忽略），故组合值**必须**用引号
/// 包裹；单个方位词可裸写（与 `h-align: center` 同）。连字符不受此限（`center_horizontal` /
/// `center-horizontal` 裸写均可）。
///
/// 返回值：`(水平, 垂直)`，元素为 `None` 表示该轴未被简写声明（或词不可识别）。
fn gravity_pair(component: &Component) -> (Option<String>, Option<String>) {
    let raw = match get_attr_as_string(component, "gravity")
        .or_else(|| get_attr_as_string(component, "align"))
    {
        Some(v) => v,
        None => return (None, None),
    };
    let mut horizontal: Option<String> = None;
    let mut vertical: Option<String> = None;
    for token in raw.split(['|', ' ', '\t']) {
        let key = token.trim().to_lowercase().replace('-', "_");
        if key.is_empty() {
            continue;
        }
        match Gravity::from(key.as_str()) {
            Gravity::Left => horizontal = Some("left".to_string()),
            Gravity::Right => horizontal = Some("right".to_string()),
            Gravity::Top => vertical = Some("top".to_string()),
            Gravity::Bottom => vertical = Some("bottom".to_string()),
            Gravity::Center => {
                horizontal = Some("center".to_string());
                vertical = Some("center".to_string());
            }
            Gravity::CenterHorizontal => horizontal = Some("center".to_string()),
            Gravity::CenterVertical => vertical = Some("center".to_string()),
            // 不可识别的词按「该轴未声明」处理，交给下一级回落，绝不猜一个方位。
            Gravity::None => {}
        }
    }
    (horizontal, vertical)
}

/// 水平轴对齐的**有效值**，按三级回落定序：自身显式 `h-align` > 自身 `gravity`/`align` 简写
/// > `fallback`。
///
/// 同一函数承担容器与子件两级：容器侧传 `"left"`（历史默认，逐位不变以保证零回归）得到容器
/// 默认值；子件侧再把该容器默认值当作 `fallback` 传入，即自然形成
/// 「子件显式 > 子件简写 > 容器显式 > 容器简写 > left」的完整链条。
fn effective_h_align(component: &Component, fallback: &str) -> String {
    let (h, _) = gravity_pair(component);
    get_attr_as_string(component, "h-align")
        .or(h)
        .unwrap_or_else(|| fallback.to_string())
}

/// 垂直轴对齐的有效值，三级回落同 [`effective_h_align`]，缺省为 `"top"`。
fn effective_v_align(component: &Component, fallback: &str) -> String {
    let (_, v) = gravity_pair(component);
    get_attr_as_string(component, "v-align")
        .or(v)
        .unwrap_or_else(|| fallback.to_string())
}

/// 沿给定方向**递归**平移整棵布局子树。
///
/// 必需递归：[`LayoutResult`] 存的是绝对坐标，只改顶层会让子件留在原地（表现为「容器动了、
/// 内容没动」）。当前唯一调用点是 `justify-content` 的主轴剩余空间分配。
fn translate_result(node: &mut LayoutResult, dx: f32, dy: f32) {
    node.x += dx;
    node.y += dy;
    for child in node.children.iter_mut() {
        translate_result(child, dx, dy);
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
    /// 窗口图标资源路径（标题栏 / 任务栏图标）。空表示使用系统默认图标。
    pub icon: String,
    /// 渲染分辨率缩放比（相对 OS 物理像素），DSL 属性 `render-scale`。默认 `1.0` =
    /// 与 OS 物理尺寸逐像素一致（零回归）；`0.5` 表示只按 1/4 像素数光栅化+上传、
    /// 由合成器拉伸回原尺寸（Retina 高分屏软路径的「性能档」，代价是文字略软）。
    /// 实际封顶由 core `Window::resize_surface` 应用。
    pub render_scale: f32,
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
            icon: String::new(),
            // 注：`derive(Default)` 得到的是 0.0，core `resize_surface` 把 `rs<=0` 与 1.0
            // 同样按恒等处理，故两种构造途径的桌面数值表现一致（零回归）。
            render_scale: 1.0,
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
        if let Some(v) = get_bool_attr(component, "resizable") {
            config.resizable = v;
        }
        if let Some(v) = get_bool_attr(component, "minimizable") {
            config.minimizable = v;
        }
        if let Some(v) = get_bool_attr(component, "maximizable") {
            config.maximizable = v;
        }
        if let Some(v) = get_bool_attr(component, "closeable") {
            config.closeable = v;
        }
        if let Some(v) = get_bool_attr(component, "decorations") {
            config.decorations = v;
        }
        // borderless / frameless：无边框别名属性，为 true 时反推关闭系统边框装饰
        for key in ["borderless", "frameless"] {
            if let Some(v) = get_bool_attr(component, key) {
                config.decorations = !v;
            }
        }
        if let Some(v) = get_bool_attr(component, "transparent") {
            config.transparent = v;
        }
        if let Some(v) = get_bool_attr(component, "always_on_top")
            .or_else(|| get_bool_attr(component, "always-on-top")) {
            config.always_on_top = v;
        }
        if let Some(v) = get_bool_attr(component, "maximized") {
            config.maximized = v;
        }
        if let Some(v) = get_bool_attr(component, "visible") {
            config.visible = v;
        }
        if let Some(v) = get_bool_attr(component, "fullscreen") {
            config.fullscreen = v;
        }
        if let Some(v) = get_bool_attr(component, "focused") {
            config.focused = v;
        }
        // 窗口图标资源路径（标题栏/任务栏图标）；空则用系统默认。
        if let Some(AttrValue::String(p)) = component.attributes.get("icon") {
            config.icon = p.clone();
        }
        // 渲染分辨率缩放比（M19·T2）：`render-scale: 0.5`（也接受 `50%`）。只接受
        // (0, 4] 的合理区间——>1 是超采样、软路径代价远超收益，越界则保留默认 1.0 并告警。
        if let Some(AttrValue::Number(v, unit)) = component
            .attributes
            .get("render-scale")
            .or_else(|| component.attributes.get("render_scale"))
        {
            let ratio = if unit.as_deref() == Some("%") { *v / 100.0 } else { *v };
            if ratio > 0.0 && ratio <= 4.0 {
                config.render_scale = ratio;
            } else {
                warn!(
                    "忽略非法 render-scale 值 {}（合法区间 (0, 4]，% 单位按 /100 换算），沿用默认 1.0",
                    ratio
                );
            }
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
    // 通用显隐位 `hidden: true`：直接返回零尺寸、无子项的占位布局（仍与父级 children 逐项
    // 一一对齐，供工厂/渲染按位置 zip 时自然跳过），不参与自身尺寸/子树布局计算。
    if is_hidden_component(component) {
        return LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            children: Vec::new(),
        };
    }
    // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庣埗瀹瑰櫒甯冨眬璁＄畻
    if is_floating_component(&component.tag) {
        // Drawer 特例：从窗口边缘滑出的侧滑面板，按 placement(left/right/top/bottom) 贴边定位，
        // 不走 position 九宫格 / x/y 属性（左/右贴满全高，上/下贴满全宽）。
        if component.tag == "Drawer" {
            return locate_drawer(component, context);
        }
        // 百分比宽度/高度支持：若单位是 %，按父容器（窗口）对应方向尺寸换算
        let fw = get_floating_dimension(component, "width", 200.0, context.parent_width);
        let fh = get_floating_dimension(component, "height", 150.0, context.parent_height);

        // position 九宫格定位：设定则自动计算 x/y（覆盖显式 x/y）；未设定走原有 x/y 属性
        let (fx, fy) = match get_position_str(component) {
            Some(pos) => compute_floating_pos(&pos, fw, fh, context),
            None => {
                // Dialog / Popup 未显式设 position 时默认居中弹出（除非显式给了 x/y 绝对坐标）；
                // 其余浮层（如 ContextMenu 于光标处弹出）沿用 x/y 属性
                let has_xy = component.attributes.contains_key("x") || component.attributes.contains_key("y");
                if !has_xy && component.tag.as_str() == "SpeedDial" {
                    // SpeedDial 悬浮按钮：未声明 position/x/y 时默认贴窗口右下角（典型 FAB 锚定位）
                    compute_floating_pos("bottom-right", fw, fh, context)
                } else if !has_xy && matches!(component.tag.as_str(), "Dialog" | "Popup") {
                    compute_floating_pos("center", fw, fh, context)
                } else {
                    let x = get_attr_as_float(component, "x", 0.0);
                    let y = get_attr_as_float(component, "y", 0.0);
                    (x, y)
                }
            }
        };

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
        // FrameLayout 已并入 BoxLayout：二者同为堆叠/叠加布局，BoxLayout 现已支持
        // 子组件级 h-align/v-align 覆盖，功能完全覆盖原 FrameLayout，故统一走 box 布局。
        return calculate_box_layout(parent, context, depth);
    }

    if parent.tag == "List" {
        return calculate_list_layout(parent, context, depth);
    }

    if parent.tag == "Repeater" {
        // Repeater 是叶子锚点：其直接子节点是委托模板母版，不参与布局、不建 widget。
        // 返回空 children 使工厂的子递归自然跳过模板（规避 {{字段}} 抢占与重复渲染）；
        // 真正的展开项由 WidgetFactory 注入父布局容器后另行布局。
        return (Vec::new(), 0.0);
    }

    if parent.tag == "Form" {
        return calculate_form_layout(parent, context, depth);
    }

    if parent.tag == "PathLayout" {
        return calculate_path_layout(parent, context, depth);
    }
    
    let parent_borders = get_borders(parent);
    let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));

    // 缁熻闈炴诞鍔ㄥ瓙缁勪欢鏁伴噺锛堢敤浜庨棿璺濊绠楋級
    let non_floating_count = parent.children.iter().filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c)).count();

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

        // hidden 组件不参与尺寸/权重统计（不占位，兄弟自动补位）
        if is_hidden_component(child) {
            continue;
        }

        match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                total_weight_x += w;
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = resolve_number_px(*v, unit.as_deref(), available_width);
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
                let px_value = resolve_number_px(*v, unit.as_deref(), available_height);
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
                let content_size = calculate_content_size_with_width(child, "height", available_width);
                fixed_height += content_size;
                debug!("DEBUG [{}] Child {}: height=WrapContent, content_size={}, added to fixed_height", depth, child.tag, content_size);
            }
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_y += w;
                    debug!("[{}] Child {}: no height, weight={}, added to total_weight_y", depth, child.tag, w);
                } else {
                    let content_size = calculate_content_size_with_width(child, "height", available_width);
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
    // 流式子件在 `results` 中的下标（浮层/hidden 也 push 但不占流位、TabPage 根本不 push，
    // 故不能用子索引 `i` 反推）——`justify-content` 的主轴平移只作用于这批下标。
    let mut flow_positions: Vec<usize> = Vec::new();
    
    let is_vertical = parent.tag == "VLayout";
    // 交叉轴对齐默认：HLayout（水平，交叉轴=垂直）读 v-align，VLayout（垂直，交叉轴=水平）读 h-align。
    // 子件自身的 h-align/v-align（或 `gravity`/`align` 复合简写）可覆盖容器默认。
    // 缺省仍是 top/left → 交叉偏移 0，与既有布局逐位一致（零回归）。
    let container_h_align = effective_h_align(parent, "left");
    let container_v_align = effective_v_align(parent, "top");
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
                    calculate_content_size_with_width(child, "height", available_width)
                }
            };
        }
    }
    
    let available_width_without_border = available_width;
    let available_height_without_border = available_height;
    
    for (i, child) in parent.children.iter().enumerate() {
        // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庡竷灞€鍋忕Щ
        if is_floating_component(&child.tag) {
            // 浮层子组件委托 locate_component：统一走 position 九宫格 + 百分比宽高逻辑，
            // 否则在 VLayout/HLayout/Box 容器内会退化为 x/y=0（左上角）且忽略百分比尺寸
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        
        // TabPage/TabItem 鐢?TabControl 鍐呴儴绠＄悊甯冨眬锛屼笉鍙備笌鐖跺鍣ㄧ殑甯冨眬璁＄畻
        if child.tag == "TabPage" || child.tag == "TabItem" {
            continue;
        }

        // hidden 组件：推入零尺寸空占位布局（保持与父 children 逐位 zip 对齐），
        // 但不推进 offset——不占据任何流式空间，兄弟组件自动补位。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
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
                let px_value = resolve_number_px(*v, unit.as_deref(), available_width);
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
                let px_value = resolve_number_px(*v, unit.as_deref(), available_height);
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
                let h = calculate_content_size_with_width(child, "height", available_width);
                debug!("DEBUG [{}] Child {}: height=WrapContent, result={}", depth, child.tag, h);
                h
            }
            _ => {
                let h = if child.tag == "Collapse" {
                    // Collapse 自带内容布局（面板头 + 展开内容），高度由自身内容决定，
                    // 不能走「剩余空间均分」：均分给出与内容无关的高度，外边框会横切
                    // 最后一个面板头、末条分割线落到框外（视觉上「最后一格间距变窄」）。
                    calculate_content_size_with_width(child, "height", available_width)
                } else if total_weight_y > 0 {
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
        
        // 交叉轴对齐偏移：HLayout 按 v-align 在垂直方向定位（相对 available_height），
        // VLayout 按 h-align 在水平方向定位（相对 available_width）。子件覆盖容器默认，
        // `gravity`/`align` 复合简写居中于两者之间（见 [`effective_h_align`] 的三级回落）。
        let cross_offset = if is_vertical {
            let h_align = effective_h_align(child, &container_h_align);
            let slack = (available_width - child_width).max(0.0);
            match h_align.to_lowercase().as_str() {
                "center" => slack / 2.0,
                "right" => slack,
                _ => 0.0,
            }
        } else {
            let v_align = effective_v_align(child, &container_v_align);
            let slack = (available_height - child_height).max(0.0);
            match v_align.to_lowercase().as_str() {
                "center" => slack / 2.0,
                "bottom" => slack,
                _ => 0.0,
            }
        };

        // 注意：parent_x 已叠加"父容器 padding + border"，parent_width(=child_width) 亦已按父可用宽算好，
        // 故此处的 child_context 描述的是子件【自身外框】的定位基准。parent_padding 必须为 0——
        // 不能再填子件自己的 padding，否则 locate_component→calculate_position_and_size 会把子件的
        // padding 当成"父内缩"重复扣一次：导致每个 match_parent/weight 容器被自身 padding 二次收窄、
        // 并向右偏移一个 padding，内容外溢越过容器边框（如卡片右边框被内部 Tree/Input 盖住）。
        // 子件自身 padding 的正确作用点在下一层：locate_component 内为"子件的子树"构造的 child_context。
        let child_context = LayoutContext {
            parent_x: context.parent_x + context.parent_padding.0 + parent_borders.0 + offset_x + if is_vertical { cross_offset } else { 0.0 },
            parent_y: context.parent_y + context.parent_padding.1 + parent_borders.1 + offset_y + if is_vertical { 0.0 } else { cross_offset },
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
        flow_positions.push(results.len() - 1);
        
        let child_margins = get_margins(child);
        if is_vertical {
            debug!("DEBUG [{}] After child {}: offset_y={}, child_height={}, borders=({},{}), margins=({},{}), space={}",
                     depth, child.tag, offset_y, child_height, child_borders.1, child_borders.3, child_margins.1, child_margins.3, space);
            offset_y += child_height + child_margins.1 + child_margins.3;
            // 浠呭綋鍚庣画杩樻湁闈炴诞鍔ㄥ瓙缁勪欢鏃舵墠娣诲姞闂磋窛
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag) && !is_hidden_component(c));
            if has_next_non_floating {
                offset_y += space;
            }
            debug!("DEBUG [{}] New offset_y={}", depth, offset_y);
        } else {
            offset_x += child_width + child_margins.0 + child_margins.2;
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag) && !is_hidden_component(c));
            if has_next_non_floating {
                offset_x += space;
            }
        }
    }
    
    // `justify-content`：把主轴剩余空间按声明方式分配给流式子件（仅顺序流容器有主轴，
    // BoxLayout/FrameLayout 的叠放语义无主轴，故不消费该属性）。
    //
    // 为何「循环后整体平移」而不是「循环内改起始 offset」：`offset_x/offset_y` 走到这里
    // 恰好已等于已用主轴长度（含 (n−1)×space 与逐件 margin），直接拿来算余量即可，
    // 省掉一次重复测量 pass；而平移要落到已生成的 `results` 上，必须递归（见
    // [`translate_result`]，`LayoutResult` 存绝对坐标）。
    //
    // 三条边界：
    // - 主轴方向存在 `weight` 时整段跳过——余量已被权重吃掉，再分布就是双重分配（互斥规则自然成立）；
    // - `slack` 为负（内容溢出容器）时钳 0，绝不把内容往回推成重叠；
    // - `wrap_content` 容器里可用≈已用 → `slack≈0` → 各模式自动退化为 `start`，无需特判。
    let justify = get_attr_as_string(parent, "justify-content")
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default();
    let main_used = if is_vertical { offset_y } else { offset_x };
    let main_available = if is_vertical { available_height } else { available_width };
    let main_weight = if is_vertical { total_weight_y } else { total_weight_x };
    let flow_count = flow_positions.len();
    let slack = (main_available - main_used).max(0.0);
    // `start`/未声明 = 当前行为，直接不进入分布逻辑（默认零回归）。
    if !matches!(justify.as_str(), "" | "start" | "flex-start")
        && flow_count > 0
        && main_weight == 0
        && slack > 0.0
    {
        // (首件前置余量, 相邻两件之间再追加的余量)：第 k 个流式件平移 lead + gap×k。
        let (lead, gap) = match justify.as_str() {
            "end" | "flex-end" => (slack, 0.0),
            "center" => (slack / 2.0, 0.0),
            // 两端贴边，只匀中间 n−1 个缝
            "space-between" => (0.0, if flow_count > 1 { slack / (flow_count - 1) as f32 } else { 0.0 }),
            // 每件左右各半个缝 → 缝宽 slack/n，首件前留 gap/2（末件后同样剩 gap/2）
            "space-around" => {
                let gap = slack / flow_count as f32;
                (gap / 2.0, gap)
            }
            // 含两端在内 n+1 个缝等宽
            "space-evenly" => {
                let gap = slack / (flow_count + 1) as f32;
                (gap, gap)
            }
            // 不可识别的取值按 `start` 处理，不猜分布方式。
            _ => (0.0, 0.0),
        };
        if lead != 0.0 || gap != 0.0 {
            for (k, &result_index) in flow_positions.iter().enumerate() {
                let delta = lead + gap * k as f32;
                if delta != 0.0 {
                    if is_vertical {
                        translate_result(&mut results[result_index], 0.0, delta);
                    } else {
                        translate_result(&mut results[result_index], delta, 0.0);
                    }
                }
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

        // hidden 子项：推零尺寸空占位（保持 zip 对齐），不推进 cur_x/cur_y——整行不占位。
        if is_hidden_component(child) {
            results.push(LayoutResult { id: child.id, name: child.tag.clone(), x: 0.0, y: 0.0, width: 0.0, height: 0.0, children: Vec::new() });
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
        let field = child.children.iter().find(|c| !is_floating_component(&c.tag) && !is_hidden_component(c));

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
    
    // Container-level h-align/v-align act as the default alignment for all children.
    // Each child may override them with its own h-align/v-align (frame-style per-child
    // alignment), or with the `gravity`/`align` two-axis shorthand. Falling back to
    // top-left when neither is specified keeps the legacy placement bit-for-bit.
    let container_h_align = effective_h_align(parent, "left");
    let container_v_align = effective_v_align(parent, "top");
    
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

        // hidden 组件不参与尺寸统计，占位保持索引对齐（与 floating 同构）
        if is_hidden_component(child) {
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
            // 浮层子组件委托 locate_component：统一走 position 九宫格 + 百分比宽高逻辑，
            // 否则在 VLayout/HLayout/Box 容器内会退化为 x/y=0（左上角）且忽略百分比尺寸
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        // hidden 组件：推入零尺寸空占位布局（保持 zip 对齐），不参与流式摆放。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        let (child_width, child_height) = child_sizes[i];
        let child_margins = get_margins(child);
        
        // Child's own h-align/v-align overrides the container default; the `gravity`/`align`
        // shorthand sits between the two (see [`effective_h_align`]'s three-tier fallback).
        let h_align = effective_h_align(child, &container_h_align);
        let v_align = effective_v_align(child, &container_v_align);
        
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
    let cell_count = parent.children.iter().filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c)).count();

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
        // Floating component: delegate to locate_component (position + percent size).
        if is_floating_component(&child.tag) {
            results.push(locate_component(child, context, 0, depth));
            continue;
        }

        // hidden 组件：推入零尺寸空占位（保持 zip 对齐），不占用网格单元 grid_index 不增。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, 0, depth));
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

/// M10·PathLayout 布局计算：子件沿路径均匀/间距分布。
fn calculate_path_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let padding = get_padding(parent);
    let avail_w = (context.parent_width - padding.0 - padding.2 - parent_borders.0 - parent_borders.2).max(0.0);
    let avail_h = (context.parent_height - padding.1 - padding.3 - parent_borders.1 - parent_borders.3).max(0.0);
    let start_x = context.parent_x + padding.0 + parent_borders.0;
    let start_y = context.parent_y + padding.1 + parent_borders.1;

    // 解析路径属性（当前布局层用均匀线性近似分布，真正弧长参数化在 core 渲染侧完成）
    let _path_str = match parent.attributes.get("path") {
        Some(AttrValue::String(s)) => s.clone(),
        _ => "M 0,0 L 100,0".to_string(),
    };
    // 简化版路径解析（此处不依赖 core crate，用纯 ui crate 类型实现基本直线分布）
    // 实际的路径解析在 create_widget 中完成，布局层只需均匀分配子件位置
    let n = parent.children.iter().filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c)).count();
    if n == 0 {
        return (Vec::new(), 0.0);
    }

    // 偏移量
    let offset = get_attr_as_float(parent, "offset", 0.0);

    let mut results = Vec::new();
    for (i, child) in parent.children.iter().enumerate() {
        if is_floating_component(&child.tag) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        // hidden 组件：推入零尺寸空占位（保持 zip 对齐），不参与路径分布。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        // 均匀分布：第 i 个子件在路径比例 (i + offset) / n 处
        let frac = if n > 1 {
            (i as f32 + offset) / (n as f32 - 1.0)
        } else {
            0.5
        };
        // 映射到容器内部坐标
        let cx = start_x + (avail_w * frac).clamp(0.0, avail_w);
        let cy = start_y;

        let child_w = get_attr_as_float(child, "width", 40.0);
        let child_h = get_attr_as_float(child, "height", 40.0);

        let child_ctx = LayoutContext {
            parent_x: cx - child_w / 2.0,
            parent_y: cy - child_h / 2.0,
            parent_width: child_w,
            parent_height: child_h,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
        };
        let r = locate_component(child, &child_ctx, results.len(), depth);
        results.push(r);
    }
    (results, avail_h)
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
            // 支持百分比：width% 依父可用宽、height% 依父可用高换算（见 resolve_number_px）
            let available = if attr_name == "width" { available_width } else { available_height };
            resolve_number_px(*value, unit.as_deref(), available)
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
            // 计算高度时传递 available_width，用于多行 Label 行数估算
            calculate_content_size_with_width(component, attr_name, available_width)
        }
        _ => {
            // 计算高度时传递 available_width，用于多行 Label 行数估算
            calculate_content_size_with_width(component, attr_name, available_width)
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

/// 读取组件四边内边距 `(left, top, right, bottom)`：`padding-left/top/right/bottom`
/// 优先，全 0 时回落 CSS 风格 `padding` 简写（1~4 个值）。
///
/// `pub` 供 `huiyu-gui-core` 中自绘容器（List/Tree/Table/Tab/ScrollView/Dialog/
/// Drawer/FloatLayout/Splitter）复用——这些容器不走本文件的主布局流程，但必须与
/// 顶层容器对同一份 .ui 声明出同样的内缩，否则页面上的 `padding-*` 在模板内会静默失效。
pub fn get_padding(component: &Component) -> (f32, f32, f32, f32) {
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

/// 浮层组件尺寸解析：支持百分比（`width: 50%` → parent_size * 0.5）与普通像素值。
fn get_floating_dimension(component: &Component, attr_name: &str, default: f32, parent_size: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            resolve_number_px(*value, unit.as_deref(), parent_size)
        }
        _ => default,
    }
}

/// 从浮层组件中提取 position 属性字符串（标识符在 parser 中被存为 AttrValue::String）。
fn get_position_str(component: &Component) -> Option<String> {
    match component.attributes.get("position") {
        Some(AttrValue::String(s)) => Some(s.to_lowercase().replace('_', "-")),
        _ => None,
    }
}

/// 根据 position 九宫格关键词 + 组件尺寸 + 父（窗口）上下文，计算 x/y 坐标。
/// 支持值：center / top-left / top-center / top-right / center-left / center-right
///         / bottom-left / bottom-center / bottom-right
/// 未识别值退化为 center。
fn compute_floating_pos(pos: &str, w: f32, h: f32, ctx: &LayoutContext) -> (f32, f32) {
    let pw = ctx.parent_width;
    let ph = ctx.parent_height;

    let (x_frac, y_frac) = match pos {
        "center"        => (0.5, 0.5),
        "top-left"      => (0.0, 0.0),
        "top-center"    => (0.5, 0.0),
        "top-right"     => (1.0, 0.0),
        "center-left"   => (0.0, 0.5),
        "center-right"  => (1.0, 0.5),
        "bottom-left"   => (0.0, 1.0),
        "bottom-center" => (0.5, 1.0),
        "bottom-right"  => (1.0, 1.0),
        _               => (0.5, 0.5), // 未识别默认居中
    };

    let x = x_frac * (pw - w);
    let y = y_frac * (ph - h);
    (x.max(0.0), y.max(0.0))
}

/// Drawer 边缘定位：解析 `placement` 属性（left / right / top / bottom，缺省 right），
/// 面板沿贴边轴占满窗口：左/右抽屉全高，宽由 `width` 属性决定（百分比按窗宽换算，缺省 30%）；
/// 上/下抽屉全宽，高由 `height` 属性决定（百分比按窗高换算，缺省 30%）。
fn locate_drawer(component: &Component, ctx: &LayoutContext) -> LayoutResult {
    let placement = match component.attributes.get("placement") {
        Some(AttrValue::String(s)) => s.to_lowercase().replace('_', "-"),
        _ => "right".to_string(),
    };
    let pw = ctx.parent_width;
    let ph = ctx.parent_height;
    let (fw, fh, fx, fy) = match placement.as_str() {
        "left" => {
            let w = get_floating_dimension(component, "width", pw * 0.3, pw).max(1.0);
            (w, ph, 0.0, 0.0)
        }
        "top" => {
            let h = get_floating_dimension(component, "height", ph * 0.3, ph).max(1.0);
            (pw, h, 0.0, 0.0)
        }
        "bottom" => {
            let h = get_floating_dimension(component, "height", ph * 0.3, ph).max(1.0);
            (pw, h, 0.0, (ph - h).max(0.0))
        }
        // right（缺省）：贴右缘，全高
        _ => {
            let w = get_floating_dimension(component, "width", pw * 0.3, pw).max(1.0);
            (w, ph, (pw - w).max(0.0), 0.0)
        }
    };
    LayoutResult {
        id: component.id,
        name: component.tag.clone(),
        x: fx,
        y: fy,
        width: fw,
        height: fh,
        children: Vec::new(),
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

/// 估算文本视觉宽度（逻辑像素）：CJK/全角字符约 1em，ASCII 约 0.75em。
/// 用于布局引擎在无渲染器上下文时快速估算 wrap_content 尺寸。
/// 注：ASCII 系数从 0.6 提升到 0.75，以更接近实际字体渲染宽度（尤其是等宽/混合字体）。
fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars().map(|c| {
        // CJK Unified Ideographs、假名、全角符号、韩文等宽字符阈值
        if (c as u32) > 0x2E80 { 1.0 } else { 0.75 }
    }).sum::<f32>() * font_size
}

/// `wrap_content` 的内容自然尺寸（对外出口）。
///
/// 主布局引擎经 `get_dimension` 内部调用本实现；自绘容器（ScrollView / List / Table /
/// Tab / Tree / Dialog / Drawer / FloatLayout / Splitter）不走 `locate()`，其「子件尺寸」
/// 历史上把 `wrap_content` 与「未写该属性」混为一谈、一律落到 80/40 之类的魔法缺省，
/// 于是同一份声明在顶层正常、在容器内被压扁。容器侧统一改经本函数取数，保证两侧同源。
pub fn content_size(component: &Component, dimension: &str) -> f32 {
    calculate_content_size(component, dimension)
}

/// 带可用宽度上下文的 `wrap_content` 内容尺寸（供自绘容器测量多行 Label 高度等）。
///
/// 多行 Label 的 `wrap_content` 高度必须由**实际可用宽度**决定行数；而 `width: match_parent`
/// 的 Label 无法从自身属性取到像素宽（`content_size` 无宽度上下文时会落到「回退单行高度」，
/// 与渲染侧按真实宽度软换行的行数不符，导致文字溢出容器）。自绘容器（ScrollView/List/Tab …）
/// 在 `compute_natural_height` 里本就把子件宽度逐级透传下来，改经本出口即可与主布局
/// `get_dimension`（内部同样传 available_width）同源，避免「顶层正常、滚动容器内被压扁」。
pub fn content_size_with_width(component: &Component, dimension: &str, available_width: f32) -> f32 {
    calculate_content_size_with_width(component, dimension, available_width)
}

/// 带可用宽度上下文的内容尺寸测量。
/// `available_width` 用于多行 Label 高度估算（当 dimension == "height" 且 multiline: true 时）。
fn calculate_content_size_with_width(component: &Component, dimension: &str, available_width: f32) -> f32 {
    let tag = component.tag.as_str();
    
    // DSL 使用连字符 font-size，代码侧可能存为 font_size 或 font-size，两者都尝试。
    let font_size = {
        let fs = get_attr_as_float(component, "font-size", 0.0);
        if fs > 0.0 { fs } else { get_attr_as_float(component, "font_size", 14.0) }
    };
    let margins = get_margins(component);
    let paddings = get_padding(component);
    let _borders = get_borders(component);
    
    match tag {
        "Label" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = estimate_text_width(text, font_size);
                    text_width + paddings.0 + paddings.2 + margins.0 + margins.2
                } else {
                    // 检查 multiline 属性，计算多行高度
                    let is_multiline = get_bool_attr(component, "multiline").unwrap_or(false);
                    if is_multiline {
                        // 获取可用宽度：优先使用传入的 available_width，否则尝试从组件属性获取
                        let content_width = if available_width > 0.0 {
                            available_width - paddings.0 - paddings.2 - margins.0 - margins.2
                        } else if let Some(AttrValue::Number(w, unit)) = component.attributes.get("width") {
                            convert_to_px(*w, unit.as_deref()) - paddings.0 - paddings.2 - margins.0 - margins.2
                        } else {
                            0.0
                        };
                        
                        if content_width > 0.0 {
                            // 按可用宽度逐字贪心折行统计行数——与渲染侧 `Label::render_multiline`
                            // 的算法同源（逐字符累加宽度、放不下即断行）。此前用 `ceil(总估算宽 / 可用宽)`
                            // 只按面积估行数，忽略成团字符/单词换行占不满行尾的空隙，常比真实折行少 1 行，
                            // 于是 `wrap_content` 盒高矮于一行 → 多出的真实行溢出盒子、压到下一兄弟
                            // （launcher 卡片描述文字重叠即此根因）。单字宽沿用 `estimate_text_width` 口径：
                            // CJK/全角≈1em、其余≈0.75em。
                            let mut line_count = 1.0f32;
                            let mut cur_w = 0.0f32;
                            for ch in text.chars() {
                                if ch == '\n' {
                                    line_count += 1.0;
                                    cur_w = 0.0;
                                    continue;
                                }
                                let coeff = if (ch as u32) > 0x2E80 { 1.0 } else { 0.75 };
                                let cw = coeff * font_size;
                                if cur_w > 0.0 && cur_w + cw > content_width {
                                    line_count += 1.0;
                                    cur_w = cw;
                                } else {
                                    cur_w += cw;
                                }
                            }
                            // 行高与 label.rs 中 render_multiline 同源：显式 line-height(>0) 优先，
                            // 否则回退 font_size + 4.0（见 Label::effective_line_height）。
                            let lh_attr = get_attr_as_float(component, "line-height", 0.0)
                                .max(get_attr_as_float(component, "line_height", 0.0));
                            let line_height = if lh_attr > 0.0 { lh_attr } else { font_size + 4.0 };
                            line_count * line_height + paddings.1 + paddings.3 + margins.1 + margins.3
                        } else {
                            // 无法确定宽度，回退到单行高度
                            font_size + paddings.1 + paddings.3 + margins.1 + margins.3
                        }
                    } else {
                        // 单行模式
                        font_size + paddings.1 + paddings.3 + margins.1 + margins.3
                    }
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
                    let text_width = estimate_text_width(text, font_size);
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
                .filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c))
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
                    total_width.max(0.0)
                } else {
                    let mut max_width: f32 = 0.0;
                    for child in &children {
                        let child_width = get_dimension(child, "width", 800.0, 600.0);
                        max_width = max_width.max(child_width);
                    }
                    (max_width + extra_w).max(0.0)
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
                // 行间距只加在行与行之间（末行之后不留），与 List 绘制口径同源。
                let row_gap = get_attr_as_float(component, "row-gap", 0.0)
                    .max(get_attr_as_float(component, "row_gap", 0.0))
                    .max(0.0);
                let content_height = if item_count == 0 {
                    0.0
                } else {
                    item_count as f32 * (item_height + row_gap) - row_gap
                };
                content_height.max(100.0) + margins.1 + margins.3
            }
        }
        "Table" => {
            // Table 自带滚动，故 wrap_content 的语义是「表头 + 全部行」贴住内容：
            // 行数取 `item-count`（数据回填后由 WidgetFactory 按真实行数写回，见
            // `WidgetFactory::apply_table_content_height`），其次静态 `count`；两者都缺省
            // 时视为 0 行——只留表头的高度。宁可等数据回填后由那次重排撑开，也不凭空给
            // 一个大高度把页面撑出空白。
            let header_height = {
                let h = get_attr_as_float(component, "header-height", 0.0);
                if h > 0.0 { h } else { get_attr_as_float(component, "header_height", 30.0) }
            };
            let row_height = {
                let h = get_attr_as_float(component, "row-height", 0.0);
                if h > 0.0 { h } else { get_attr_as_float(component, "row_height", 30.0) }
            };
            let row_count = component.attributes.get("item-count")
                .or(component.attributes.get("count"))
                .and_then(|v| match v {
                    AttrValue::Number(n, _) => Some(*n as usize),
                    _ => None,
                })
                .unwrap_or(0);

            if dimension == "width" {
                // 列宽之和（Column 未写 width 时按 150 计）；无 Column 子件则退回 200。
                let cols_width: f32 = component.children.iter()
                    .filter(|c| c.tag == "Column")
                    .map(|c| get_attr_as_float(c, "width", 150.0))
                    .sum();
                if cols_width > 0.0 { cols_width + margins.0 + margins.2 } else { 200.0 + margins.0 + margins.2 }
            } else {
                // 行间距只加在行与行之间（末行之后不留），与 Table 绘制口径同源。
                let row_gap = get_attr_as_float(component, "row-gap", 0.0)
                    .max(get_attr_as_float(component, "row_gap", 0.0))
                    .max(0.0);
                let body_height = if row_count == 0 {
                    0.0
                } else {
                    row_count as f32 * (row_height + row_gap) - row_gap
                };
                (header_height + body_height).max(header_height) + margins.1 + margins.3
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
        "Switch" => {
            // 内联文字模式（`inline-text` / `inline-prompt`）：胶囊即布局盒，尺寸必须容纳文字，
            // 否则文字会被误截断。口径与 `Switch::inline_capsule_height` /
            // `Switch::inline_needed_width` 同源：胶囊高 = 字号 + 上下呼吸(8)、
            // 滑块直径 = 胶囊高 - 4、胶囊宽 = 字宽 + 滑块直径 + 4 + 两侧呼吸(16)。
            // 宽取**两态文字较长者**，使开关切换时胶囊不跳宽；渲染侧另按实测字宽撑开
            // （`Switch::auto_width`），本处估算只负责让兄弟件避开胶囊实际占位。
            // 未启用内联文字（或文字不是字面量）时保持历史缺省 100 / 50，零回归。
            let inline = matches!(get_bool_attr(component, "inline-text"), Some(true))
                || matches!(get_bool_attr(component, "inline-prompt"), Some(true));
            let cap_h = font_size + 8.0;
            let text_w = ["active-text", "inactive-text"]
                .iter()
                .filter_map(|key| match component.attributes.get(*key) {
                    Some(AttrValue::String(s)) if !s.is_empty() => Some(estimate_text_width(s, font_size)),
                    _ => None,
                })
                .fold(0.0f32, f32::max);
            let fitted = inline && text_w > 0.0;
            if dimension == "width" {
                if !fitted {
                    100.0 + margins.0 + margins.2
                } else {
                    // +4 为估算余量：estimate_text_width 按 CJK 1em / ASCII 0.6em 粗算，宁可宽不可窄
                    text_w + (cap_h - 4.0) + 4.0 + 16.0 + 4.0 + margins.0 + margins.2
                }
            } else {
                if !fitted { 50.0 } else { cap_h + margins.1 + margins.3 }
            }
        }
        "Collapse" => {
            // 折叠面板是自绘容器：CollapseItem 不参与布局，高度必须由本分支给出，
            // 且与 `Collapse` 组件自身的几何同源——面板头 `header-height`（默认 40），
            // 展开内容 = 行数 × `content-line-height`（默认 22）+ 上下 `content-padding`（默认 16）。
            // 口径一致后外边框正好压在最末一条分割线上；若布局给的高度偏小，边框会横切
            // 最后一个面板头、末条分割线落到框外（视觉上「全部收起时最后一格间距变窄」）。
            // ScrollView 内部的同源实现见 `scrollview.rs::compute_natural_height`。
            if dimension == "width" {
                300.0 + margins.0 + margins.2
            } else {
                let header_h = {
                    let v = get_attr_as_float(component, "header-height", 0.0);
                    if v > 0.0 { v } else { get_attr_as_float(component, "header_height", 40.0) }
                };
                let line_h = {
                    let v = get_attr_as_float(component, "content-line-height", 0.0);
                    if v > 0.0 { v } else { get_attr_as_float(component, "content_line_height", 22.0) }
                };
                let padding = {
                    let v = get_attr_as_float(component, "content-padding", 0.0);
                    if v >= 0.0 && component.attributes.contains_key("content-padding") {
                        v
                    } else {
                        get_attr_as_float(component, "content_padding", 16.0)
                    }
                };
                let mut total = 0.0;
                for item in &component.children {
                    if item.tag != "CollapseItem" && item.tag != "Item" {
                        continue;
                    }
                    total += get_attr_as_float(item, "height", header_h).max(1.0);
                    let open = matches!(get_bool_attr(item, "expanded"), Some(true));
                    if open {
                        let lines = match item.attributes.get("content").or_else(|| item.attributes.get("text")) {
                            Some(AttrValue::String(s)) => s.lines().count().max(1),
                            _ => 1,
                        } as f32;
                        let explicit = get_attr_as_float(item, "content-height", 0.0);
                        total += if explicit > 0.0 { explicit } else { lines * line_h + padding * 2.0 };
                    }
                }
                total.max(header_h) + margins.1 + margins.3
            }
        }
        "Repeater" => {
            // Repeater 是 0 尺寸锚点：自身不占空间（可视化全在注入父容器的展开项上）。
            0.0
        }
        _ => {
            if dimension == "width" { 100.0 } else { 50.0 }
        }
    }
}
/// 无可用宽度上下文的内容尺寸测量（向后兼容包装器）。
fn calculate_content_size(component: &Component, dimension: &str) -> f32 {
    calculate_content_size_with_width(component, dimension, 0.0)
}

fn count_tree_nodes(component: &Component) -> usize {
    let mut count = 0;
    for child in &component.children {
        count += 1 + count_tree_nodes(child);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.5
    }

    /// 普通组件：width/height 百分比应以父（窗口）内容区为基准换算为像素。
    #[test]
    fn percent_dimension_resolves_against_parent() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Box {
        width: 50%
        height: 25%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        assert_eq!(window.name, "Window");
        let box_layout = &window.children[0];
        assert!(approx_eq(box_layout.width, 400.0), "expected 400 got {}", box_layout.width);
        assert!(approx_eq(box_layout.height, 150.0), "expected 150 got {}", box_layout.height);
    }

    /// 浮层组件：百分比尺寸 + position 九宫格居中，坐标按 (父尺寸 - 子尺寸) / 2 计算。
    #[test]
    fn floating_percent_size_and_center_position() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Popup {
        position: center
        width: 50%
        height: 30%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        let popup = &window.children[0];
        assert_eq!(popup.name, "Popup");
        assert!(approx_eq(popup.width, 400.0), "expected 400 got {}", popup.width);
        assert!(approx_eq(popup.height, 180.0), "expected 180 got {}", popup.height);
        // center: x = (800-400)*0.5 = 200, y = (600-180)*0.5 = 210
        assert!(approx_eq(popup.x, 200.0), "expected x 200 got {}", popup.x);
        assert!(approx_eq(popup.y, 210.0), "expected y 210 got {}", popup.y);
    }

    /// Drawer 贴边定位：右抽屉全高、宽按百分比；下抽屉全宽、高按百分比。
    #[test]
    fn drawer_placement_pins_to_window_edges() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Drawer {
        placement: right
        width: 25%
    }
    Drawer {
        placement: bottom
        height: 40%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        let right = &window.children[0];
        assert_eq!(right.name, "Drawer");
        // 宽 = 800*25% = 200，全高，贴右缘
        assert!(approx_eq(right.width, 200.0), "expected 200 got {}", right.width);
        assert!(approx_eq(right.height, 600.0), "expected 600 got {}", right.height);
        assert!(approx_eq(right.x, 600.0), "expected x 600 got {}", right.x);
        assert!(approx_eq(right.y, 0.0), "expected y 0 got {}", right.y);
        let bottom = &window.children[1];
        // 高 = 600*40% = 240，全宽，贴下缘
        assert!(approx_eq(bottom.width, 800.0), "expected 800 got {}", bottom.width);
        assert!(approx_eq(bottom.height, 240.0), "expected 240 got {}", bottom.height);
        assert!(approx_eq(bottom.x, 0.0), "expected x 0 got {}", bottom.x);
        assert!(approx_eq(bottom.y, 360.0), "expected y 360 got {}", bottom.y);
    }

    /// 多行 Label（`multiline: true` + `width: match_parent` + `height: wrap_content`）的高度
    /// 必须由**可用宽度**决定行数：窄宽度行数多、宽宽度行数少；而无宽度上下文（`content_size`）
    /// 对 match_parent 宽度取不到像素宽会退化成单行——这正是自绘容器（ScrollView 内卡片描述）
    /// 此前丢弃 width 导致文字溢出卡片的根因，改走 [`content_size_with_width`] 传入落位宽度即修复。
    #[test]
    fn multiline_match_parent_label_height_is_width_aware() {
        let dsl = r#"
Window {
    width: 400
    height: 300
    VLayout {
        width: match_parent
        height: wrap_content
        Label {
            text: "这是一段需要换行的较长中文描述文本用来验证多行高度是否随可用宽度变化"
            font-size: 12px
            width: match_parent
            height: wrap_content
            multiline: true
        }
    }
}
"#;
        let tree = parse_layout(dsl);
        let label = &tree[0].children[0].children[0];
        assert_eq!(label.tag, "Label");
        // 窄盒(120) 折出的行数 明显多于 宽盒(1000)。
        let narrow = content_size_with_width(label, "height", 120.0);
        let wide = content_size_with_width(label, "height", 1000.0);
        assert!(narrow > wide, "窄宽度高度应大于宽宽度: narrow={narrow} wide={wide}");
        // 无宽度上下文（match_parent 取不到像素宽）退化为单行高度，应显著小于窄盒多行高度。
        let no_ctx = content_size(label, "height");
        assert!(narrow > no_ctx * 2.0, "match_parent 多行 Label 无宽度上下文会误判单行: narrow={narrow} no_ctx={no_ctx}");
    }

    /// 多行 Label 的 `wrap_content` 高度必须按 **`line-height`** 行高累加（与 label.rs
    /// `render_multiline`/`effective_line_height` 同源）：同一折行行数下，显式 `line-height: 32px`
    /// 的盒高应是缺省（自动 = font_size+4 = 16）的 2 倍。若估算侧漏读 line-height，两值会相等，
    /// 表现为「调了 line-height 但容器不跟着撑开」——正是本测试要拦的分叉。
    #[test]
    fn multiline_label_line_height_scales_wrap_content() {
        // 30 个全角汉字 → estimate_text_width = 30×12 = 360px，可用宽 200 → 稳定折成 2 行。
        let text = "中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文";
        let base_dsl = format!(
            "Window {{ width: 400 height: 300 VLayout {{ width: match_parent height: wrap_content \
             Label {{ text: \"{text}\" font-size: 12px width: match_parent height: wrap_content multiline: true }} }} }}"
        );
        let lh_dsl = format!(
            "Window {{ width: 400 height: 300 VLayout {{ width: match_parent height: wrap_content \
             Label {{ text: \"{text}\" font-size: 12px line-height: 32px width: match_parent height: wrap_content multiline: true }} }} }}"
        );
        let base_label = &parse_layout(&base_dsl)[0].children[0].children[0];
        let lh_label = &parse_layout(&lh_dsl)[0].children[0].children[0];

        let h_default = content_size_with_width(base_label, "height", 200.0);
        let h_big = content_size_with_width(lh_label, "height", 200.0);
        // 盒无 padding/margin → h = 行数 × 行高。缺省行高 = font_size+4 = 16，line-height = 32 = 2×16，
        // 同一折行行数下 h_big 恰为 h_default 的 2 倍。再加一道「多于一行」的下界，
        // 证明 line-height 漏读时两值会相等（分叉），从而拦住渲染侧与估算侧不同源。
        assert!(h_default > 16.0, "应折成多行（盒高 > 单行 16），实得 {h_default}");
        assert!(approx_eq(h_big, h_default * 2.0), "line-height 应把盒高线性放大 2 倍: {h_big} vs {h_default}");
    }

    /// 通用 `hidden: true` 语义（类比 CSS display:none）：命中组件从布局移除、不占空间，
    /// 兄弟自动补位；同时仍在布局树中推入零尺寸空占位，保持与组件树 1:1 索引对齐。
    #[test]
    fn hidden_component_collapses_and_reflows_siblings() {
        let dsl = r#"
Window {
    width: 200
    height: 600
    VLayout {
        width: 200
        height: 400
        space: 10
        Label {
            width: 200
            height: 100
        }
        Label {
            width: 200
            height: 100
            hidden: true
        }
        Label {
            width: 200
            height: 100
        }
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let vlayout = &layouts[0].children[0];
        assert_eq!(vlayout.name, "VLayout");
        // 三个子件仍逐项对齐（hidden 不删条目，只推零尺寸占位）。
        assert_eq!(vlayout.children.len(), 3, "hidden 节点应保留占位以维持 zip 对齐");
        let a = &vlayout.children[0];
        let b = &vlayout.children[1];
        let c = &vlayout.children[2];
        // 中间 hidden 组件零尺寸、无子项。
        assert!(approx_eq(b.width, 0.0), "hidden width 应为 0，实得 {}", b.width);
        assert!(approx_eq(b.height, 0.0), "hidden height 应为 0，实得 {}", b.height);
        assert!(b.children.is_empty(), "hidden 不应带子布局");
        // 第三个补位到紧邻第二个可见项之后：间距 = 一项高(100)+space(10)=110，
        // 而非两项(220)，证明 hidden 不占据流式空间。
        let gap = c.y - a.y;
        assert!(approx_eq(gap, 110.0), "兄弟补位后间距应≈110，实得 {}", gap);
    }

    /// Table 的 `height: wrap_content`：表高 = 表头高 + 行数 × 行高。
    /// 行数取 `item-count`（运行时由 `WidgetFactory::apply_table_content_height` 写回）；
    /// 数据不够一页时表高随之收缩，溢出没了就自然无纵向滚动条。
    #[test]
    fn table_wrap_content_height_is_header_plus_rows() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 800
        height: 600
        Table {
            width: 800
            height: wrap_content
            row-height: 40
            header-height: 50
            item-count: 3
            Column { field: "a" title: "A" width: 120 }
            Column { field: "b" title: "B" width: 180 }
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0].children[0];
        assert_eq!(table.name, "Table");
        // 50(表头) + 3 × 40 = 170
        assert!(approx_eq(table.height, 170.0), "expected 170 got {}", table.height);
    }

    /// 行间距（`row-gap`）计入 `wrap_content` 的自然高度：只加在行与行之间，末行之后不留，
    /// 与 List / Table 的绘制口径同源（否则自适应的表/列表会矮掉每个缝隙那么多）。
    #[test]
    fn wrap_content_height_includes_row_gap_between_rows_only() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 800
        height: 600
        Table {
            width: 800
            height: wrap_content
            row-height: 40
            header-height: 50
            row-gap: 10
            item-count: 3
            Column { field: "a" title: "A" width: 120 }
        }
        List {
            width: 800
            height: wrap_content
            item-count: 3
            row-gap: 10
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0].children[0];
        // 50(表头) + 3×40 + 2×10 = 190
        assert!(approx_eq(table.height, 190.0), "expected 190 got {}", table.height);
        let list = &layouts[0].children[0].children[1];
        // 默认行高 50：3×50 + 2×10 = 170（末行之后不再补 10）
        assert!(approx_eq(list.height, 170.0), "expected 170 got {}", list.height);
    }

    /// 行数缺省（数据绑定尚未回填）时只给表头高，不凭空撑开页面。
    #[test]
    fn table_wrap_content_height_without_rows_keeps_header_only() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Table {
        width: 800
        height: wrap_content
        Column { field: "a" title: "A" width: 120 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0];
        // 默认表头高 30，行数 0
        assert!(approx_eq(table.height, 30.0), "expected 30 got {}", table.height);
    }

    /// Table 的 `width: wrap_content`：列为各 Column 声明宽之和，无 Column 时退回 200。
    #[test]
    fn table_wrap_content_width_sums_columns() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Table {
        width: wrap_content
        height: 200
        Column { field: "a" title: "A" width: 120 }
        Column { field: "b" title: "B" width: 180 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0];
        assert!(approx_eq(table.width, 300.0), "expected 300 got {}", table.width);
    }

    /// Switch 启用内联文字（`inline-text`）后，胶囊即布局盒，`wrap_content` 必须按文字撑开，
    /// 否则渲染侧会把「完整展示多个内容」误当溢出截断、且兄弟件会与胶囊重叠。
    /// 口径：字宽(8×14=112) + 滑块直径(22-4=18) + 呼吸与估算余量(24) → 明显大于历史缺省 100。
    #[test]
    fn switch_wrap_content_width_fits_inline_text() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: 800
        height: 100
        space: 20
        Switch {
            inline-text: true
            active-text: "完整展示多个内容"
            inactive-text: "否"
            width: wrap_content
            height: wrap_content
        }
        Label { text: "后" width: 40 height: 20 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let sw = &layouts[0].children[0].children[0];
        assert_eq!(sw.name, "Switch");
        assert!(sw.width > 150.0, "内联文字 Switch 的 wrap_content 盒宽应被撑开, got {}", sw.width);
        // 盒高 = 胶囊高 = font_size + 上下呼吸(8) = 22，且两态取较长者故切换不跳宽
        assert!(approx_eq(sw.height, 22.0), "expected 22 got {}", sw.height);
        // 兄弟件确实排在撑开之后的位置，证明布局侧占位与渲染侧一致
        let sib = &layouts[0].children[0].children[1];
        let right = sw.x + sw.width;
        assert!(sib.x >= right - 0.5, "兄弟应从胶囊右缘排开: sib.x={} sw.right={}", sib.x, right);
    }

    /// 零回归：未启用内联文字时，Switch 的 `wrap_content` 仍是历史缺省 100 / 50，
    /// 文字（若有）画在胶囊外部、不参与盒尺寸估算。
    #[test]
    fn switch_wrap_content_without_inline_text_keeps_legacy_default() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Switch {
        active-text: "开"
        inactive-text: "关"
        width: wrap_content
        height: wrap_content
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let sw = &layouts[0].children[0];
        assert!(approx_eq(sw.width, 100.0), "expected 100 got {}", sw.width);
        assert!(approx_eq(sw.height, 50.0), "expected 50 got {}", sw.height);
    }

    // ---------- M29·G0 `gravity` / `align` 双轴复合快捷写法 ----------

    /// 词法边界（实测钉死，非推断）：`|` **不在**主词法器的标识符字符类内。
    /// M25·A1 之前，裸写 `gravity: left|bottom` 会走到 `tokenizer.rs` 的「未识别字符」分支
    /// **直接 panic**（历史上这类 panic 曾在 GUI 里打死 UI 线程致整窗卡死）；A1/A5 把该分支改成
    /// 「跳过一字符 + 去重告警」后，裸写组合值**不再 panic，但也仍然不生效**——`left` 与 `bottom`
    /// 退化成 `AttrValue::Values` 两段，落到 `gravity` 的取值口即「该轴未声明」逐级回落。
    /// 因此结论不变：组合值**必须**加引号；单个方位词裸写合法。
    ///
    /// 让裸写组合值真正生效（词法器放开 `|`）是 M29·G7，届时本条与
    /// `documents/container.md` 的「必须加引号」措辞需一并改写，别让两边各说各话。
    #[test]
    fn composite_gravity_value_requires_quotes() {
        // 判据 1（M25·A1）：未识别字符不得再打死解析 ⇒ 这里**不加** catch_unwind，
        // 若 panic 臂回归，本用例会直接变红。
        let bare = parse_layout("Window { BoxLayout { Label { gravity: left|bottom } } }");
        let gravity = &bare[0].children[0].children[0].attributes["gravity"];
        assert!(
            matches!(gravity, crate::tree::tokenizer::AttrValue::Values(v) if v.len() == 2),
            "裸写组合值应退化为不生效的多值（不 panic），实际={gravity:?}"
        );

        let quoted = std::panic::catch_unwind(|| {
            parse_layout("Window { BoxLayout { Label { gravity: \"left|bottom\" } } }")
        });
        assert!(quoted.is_ok(), "引号包裹的组合值必须可解析");

        let single = std::panic::catch_unwind(|| {
            parse_layout("Window { BoxLayout { Label { gravity: bottom } } }")
        });
        assert!(single.is_ok(), "单个方位词裸写必须可解析（与 h-align: center 同）");
    }

    /// 取「Window → 第一个子容器 → 第一个子件」的布局结果（对齐类用例的公共入口）。
    fn first_child(dsl: &str) -> LayoutResult {
        locate(&parse_layout(dsl))[0].children[0].children[0].clone()
    }

    /// `gravity` 与 `align` 同义，且等价于 `h-align: center` + `v-align: center` 的合写：
    /// 叠放容器（BoxLayout）可用区 200×100、子件 40×20 → 居中落位 (80, 40)。
    /// 两个名字都必须真实生效——它们此前只在 `UNIVERSAL_ATTRS` 里空登记、全仓零消费点，
    /// 写了不报错也完全不响，正是 M29·G0 要修的那类误导用户的缺陷。
    #[test]
    fn gravity_and_align_are_synonymous_two_axis_shorthands() {
        let expected = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 h-align: center v-align: center }
} }"#);
        for key in ["gravity", "align"] {
            let got = first_child(&format!(
                "Window {{ width: 200 height: 200 BoxLayout {{ width: 200 height: 100 \
                 Label {{ width: 40 height: 20 {key}: center }} }} }}"
            ));
            assert!(approx_eq(got.x, expected.x) && approx_eq(got.y, expected.y),
                "{key}: center 应等价于 h-align/v-align 合写: got=({}, {}) expected=({}, {})",
                got.x, got.y, expected.x, expected.y);
        }
        assert!(approx_eq(expected.x, 80.0) && approx_eq(expected.y, 40.0),
            "居中基准本身要成立: got=({}, {})", expected.x, expected.y);
    }

    /// 简写的**单轴**语义：只写一个方位词时另一轴保持「未声明」，继续回落容器默认，
    /// 绝不把另一轴强行拽回 left/top。组合值 `"left|bottom"` 则逐轴各定其一。
    #[test]
    fn gravity_single_token_leaves_other_axis_to_container_default() {
        // 容器定水平（right），子件只定垂直（bottom）→ 水平沿用容器、垂直被子件覆盖。
        let mixed = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100 h-align: right
    Label { width: 40 height: 20 gravity: bottom }
} }"#);
        assert!(approx_eq(mixed.x, 160.0), "水平应沿用容器 h-align: right, got {}", mixed.x);
        assert!(approx_eq(mixed.y, 80.0), "垂直应被子件 gravity: bottom 覆盖, got {}", mixed.y);

        // 容器 gravity: center 定双轴，子件组合值把两轴都改判到左下。
        let composed = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100 gravity: center
    Label { width: 40 height: 20 gravity: "left|bottom" }
} }"#);
        assert!(approx_eq(composed.x, 0.0), "\"left|bottom\" 应把水平钉到 left, got {}", composed.x);
        assert!(approx_eq(composed.y, 80.0), "\"left|bottom\" 应把垂直钉到 bottom, got {}", composed.y);

        // 显式 `h-align` 优先级高于简写：简写不得反向覆盖定形写法。
        let explicit_wins = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 gravity: "left|bottom" h-align: right }
} }"#);
        assert!(approx_eq(explicit_wins.x, 160.0), "显式 h-align 应压过 gravity, got {}", explicit_wins.x);
        assert!(approx_eq(explicit_wins.y, 80.0), "未被子件显式声明的垂直轴仍走简写, got {}", explicit_wins.y);
    }

    /// 零回归：不认识方位词（`Gravity::None`）时按「该轴未声明」逐级回落，不猜方位；
    /// 完全不写对齐时 BoxLayout 仍是历史左上角。
    #[test]
    fn unknown_gravity_token_falls_back_and_default_stays_top_left() {
        let bogus = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 gravity: middle }
} }"#);
        assert!(approx_eq(bogus.x, 0.0) && approx_eq(bogus.y, 0.0),
            "不可识别的词应逐级回落到缺省左上角: got=({}, {})", bogus.x, bogus.y);
        let plain = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 }
} }"#);
        assert!(approx_eq(plain.x, 0.0) && approx_eq(plain.y, 0.0),
            "未声明时应逐位保持既有左上角: got=({}, {})", plain.x, plain.y);
    }

    // ---------- M29·G1 `justify-content` 主轴剩余空间分布 ----------

    /// 顺序流容器 200×400、三个 200×100 子件、`space` 缺省 → 已用 300、余量 100。
    /// 逐档核对分布口径（`center` 用裸词、其余带引号，两种写法都要吃得下）。
    #[test]
    fn justify_content_distributes_main_axis_free_space() {
        fn ys(justify: &str) -> Vec<f32> {
            let extra = if justify.is_empty() {
                String::new()
            } else {
                format!(" justify-content: {}", justify)
            };
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: 400{extra} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }

        let start = ys("");
        assert!(approx_eq(start[0], 0.0) && approx_eq(start[1], 100.0) && approx_eq(start[2], 200.0),
            "未声明必须逐位维持既有顺序流: {:?}", start);

        let end = ys("\"end\"");
        assert!(approx_eq(end[0], 100.0) && approx_eq(end[2], 300.0),
            "end 应整体贴主轴末端: {:?}", end);

        let center = ys("center");
        assert!(approx_eq(center[0], 50.0) && approx_eq(center[2], 250.0),
            "center 应整体居中（上下各留 50）: {:?}", center);

        let between = ys("\"space-between\"");
        assert!(approx_eq(between[0], 0.0) && approx_eq(between[1], 150.0) && approx_eq(between[2], 300.0),
            "space-between 首末贴边、缝宽 100/2=50: {:?}", between);

        let around = ys("\"space-around\"");
        assert!(approx_eq(around[0], 100.0 / 3.0 / 2.0)
            && approx_eq(around[1], 150.0)
            && approx_eq(around[2], 300.0 - 100.0 / 3.0 / 2.0),
            "space-around 每侧半缝（缝宽 100/3）: {:?}", around);

        let evenly = ys("\"space-evenly\"");
        assert!(approx_eq(evenly[0], 25.0) && approx_eq(evenly[1], 150.0) && approx_eq(evenly[2], 275.0),
            "space-evenly 含两端 4 缝等宽 100/4=25: {:?}", evenly);
    }

    /// 边界一：内容溢出（`slack` 为负）时钳 0，绝不把内容往回推成重叠。
    #[test]
    fn justify_content_clamps_negative_slack_on_overflow() {
        fn ys(height: &str, justify: &str) -> Vec<f32> {
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: {height}{justify} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }
        // 容器高 150 < 两件合计 200 → slack = -50，钳 0，`end` 与缺省逐位相同。
        let plain = ys("150", "");
        let end = ys("150", " justify-content: \"end\"");
        assert!(approx_eq(end[0], plain[0]) && approx_eq(end[1], plain[1]),
            "内容溢出时不得回推造成重叠: plain={:?} end={:?}", plain, end);
    }

    /// 边界二：主轴 `weight` 已把余量吃满时，`justify-content` 不改变落位。
    ///
    /// 注：此例中 `slack` 本就是 0（权重分配恰好填满可用高），故断言的是**结果**不位移，
    /// 并**不能**区分代码里 `main_weight == 0` 那道守卫与 `slack > 0.0` 钳位谁先短路——
    /// 该守卫是按「权重与分布互斥」的规则加的纵深防御，此处只锁住用户可见的行为。
    #[test]
    fn justify_content_does_not_shift_when_main_axis_weight_fills_space() {
        fn ys(justify: &str) -> Vec<f32> {
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: 400{justify} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 0 weight: 1 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }
        let plain = ys("");
        let end = ys(" justify-content: \"end\"");
        assert_eq!(plain.len(), 2, "两个流式子件都应落位");
        assert!(approx_eq(plain[1], 100.0), "weight 子件应紧随其后: {:?}", plain);
        assert!(approx_eq(end[0], plain[0]) && approx_eq(end[1], plain[1]),
            "主轴被权重占满时不得再分布: plain={:?} end={:?}", plain, end);
    }

    /// 平移必须**递归**到子树：`LayoutResult` 存绝对坐标，只动容器会把内容留在原地。
    #[test]
    fn justify_content_translates_the_whole_subtree() {
        let dsl = r#"
Window { width: 200 height: 600 VLayout { width: 200 height: 400 justify-content: center
    BoxLayout { width: 200 height: 100
        Label { width: 40 height: 20 }
    }
} }"#;
        let outer = &locate(&parse_layout(dsl))[0].children[0].children[0];
        // 单件已用 100、可用 400 → slack 300，center 前置 150。
        assert!(approx_eq(outer.y, 150.0), "容器应被整体下移 150, got {}", outer.y);
        let inner = &outer.children[0];
        assert!(approx_eq(inner.y, outer.y), "子件必须随子树一起平移: inner={} outer={}", inner.y, outer.y);
    }
}
