//! 树形控件模块
//!
//! 仿照 List 组件实现的树形控件，支持：
//! - 树形数据绑定（泛型 TreeItemData trait）
//! - 模板布局渲染（TreeItemLayout，支持 HLayout/Label/Button 等子组件）
//! - 节点展开/折叠（点击父节点自动切换）
//! - 点击回调返回 (key: String, value: ItemValue)
//! - 子组件点击事件（如模板中 Button 的 @click 回调）
//! - 悬停高亮、选中状态、滚动条
//! - 可搜索过滤（`searchable` + `set_search_keyword`）：按关键词隐藏不匹配的分支，
//!   匹配节点及其祖先链保留可见、含匹配的祖先自动展开
//! - 虚拟可视区间：绘制只遍历 [`virtual_view`](crate::component::virtual_view) 基座给出的
//!   行区间，区间**之上**的整棵子树一次跳过、**之下**的立即收尾（折叠与过滤掉的节点不进区间）
/// `render_item_with_template` 的参数包，避免长参数列表。
/// `render_nodes_with_template` 的参数包，避免长参数列表。
/// `render_hlayout_item` 的参数包，避免长参数列表。
/// `render_image_at` 的参数包，避免长参数列表。
/// `render_label_at` 的参数包，避免长参数列表。
/// `render_button_at` 的参数包，避免长参数列表。
struct RenderButtonAtArgs<'a> {
    render: &'a mut dyn Render,
    component: &'a Component,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    index: usize,
    key: &'a str,
    display_value: &'a str,
    is_hovered: bool,
    node_data: &'a dyn TreeItemData,
}

struct RenderLabelAtArgs<'a> {
    render: &'a mut dyn Render,
    component: &'a Component,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    index: usize,
    key: &'a str,
    display_value: &'a str,
    node_data: &'a dyn TreeItemData,
}

struct RenderImageAtArgs<'a> {
    render: &'a mut dyn Render,
    component: &'a Component,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    index: usize,
    key: &'a str,
    display_value: &'a str,
    node_data: &'a dyn TreeItemData,
}

struct RenderHlayoutItemArgs<'a> {
    render: &'a mut dyn Render,
    layout: &'a Component,
    item_x: f32,
    item_y: f32,
    item_w: f32,
    item_h: f32,
    index: usize,
    key: &'a str,
    display_value: &'a str,
    is_hovered: bool,
    node_data: &'a dyn TreeItemData,
}

struct RenderNodesWithTemplateArgs<'a> {
    render: &'a mut dyn Render,
    nodes: &'a [InternalTreeNode],
    depth: usize,
    y_offset: &'a mut f32,
    row_counter: &'a mut usize,
    item_height: f32,
    path_acc: &'a mut Vec<usize>,
    range: &'a VisibleRange,
}

struct RenderItemWithTemplateArgs<'a> {
    render: &'a mut dyn Render,
    template: &'a Component,
    item_x: f32,
    item_y: f32,
    item_w: f32,
    item_h: f32,
    depth: usize,
    is_hovered: bool,
    is_selected: bool,
    index: usize,
    key: &'a str,
    display_value: &'a str,
    has_children: bool,
    is_expanded: bool,
    checked: bool,
    indeterminate: bool,
    node_data: &'a dyn TreeItemData,
}

pub struct RenderItemDefaultArgs<'a> {
    pub render: &'a mut dyn Render,
    pub item_y: f32,
    pub depth: usize,
    pub is_hovered: bool,
    pub is_selected: bool,
    pub _key: &'a str,
    pub display_value: &'a str,
    pub has_children: bool,
    pub is_expanded: bool,
    pub checked: bool,
    pub indeterminate: bool,
    pub icon: Option<&'a str>,
}
struct RenderNodesDefaultArgs<'a> {
    render: &'a mut dyn Render,
    nodes: &'a [InternalTreeNode],
    depth: usize,
    y_offset: &'a mut f32,
    row_counter: &'a mut usize,
    path_acc: &'a mut Vec<usize>,
    range: &'a VisibleRange,
}

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight};
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::virtual_view::{content_extent, visible_range, RowWindow, VirtualStats, VisibleRange};
use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::{Widget, Clickable, DndAuto, dnd_mapped_index,
    row_text_width, row_label_text_x, row_button_text_x};
use crate::component::widget::list::FieldGettable;
use crate::component::widget::scrollview::ScrollAnimator;
use crate::operation::hoverable::Hoverable;

use huiyu_gui_common::value::{Value, ItemValue};

// ======================== 1. 数据接口 ========================

/// 属性文本 → 开关：`0` / `false` / `off` / `no` / `none` 视为关闭，其余（含缺省）视为开启。
/// 与 ScrollView 的 `scroll-easing` 等开关同一口径，不区分大小写。
fn parse_flag(value: &str) -> bool {
    !matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "0" | "false" | "off" | "no" | "none"
    )
}

/// 树节点数据项的统一访问接口
///
/// 类似 List 的 ListItemData，但额外提供 key（唯一标识）和 children（子节点列表）
pub trait TreeItemData: Send + Sync + 'static {
    /// 获取节点的唯一标识键（用于点击回调时识别节点）
    fn key(&self) -> String;

    /// 按字段名获取值，返回字符串表示（用于模板渲染 {{field}}）
    fn get_value(&self, field_name: &str) -> Option<String>;

    /// 获取默认显示值（当模板中未指定字段名时使用，通常用于显示 label 文本）
    fn display_value(&self) -> String;

    /// 将自身 clone 为 Box&lt;dyn Any&gt;，用于回调传参时 downcast 为具体类型
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync>;

    /// 将自身 clone 为 Box&lt;dyn TreeItemData&gt;，用于缓存和递归构建子树
    fn clone_box(&self) -> Box<dyn TreeItemData>;

    /// 获取子节点列表
    fn children(&self) -> Vec<Box<dyn TreeItemData>>;

    /// 是否有子节点
    fn has_children(&self) -> bool {
        !self.children().is_empty()
    }
}

// MaybeIntoTreeItems 和 MaybeIntoTreeItem 已移除
// 改用全局类型转换注册表 + FieldAccessor 宏自动注册的方式

use std::sync::RwLock;
use std::sync::Arc;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

/// 类型转换函数类型：将 Box<dyn Any + Send + Sync> 转为 Box<dyn TreeItemData>
type AnyToTreeItemFn = fn(Box<dyn std::any::Any + Send + Sync>) -> Option<Box<dyn TreeItemData>>;

/// 从 &dyn Any 读取 key/display_value 的函数类型
type AnyReadFieldFn = fn(&dyn std::any::Any) -> Option<String>;

/// 从 &dyn Any 按字段名读取值的函数类型（用于 {{field_name}} 模板插值）
type AnyGetFieldFn = fn(&dyn std::any::Any, &str) -> Option<String>;

/// 从 &dyn Any 克隆为 Box<dyn Any> 的函数类型（用于 AnyTreeItemData::clone_any 返回实际类型）
type AnyCloneFn = fn(&dyn std::any::Any) -> Option<Box<dyn std::any::Any + Send + Sync>>;

/// 全局类型转换注册表
static TREE_ITEM_CONVERTERS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyToTreeItemFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 全局字段读取注册表（key 读取）
static TREE_ITEM_KEY_READERS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyReadFieldFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 全局字段读取注册表（display_value 读取）
static TREE_ITEM_DISPLAY_READERS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyReadFieldFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 全局字段读取注册表（按字段名读取任意字段值，用于模板 {{field_name}} 插值）
static TREE_ITEM_FIELD_GETTERS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyGetFieldFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 全局克隆注册表（从 &dyn Any 克隆为 Box<dyn Any>，保留实际类型）
static TREE_ITEM_CLONE_FNS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyCloneFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册类型转换函数（由 FieldAccessor 宏自动调用）
pub fn register_tree_item_converter<T: 'static>(converter: AnyToTreeItemFn) {
    let type_id = std::any::TypeId::of::<T>();
    let mut registry = TREE_ITEM_CONVERTERS.write().unwrap();
    registry.insert(type_id, converter);
}

/// 注册字段读取函数（由 FieldAccessor 宏自动调用）
pub fn register_tree_item_field_readers<T: 'static>(key_reader: AnyReadFieldFn, display_reader: AnyReadFieldFn) {
    let type_id = std::any::TypeId::of::<T>();
    {
        let mut registry = TREE_ITEM_KEY_READERS.write().unwrap();
        registry.insert(type_id, key_reader);
    }
    {
        let mut registry = TREE_ITEM_DISPLAY_READERS.write().unwrap();
        registry.insert(type_id, display_reader);
    }
}

/// 注册按字段名读取函数（由 FieldAccessor 宏自动调用，用于模板 {{field_name}} 插值）
pub fn register_tree_item_field_getter<T: 'static>(getter: AnyGetFieldFn) {
    let type_id = std::any::TypeId::of::<T>();
    let mut registry = TREE_ITEM_FIELD_GETTERS.write().unwrap();
    registry.insert(type_id, getter);
}

/// 注册克隆函数（由 FieldAccessor 宏自动调用，用于 AnyTreeItemData::clone_any 返回实际类型）
pub fn register_tree_item_clone_fn<T: Clone + Send + Sync + 'static>() {
    let type_id = std::any::TypeId::of::<T>();
    let mut registry = TREE_ITEM_CLONE_FNS.write().unwrap();
    registry.insert(type_id, |any: &dyn std::any::Any| {
        any.downcast_ref::<T>().map(|v| Box::new(v.clone()) as Box<dyn std::any::Any + Send + Sync>)
    });
}

/// 尝试将 Box<dyn Any + Send + Sync> 转为 Box&lt;dyn TreeItemData&gt;
/// 使用全局注册表查找对应类型的转换函数
pub fn try_any_to_tree_item(any: Box<dyn std::any::Any + Send + Sync>) -> Option<Box<dyn TreeItemData>> {
    let type_id = (*any).type_id();
    let registry = TREE_ITEM_CONVERTERS.read().unwrap();
    if let Some(converter) = registry.get(&type_id) {
        converter(any)
    } else {
        None
    }
}

/// 尝试将 Box<dyn Any + Send + Sync> 转为 Vec<Box&lt;dyn TreeItemData&gt;>
/// 对于 Vec&lt;T&gt; 类型，将每个元素转换；对于单个 T 类型，包装为单元素 Vec
pub fn try_any_to_tree_items(any: Box<dyn std::any::Any + Send + Sync>) -> Option<Vec<Box<dyn TreeItemData>>> {
    let type_id = (*any).type_id();
    let registry = TREE_ITEM_CONVERTERS.read().unwrap();

    // 尝试直接转换（单个值）
    if let Some(converter) = registry.get(&type_id)
        && let Some(item) = converter(any) {
            return Some(vec![item]);
        }

    None
}

/// 从 &dyn Any 读取 key 值
fn try_read_key_from_any(any: &dyn std::any::Any) -> Option<String> {
    let type_id = any.type_id();
    let registry = TREE_ITEM_KEY_READERS.read().unwrap();
    if let Some(reader) = registry.get(&type_id) {
        reader(any)
    } else {
        None
    }
}

/// 从 &dyn Any 读取 display_value
fn try_read_display_from_any(any: &dyn std::any::Any) -> Option<String> {
    let type_id = any.type_id();
    let registry = TREE_ITEM_DISPLAY_READERS.read().unwrap();
    if let Some(reader) = registry.get(&type_id) {
        reader(any)
    } else {
        None
    }
}

/// 从 &dyn Any 按字段名读取值（用于模板 {{field_name}} 插值）
fn try_get_field_from_any(any: &dyn std::any::Any, field_name: &str) -> Option<String> {
    let type_id = any.type_id();
    let registry = TREE_ITEM_FIELD_GETTERS.read().unwrap();
    if let Some(getter) = registry.get(&type_id) {
        getter(any, field_name)
    } else {
        None
    }
}

/// 从 &dyn Any 克隆为 Box<dyn Any>（保留实际类型，用于 AnyTreeItemData::clone_any）
fn try_clone_from_any(any: &dyn std::any::Any) -> Option<Box<dyn std::any::Any + Send + Sync>> {
    let type_id = any.type_id();
    let registry = TREE_ITEM_CLONE_FNS.read().unwrap();
    if let Some(clone_fn) = registry.get(&type_id) {
        clone_fn(any)
    } else {
        None
    }
}

// 基础类型的 TreeItemData 实现：key 为字符串表示，children 为空
macro_rules! impl_tree_item_for_primitive {
    ($($t:ty),*) => {
        $(
            impl TreeItemData for $t {
                fn key(&self) -> String { self.to_string() }
                fn get_value(&self, field_name: &str) -> Option<String> {
                    if field_name.is_empty() || field_name == "value" {
                        Some(self.to_string())
                    } else {
                        None
                    }
                }
                fn display_value(&self) -> String { self.to_string() }
                fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
                fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.clone()) }
                fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
            }
        )*
    };
}

impl_tree_item_for_primitive!(bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char);

/// 为所有实现了 FieldGettable 的类型提供 TreeItemData 的 blanket 实现
/// 使得用户自定义结构体（如 TreeData）可以直接作为树节点数据使用
/// 支持 #`key` 属性标记的字段作为唯一标识
/// 支持 children 字段自动递归构建子树
impl<T> TreeItemData for T
where
    T: FieldGettable + Send + Sync + Clone + 'static,
{
    fn key(&self) -> String {
        self.get_field_value("key")
            .or_else(|| self.get_field_value("id"))
            .map(|v| v.to_string())
            .unwrap_or_else(|| self.display_value())
    }

    fn get_value(&self, field_name: &str) -> Option<String> {
        self.get_field_value(field_name).map(|v| v.to_string())
    }

    fn display_value(&self) -> String {
        self.get_field_value("name")
            .or_else(|| self.get_field_value("label"))
            .or_else(|| self.get_field_value("title"))
            .map(|v| v.to_string())
            .unwrap_or_else(|| format!("{:?}", &*self as &dyn std::any::Any))
    }

    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
        Box::new(self.clone())
    }

    fn clone_box(&self) -> Box<dyn TreeItemData> {
        Box::new(self.clone())
    }

    fn children(&self) -> Vec<Box<dyn TreeItemData>> {
        // 通过 get_field_any 访问 children 字段（支持 Vec<T> 类型的子节点列表）
        if let Some(any_box) = self.get_field_any("children") {
            // 尝试 downcast 为 Vec<T>（T 与 Self 相同类型）
            if let Some(children) = any_box.downcast_ref::<Vec<T>>() {
                return children.iter()
                    .map(|child| Box::new(child.clone()) as Box<dyn TreeItemData>)
                    .collect();
            }
        }
        Vec::new()
    }
}

impl TreeItemData for str {
    fn key(&self) -> String { self.to_string() }
    fn get_value(&self, field_name: &str) -> Option<String> {
        if field_name.is_empty() || field_name == "value" {
            Some(self.to_string())
        } else {
            None
        }
    }
    fn display_value(&self) -> String { self.to_string() }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.to_string()) }
    fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.to_string()) }
    fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
}

impl TreeItemData for String {
    fn key(&self) -> String { self.clone() }
    fn get_value(&self, field_name: &str) -> Option<String> {
        if field_name.is_empty() || field_name == "value" {
            Some(self.clone())
        } else {
            None
        }
    }
    fn display_value(&self) -> String { self.clone() }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
    fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.clone()) }
    fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
}

/// 包装 Box<dyn Any + Send + Sync> 实现 TreeItemData
/// 用于从 View 字段（Vec<T>）通过 get_field_as_any_vec 传递数据到 Tree
pub(crate) struct AnyTreeItemData {
    /// 使用 Arc 内部存储，使得 clone_any 可以对任意类型都生效（无需枚举具体类型）
    inner: std::sync::Arc<dyn std::any::Any + Send + Sync>,
    /// 预计算的子节点列表（在构造时从原始数据提取，因为运行时无法从 dyn Any 调用 trait 方法）
    children: Vec<Box<dyn TreeItemData>>,
}

impl AnyTreeItemData {
    pub fn new(inner: Box<dyn std::any::Any + Send + Sync>) -> Self {
        // 使用全局注册表尝试将 Box<dyn Any> 转为 Box<dyn TreeItemData>
        // 如果成功，可以正确提取 children，然后重新创建 inner
        let type_id = (*inner).type_id();
        let has_converter = {
            let registry = TREE_ITEM_CONVERTERS.read().unwrap();
            registry.contains_key(&type_id)
        };

        if has_converter {
            // 类型已注册，先转为 TreeItemData 再提取 children
            // try_any_to_tree_item 会消费 inner，如果成功则提取 children 并重建 inner
            if let Some(tree_item) = try_any_to_tree_item(inner) {
                let children = tree_item.children();
                let new_inner = tree_item.clone_any();
                return Self {
                    inner: std::sync::Arc::from(new_inner),
                    children,
                };
            }
            // 如果转换失败（不应该发生，因为类型已注册），返回空 children
            // 但 inner 已经被消费了，所以这里无法恢复
            // 使用默认空值
            return Self {
                inner: std::sync::Arc::from(Box::new(()) as Box<dyn std::any::Any + Send + Sync>),
                children: Vec::new(),
            };
        }

        // 类型未注册，使用空 children
        Self {
            inner: std::sync::Arc::from(inner),
            children: Vec::new(),
        }
    }

    /// 创建带子节点的 AnyTreeItemData（当前仅测试使用）
    #[cfg(test)]
    pub fn new_with_children(inner: Box<dyn std::any::Any + Send + Sync>, children: Vec<Box<dyn TreeItemData>>) -> Self {
        Self {
            inner: std::sync::Arc::from(inner),
            children,
        }
    }

    /// 从 Box<dyn TreeItemData> 构造，在构造时提取子节点列表
    /// 这样 InternalTreeNode::from_data 递归调用 children() 时能正确返回子节点
    pub fn from_tree_item_data(data: Box<dyn TreeItemData>) -> Self {
        let children = data.children();
        let inner = data.clone_any();
        Self {
            inner: std::sync::Arc::from(inner),
            children,
        }
    }
}

impl TreeItemData for AnyTreeItemData {
    fn key(&self) -> String {
        // 尝试通过全局注册表读取 key
        if let Some(key) = try_read_key_from_any(&*self.inner) {
            return key;
        }
        self.display_value()
    }

    fn get_value(&self, field_name: &str) -> Option<String> {
        // 优先使用通用字段读取注册表（支持任意字段名）
        if let Some(value) = try_get_field_from_any(&*self.inner, field_name) {
            return Some(value);
        }
        // 回退：使用 key/display 读取注册表
        let key_result = try_read_key_from_any(&*self.inner);
        let display_result = try_read_display_from_any(&*self.inner);

        match field_name {
            "key" | "id" => key_result.or(display_result),
            "name" | "label" | "title" | "value" => display_result.or(key_result),
            // 未知字段一律返回 None：与具体类型（FieldGettable blanket impl 对缺失字段返回
            // None）保持一致。此前兜底伪造 display_value，会使 node_icon_path 的 get_value("icon")
            // 在数据无 icon 字段时错误返回节点显示文本，Tree 再拿该文本当图片路径去 load_rgba，
            // 触发「资源图片加载失败」告警（如设计器对象树）。
            _ => None,
        }
    }

    fn display_value(&self) -> String {
        // 尝试通过全局注册表读取 display_value
        if let Some(display) = try_read_display_from_any(&*self.inner) {
            return display;
        }
        if let Some(s) = self.inner.downcast_ref::<String>() {
            return s.clone();
        }
        if let Some(v) = self.inner.downcast_ref::<u64>() {
            return v.to_string();
        }
        if let Some(v) = self.inner.downcast_ref::<i64>() {
            return v.to_string();
        }
        if let Some(v) = self.inner.downcast_ref::<usize>() {
            return v.to_string();
        }
        format!("{:?}", &*self.inner as &dyn std::any::Any)
    }

    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
        // 尝试通过全局克隆注册表将 inner 克隆为实际类型
        // 这样调用方可以通过 downcast 获取原始类型（如 TreeData）
        if let Some(cloned) = try_clone_from_any(&*self.inner) {
            return cloned;
        }
        // 未注册类型：使用 ArcAnyWrapper 包装
        Box::new(ArcAnyWrapper)
    }

    fn clone_box(&self) -> Box<dyn TreeItemData> {
        // 递归 clone 子节点
        let cloned_children: Vec<Box<dyn TreeItemData>> = self.children.iter()
            .map(|child| child.clone_box())
            .collect();
        // 克隆 Arc（增加引用计数），然后包装为新的 AnyTreeItemData
        let cloned_inner = self.inner.clone();
        Box::new(AnyTreeItemData {
            inner: cloned_inner,
            children: cloned_children,
        })
    }

    fn children(&self) -> Vec<Box<dyn TreeItemData>> {
        // 返回预计算的子节点列表
        self.children.iter()
            .map(|child| child.clone_any())
            .map(|any| Box::new(AnyTreeItemData::new(any)) as Box<dyn TreeItemData>)
            .collect()
    }
}

/// Arc 包装器，用于在 clone_any 中传递 Arc 引用
/// 调用方通过 downcast_ref::<ArcAnyWrapper>() 拿到 Arc，再 downcast 内部类型
#[derive(Clone)]
struct ArcAnyWrapper;

// ======================== 2. 内部树节点 ========================

/// 内部树节点结构体
///
/// 包装 TreeItemData trait 对象，附加展开/折叠状态、选中状态和可见性信息
struct InternalTreeNode {
    /// 数据项（trait object）
    data: Box<dyn TreeItemData>,
    /// 是否展开
    expanded: bool,
    /// 是否选中（复选框）
    checked: bool,
    /// 是否半选（子节点部分选中时显示"—"）
    indeterminate: bool,
    /// 子节点列表
    children: Vec<InternalTreeNode>,
}

impl InternalTreeNode {
    fn new(data: Box<dyn TreeItemData>) -> Self {
        Self {
            data,
            expanded: false,
            checked: false,
            indeterminate: false,
            children: Vec::new(),
        }
    }

    /// 从数据项递归构建整棵树
    fn from_data(data: Box<dyn TreeItemData>) -> Self {
        let mut node = Self::new(data);
        let child_data_list = node.data.children();
        for child_data in child_data_list {
            node.children.push(Self::from_data(child_data));
        }
        node
    }

    /// 计算可见节点总数（含自身），折叠的子树不计入
    fn visible_count(&self) -> usize {
        let mut count = 1; // 自身
        if self.expanded {
            for child in &self.children {
                count += child.visible_count();
            }
        }
        count
    }

    /// 根据路径获取节点的不可变引用
    fn find_by_path<'a>(&'a self, path: &[usize]) -> Option<&'a InternalTreeNode> {
        if path.is_empty() {
            return Some(self);
        }
        let &first = path.first()?;
        self.children.get(first)?.find_by_path(&path[1..])
    }

    /// 根据路径获取节点的可变引用
    fn find_by_path_mut(&mut self, path: &[usize]) -> Option<&mut InternalTreeNode> {
        if path.is_empty() {
            return Some(self);
        }
        let first = *path.first()?;
        self.children.get_mut(first)?.find_by_path_mut(&path[1..])
    }

    /// 向下传播复选框状态：将所有子节点设置为与父节点相同的状态
    fn propagate_down(node: &mut InternalTreeNode, checked: bool) {
        for child in &mut node.children {
            child.checked = checked;
            child.indeterminate = false;
            Self::propagate_down(child, checked);
        }
    }

    /// 根据子节点的选中状态更新当前节点的 checked/indeterminate
    /// - 所有子节点选中 → checked=true, indeterminate=false
    /// - 部分子节点选中 → checked=false, indeterminate=true
    /// - 无子节点选中 → checked=false, indeterminate=false
    fn update_from_children(node: &mut InternalTreeNode) {
        if node.children.is_empty() {
            return;
        }
        let total = node.children.len();
        let checked_count = node.children.iter().filter(|c| c.checked).count();
        let indeterminate_count = node.children.iter().filter(|c| c.indeterminate).count();

        if checked_count == total {
            // 全部选中
            node.checked = true;
            node.indeterminate = false;
        } else if checked_count > 0 || indeterminate_count > 0 {
            // 部分选中（含半选状态）
            node.checked = false;
            node.indeterminate = true;
        } else {
            // 无选中
            node.checked = false;
            node.indeterminate = false;
        }
    }
}

// ======================== 3. 点击回调类型 ========================

/// 树节点点击回调类型
///
/// 回调参数为 (key: String, value: ItemValue&lt;Value&gt;)
/// - key: 节点的唯一标识（由 TreeItemData::key() 提供）
/// - value: 节点数据的泛型包装（Value 或具体结构体）
pub type TreeClickCallback = Box<dyn FnMut(String, ItemValue<Value>) + Send>;

// ======================== 4. 选择模式 ========================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionMode {
    None,
    Single,
    Multiple,
}

///  后续增强（T3）：拖放到某节点行时的**三分区放置模式**。
///
/// 依据光标在该行的纵向位置判定：上 1/3 为插到目标之前（`Before`），下 1/3 为
/// 插到目标之后（`After`），中间 1/3 为放入目标作为其子节点（`Into`）。
/// 与主流树控件（IDEA/Windows 资源管理器）拖放手感一致。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TreeDropMode {
    /// 插入为目标的前一个同级。
    Before,
    /// 放入目标内部，成为其最后一个子节点。
    Into,
    /// 插入为目标的下一个同级。
    After,
}

// ======================== 5. 点击信息结构体 ========================

/// 树节点点击返回信息
#[derive(Clone, Debug)]
pub struct TreeClickInfo {
    /// 被点击节点的扁平行索引（用于 Event::item_index）
    pub row_index: usize,
    /// 被点击节点的路径
    pub path: Vec<usize>,
    /// 被点击节点的 key
    pub key: String,
    /// 如果点击了模板中的子组件（如 @click 的 Button），则为 handler 名
    pub child_handler: Option<String>,
}

// ======================== 6. Tree 控件主体 ========================

/// 树形控件结构体
///
/// 仿照 List 实现，支持数据绑定、模板布局、展开/折叠、滚动、选择，
/// 点击回调返回 (key, ItemValue) 而非索引。
/// 图标缓存条目：`(缩放后像素, 宽, 高)`。
type TreeIconCacheEntry = (Arc<Vec<u8>>, u32, u32);
/// 行代理缓存：`(代理, 展开路径列表)`。
type RowProxyCache = (crate::component::virtual_view::RowProxy, Vec<Vec<usize>>);
/// 行模板尺寸插值所需的当前行上下文（渲染与命中共用同一份，保证画在哪就点在哪）。
#[derive(Clone)]
struct RowDataCtx<'a> {
    data: &'a dyn TreeItemData,
    index: usize,
    key: String,
    display_value: String,
}
pub struct Tree {
    /// DSL 中的字符串标识（`id: xxx`），供 WidgetFactory::with_tree_by_id 命令式定位实例
    /// （与 Canvas/Surface 的 id 字段同构）
    pub id: String,
    /// 树控件的 x 坐标位置
    pub x: f32,
    /// 树控件的 y 坐标位置
    pub y: f32,
    /// 树控件的宽度
    pub width: f32,
    /// 树控件的高度
    pub height: f32,

    /// 根节点列表
    roots: Vec<InternalTreeNode>,

    /// 每行高度
    pub row_height: f32,
    /// 缩进宽度（每层级的像素偏移）
    pub indent_width: f32,

    /// 节点布局模板（可选），来自 UI 文件中的 TreeItemLayout 子定义
    item_layout_template: Option<Component>,

    /// 当前选中节点的路径（Vec&lt;usize&gt; 表示从根到选中节点的每层子索引）
    selected_path: Option<Vec<usize>>,
    /// 选择模式
    pub selection_mode: SelectionMode,

    /// 是否显示复选框（DSL `checkable`，别名 `show-checkbox`）
    pub checkable: bool,

    /// 是否按数据字段 `icon` 自动绘制节点图标（DSL `auto-icon`）。
    /// 默认 `true` 保持历史语义；设为 `false` 后业务可自由使用 `icon` 字段名承载徽标文本等数据，
    /// 不再被框架隐式拦截并挤占行模板（advice §13）。
    pub auto_icon: bool,
    /// 最近一次绑定重放的 `expand-level`（同值短路，避免反复冲掉用户手点展开）。
    last_expand_level: Option<usize>,
    /// 最近一次绑定重放的 `expanded-keys` spec（同值短路）。
    last_expanded_keys: Option<String>,

    ///  后续增强：DSL `drop-into` —— 是否允许把**根层**节点也拖入另一节点内部成为其子。
    /// 默认 false：根层源沿用「按行插入根重排」，与平铺绑定列表（`Vec<T>` 根层一一映射）的
    /// 既有手感及模型回写逐字一致；true 时根层源落在某行中间三分之一即就地改父子。
    /// 开启后拖放悬停还会亮整行表达「放入内部」（见 `drop_into_preview`）。
    pub drop_into: bool,

    /// 默认展开全部（`default-expand-all`）：数据首次到达时把整棵树铺开
    pub default_expand_all: bool,
    /// 默认展开到第 N 层（`default-expand-level`）：根层为第 1 层，`0` / `1` 表示不展开
    pub default_expand_level: usize,
    /// 默认展开的节点索引路径（`default-expanded: "0,1/0"`）；
    /// 与 `default-expand-all` 同时存在时以前者为准
    pub default_expanded_paths: Vec<Vec<usize>>,
    /// 默认选中节点（`default-selected`）：先按 `#[key]` 匹配，未命中再按索引路径 `"0/1"`
    pub default_selected: Option<String>,
    /// 默认勾选的节点 key 列表（`default-checked: "k1,k2"`）：仅 `checkable` 时生效
    pub default_checked_keys: Vec<String>,
    /// 最近一次经 `set_default_checked` 记下的 spec 原文：供 `set_attr("default-checked")`
    /// 的绑定重放做同值短路（绑定重放每轮回推同一份 spec，不短路会把用户手点的勾选冲掉）。
    /// 命令式入口不走短路（调用方明确要重放），但同样会更新本值。
    pub last_checked_spec: Option<String>,
    /// 默认值是否已应用：只在数据首次到达时应用一次，之后的数据刷新不覆盖用户交互
    defaults_applied: bool,
    /// `reapply-defaults` 开关。默认 `false` —— 保持「默认值只应用一次」既有语义
    /// （反复推送同一份数据不会把用户手动折叠过的分支又弹开）；置 `true` 后每次 `set_data`
    /// 都强制重放 `default-expand-*` / `default-selected` / `default-checked`。
    pub reapply_defaults: bool,

    /// 是否可搜索（由 DSL `searchable` 属性驱动）：为 true 时才允许按关键词过滤节点；
    /// 为 false 时即使设置了 `search_keyword` 也不生效（始终显示全部节点）。
    pub searchable: bool,
    /// 当前搜索关键词（原始文本，匹配时按大小写不敏感子串比较）；为空表示不过滤。
    search_keyword: String,
    /// 参与搜索匹配的额外字段名列表（DSL `search-fields: "name,org_code"`）。
    /// 空表 ⇒ 只按 `display_value` + `key` 匹配（逐字等于改造前）；非空 ⇒ 额外对每个字段调
    /// [`TreeItemData::get_value`] 取字符串参与子串匹配。
    pub search_fields: Vec<String>,
    /// 匹配判据是否包含 `key()`（DSL `search-match-key`，默认 `true` = 存量口径）。
    /// 置 `false` 后只按 `display_value` + `search_fields` 匹配——`search-fields` 只能加字段、
    /// 减不掉 key，key 是内部数字 id 的树（敲 `1` 命中 1/11/12/21…）只能靠这个开关收敛。
    pub search_match_key: bool,
    /// 过滤生效时「可见」节点的路径集合：包含匹配节点本身及其全部祖先节点。
    /// 非过滤态（未启用搜索或关键词为空）此集合为空，遍历时按“全部可见”处理。
    filter_visible: HashSet<Vec<usize>>,
    /// 过滤生效时需「强制展开」的祖先节点路径集合：自身不匹配但子树含匹配的节点，
    /// 展开它们以露出深处的匹配项。非过滤态为空。
    filter_expand: HashSet<Vec<usize>>,

    /// 垂直滚动偏移量
    pub scroll_offset: f32,
    /// 树控件是否获得焦点
    pub is_focused: bool,
    /// 当前悬停的行索引（扁平化后的可见行号）
    hovered_row_index: Option<usize>,
    /// C3：下一次增量渲染的一次性 hover 行裁剪（逻辑坐标 x/y/w/h）。
    hover_damage: std::cell::Cell<Option<(f32, f32, f32, f32)>>,
    /// 是否处于注册表脏渲染入口；全量帧必须为 false。
    incremental_render: std::cell::Cell<bool>,
    /// 拖放悬停当前落在「放入节点内部」档的行号（仅 `drop-into` 开启时登记）：
    /// 整行亮色表达 Into，期间抑制插入线（线表达的是同级插入，与 Into 语义相反）。
    drop_into_preview: Option<usize>,

    // 滚动条拖动状态
    is_dragging_scrollbar: bool,
    scrollbar_drag_start_y: f32,
    scrollbar_drag_start_offset: f32,

    /// 纵向滚动动画器（渐进曲线 + 惯性），与 ScrollView/List 共用同一套状态机语义；
    /// 由帧驱动 `advance_scroll_anim` 逐帧推进，`Cell` 承载以兼容 `&self` 探测。
    y_anim: Cell<ScrollAnimator>,
    /// 渐进曲线开关（默认开，DSL `scroll-easing="off"` 可关）：关闭后滚轮即时落位。
    pub smooth_enabled: bool,
    /// 惯性(momentum)开关（默认开，DSL `scroll-inertia="off"` 可关）。
    pub inertia_enabled: bool,

    /// 背景颜色（可选）
    pub background_color: Option<ColorStyle>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态下行背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 点击锁定（选中）状态下行背景颜色（可选，来自 `:clicked`）；
    /// 未配置时选中色回退到主题的 `list_item_bg_selected`。
    pub clicked_bg_color: Option<String>,

    /// 节点点击回调
    click_callback: Option<TreeClickCallback>,

    /// 节点图标缓存：图片路径 → 已解码 RGBA（None 表示加载失败，负缓存避免每帧重试）。
    /// render 为 `&self`，故用 RefCell 内部可变；单线程渲染路径下无并发借用。
    icon_cache: RefCell<HashMap<String, Option<TreeIconCacheEntry>>>,
    row_proxy_cache: RefCell<Option<Arc<RowProxyCache>>>,
}

impl Tree {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            roots: Vec::new(),
            row_height: 30.0,
            indent_width: 20.0,
            item_layout_template: None,
            selected_path: None,
            selection_mode: SelectionMode::Single,
            checkable: false,
            auto_icon: true,
            last_expand_level: None,
            last_expanded_keys: None,
            drop_into: false,
            default_expand_all: false,
            default_expand_level: 0,
            default_expanded_paths: Vec::new(),
            default_selected: None,
            default_checked_keys: Vec::new(),
            last_checked_spec: None,
            defaults_applied: false,
            reapply_defaults: false,
            searchable: false,
            search_keyword: String::new(),
            search_fields: Vec::new(),
            search_match_key: true,
            filter_visible: HashSet::new(),
            filter_expand: HashSet::new(),
            scroll_offset: 0.0,
            is_focused: false,
            hovered_row_index: None,
            hover_damage: std::cell::Cell::new(None),
            incremental_render: std::cell::Cell::new(false),
            drop_into_preview: None,
            is_dragging_scrollbar: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset: 0.0,
            y_anim: Cell::new(ScrollAnimator::new()),
            smooth_enabled: true,
            inertia_enabled: true,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            clicked_bg_color: None,
            click_callback: None,
            icon_cache: RefCell::new(HashMap::new()),
            row_proxy_cache: RefCell::new(None),
        }
    }

    /// 设置树的数据，从根节点数据列表构建整棵树
    pub fn set_data<T: TreeItemData + 'static>(&mut self, items: Vec<T>) {
        // 空推送 = 「退回无数据态」，与 [`Self::set_data_any`] 同口径（见彼处注释）。
        if items.is_empty() {
            self.clear_data();
            return;
        }
        self.row_proxy_cache.replace(None);
        self.roots = items.into_iter()
            .map(|item| InternalTreeNode::from_data(Box::new(item)))
            .collect();
        // 数据更换后旧路径集合失效，按当前关键词重建过滤集。
        self.rebuild_filter();
        // `reapply-defaults` 开 ⇒ 每次数据重建都重放默认值（force）；
        // 关（默认）⇒ 维持「首次到达应用一次」，既有回归 `defaults_apply_once_and_survive_data_refresh` 逐字不变。
        self.apply_defaults(self.reapply_defaults);
    }

    /// 清空所有数据
    pub fn clear_data(&mut self) {
        self.row_proxy_cache.replace(None);
        self.roots.clear();
        self.selected_path = None;
        self.filter_visible.clear();
        self.filter_expand.clear();
        // 退回「无数据」态：下次填充数据时重新应用 DSL 里的默认展开/选中/勾选
        self.defaults_applied = false;
    }

    /// 获取根节点数量
    pub fn root_count(&self) -> usize {
        self.roots.len()
    }

    /// 获取当前悬停的行索引
    pub fn get_hovered_row_index(&self) -> Option<usize> {
        self.hovered_row_index
    }

    pub fn clear_hover(&mut self) {
        self.hovered_row_index = None;
        self.hover_damage.set(None);
    }

    /// C3：旧/新 hover 行并集；仅相邻行且并集不超过控件高度 30% 时启用。
    fn hover_damage_rect(&self, old_row: Option<usize>) -> Option<(f32, f32, f32, f32)> {
        let (lo, hi) = match (old_row, self.hovered_row_index) {
            (Some(a), Some(b)) => (a.min(b), a.max(b)),
            (Some(a), None) | (None, Some(a)) => (a, a),
            (None, None) => return None,
        };
        if hi - lo > 1 {
            return None;
        }
        let y0 = self.y + lo as f32 * self.row_height - self.scroll_offset - 1.0;
        let y1 = self.y + (hi + 1) as f32 * self.row_height - self.scroll_offset + 1.0;
        let rect = (self.x, y0, self.width, y1 - y0);
        if rect.3 > (self.height * 0.30).max(self.row_height * 2.0)
            || rect.1 <= self.y + 2.0
            || rect.1 + rect.3 >= self.y + self.height - 2.0
        {
            return None;
        }
        Some(rect)
    }

    /// 从 Box&lt;dyn Any&gt; 列表设置树的数据（用于 set_tree_data_any 内部调用）
    /// 注意：此方法尝试 downcast 为具体类型以正确提取子节点
    /// 如果 downcast 失败，则使用 AnyTreeItemData 包装（子节点为空）
    pub fn set_data_any(&mut self, items: Vec<Box<dyn std::any::Any + Send + Sync>>) {
        // 空推送 = 「退回无数据态」（与 [`Self::clear_data`] 同语义）：模型行清空（如对话框
        // 关闭/重开）经数据回灌走的就是这条路。此前只在 roots 非空时重建，`defaults_applied`
        // 残留为 true ⇒ 下次填充数据时默认展开/选中/勾选全部被跳过（实测：管理科室对话框
        // 关闭再打开，「已选 N 个科室」统计在、树行在、勾选全丢）。
        if items.is_empty() {
            self.clear_data();
            return;
        }
        // 保存旧的展开状态
        let old_expanded = self.collect_expanded_states();
        self.row_proxy_cache.replace(None);
        self.roots = items.into_iter()
            .map(|item| {
                let any_tree_item = AnyTreeItemData::new(item);
                InternalTreeNode::from_data(Box::new(any_tree_item))
            })
            .collect();
        // 恢复展开状态
        self.restore_expanded_states(&old_expanded);
        // 数据重建后按当前关键词重建过滤集。
        self.rebuild_filter();
        // 与 [`Self::set_data`] 同口径：`reapply-defaults` 开 ⇒ 每次数据重建都重放默认值。
        // 此前硬编码 false，使 DSL 侧 `reapply-defaults: true` 在回灌路径上静默失效。
        self.apply_defaults(self.reapply_defaults);
    }

    /// 从 Box&lt;dyn TreeItemData&gt; 列表设置树的数据（推荐使用此方法）
    /// 此方法能正确递归构建子树，因为 TreeItemData::children() 可用
    pub fn set_data_from_items(&mut self, items: Vec<Box<dyn TreeItemData>>) {
        // 空推送 = 「退回无数据态」，与 [`Self::set_data_any`] 同口径（见彼处注释）。
        if items.is_empty() {
            self.clear_data();
            return;
        }
        // 保存旧的展开状态
        let old_expanded = self.collect_expanded_states();
        self.row_proxy_cache.replace(None);
        self.roots = items.into_iter()
            .map(InternalTreeNode::from_data)
            .collect();
        // 恢复展开状态
        self.restore_expanded_states(&old_expanded);
        // 数据重建后按当前关键词重建过滤集。
        self.rebuild_filter();
        // 与 [`Self::set_data`] 同口径：尊重 `reapply-defaults`（此前硬编码 false）。
        self.apply_defaults(self.reapply_defaults);
    }

    /// 收集当前所有节点的展开状态（按 key 索引）
    fn collect_expanded_states(&self) -> HashMap<String, bool> {
        let mut states = HashMap::new();
        Self::collect_expanded_states_from_nodes(&self.roots, &mut states);
        states
    }

    fn collect_expanded_states_from_nodes(nodes: &[InternalTreeNode], states: &mut HashMap<String, bool>) {
        for node in nodes {
            // 0.1.16：不能只收集 `has_children()` 的节点。异步加载场景（如点击连接节点
            // 后再回填库列表）下，`expanded-keys` 命中时该节点尚无子项；若此处跳过，
            // 数据回填后新子项虽存在，节点却回到折叠态，表现为「展开意图被吞」。
            states.insert(node.data.key(), node.expanded);
            Self::collect_expanded_states_from_nodes(&node.children, states);
        }
    }

    /// 恢复展开状态（按 key 匹配）
    fn restore_expanded_states(&mut self, old_states: &HashMap<String, bool>) {
        self.row_proxy_cache.replace(None);
        Self::restore_expanded_states_to_nodes(&mut self.roots, old_states);
    }

    fn restore_expanded_states_to_nodes(nodes: &mut [InternalTreeNode], old_states: &HashMap<String, bool>) {
        for node in nodes.iter_mut() {
            if let Some(&expanded) = old_states.get(&node.data.key()) {
                node.expanded = expanded;
            }
            Self::restore_expanded_states_to_nodes(&mut node.children, old_states);
        }
    }

    /// 设置节点点击回调
    ///
    /// 回调签名为 FnMut(String, ItemValue&lt;Value&gt;)
    /// - key: 被点击节点的唯一标识
    /// - value: 节点的数据值（包装为 ItemValue 枚举）
    pub fn set_click_callback<F>(&mut self, callback: F)
    where
        F: FnMut(String, ItemValue<Value>) + Send + 'static,
    {
        self.click_callback = Some(Box::new(callback));
    }

    /// 设置行高度
    pub fn set_row_height(&mut self, height: f32) {
        self.row_height = height;
    }

    /// 设置缩进宽度
    pub fn set_indent_width(&mut self, width: f32) {
        self.indent_width = width;
    }

    /// 设置选择模式
    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        self.selection_mode = mode;
    }

    /// 设置节点布局模板（从 UI 文件的 TreeItemLayout 解析而来）
    pub fn set_item_layout_template(&mut self, template: Component) {
        // 行模板显式声明 height 时，以其为准同步 row_height。模板路径的渲染按 `get_attr_px(template, "height")`
        // 排布每一行，而命中测试(get_clicked_node_info / is_click_on_checkbox / handle_mouse_move 的行号折算)
        // 全用 self.row_height。若二者不一致（如模板 36px、默认 row_height 30），行号随深度累积偏移，
        // 表现为点击“串”到相邻行。以模板高度为单一行距真源，渲染与命中即对齐。
        if let Some(h) = self.get_attr_px(&template, "height") {
            self.row_height = h;
        }
        self.item_layout_template = Some(template);
    }

    // ========== 搜索过滤 ==========

    /// 设置是否可搜索（对应 DSL `searchable` 属性，构造时已解析；亦可在运行时切换）。
    /// 关闭时立即清除过滤效果（显示全部节点）。
    pub fn set_searchable(&mut self, searchable: bool) {
        if self.searchable == searchable {
            return;
        }
        self.searchable = searchable;
        self.rebuild_filter();
    }

    /// 设置搜索关键词并重建过滤集（大小写不敏感的子串匹配）。
    /// 空字符串表示清除过滤。
    ///
    /// 关键词非空时**自动打开** `searchable`（等价于 DSL 写了 `searchable: true`）。
    /// 此前关键词落不进开关，写 `filter-text`/调本函数却「框能打字、树一动不动」只能靠读源码猜；
    /// 需要彻底关掉过滤请显式 `set_searchable(false)`（它会清空可见集但不丢关键词）。
    ///
    /// 典型接入（命令式，DSL 侧请直接用 `filter-text:` 属性）：配合一个搜索 Input，
    /// 在其 `@input` 回调中调用
    /// `WidgetFactory::with_tree_by_id("tree_id", |tree| tree.set_search_keyword(&text))`；
    /// ⚠ 若 Input 开了 `clearable`，点 × **只派发 `@clear`、不发 `@input`**，必须另绑 `@clear`
    /// 到同一回调，否则点 × 后树会停在过滤态。
    pub fn set_search_keyword(&mut self, keyword: &str) {
        // 关键词本身就是「要搜」的意图：顺带把开关打开；但不能因「关键词没变」而早退——
        // 否则 searchable 已打开而 filter_visible 还是空集（全部行被隐藏）。
        let enabling = !keyword.is_empty() && !self.searchable;
        if enabling {
            self.searchable = true;
        }
        if self.search_keyword == keyword && !enabling {
            return;
        }
        self.search_keyword = keyword.to_string();
        self.rebuild_filter();
        // 可见集变化，回到顶部避免旧滚动偏移落在新的短列表之外。
        self.scroll_offset = 0.0;
        self.hovered_row_index = None;
    }

    /// 读取当前搜索关键词。
    pub fn search_keyword(&self) -> &str {
        &self.search_keyword
    }

    /// 设置匹配判据是否包含 `key()`（DSL `search-match-key`）并当场重建过滤集。
    pub fn set_search_match_key(&mut self, enabled: bool) {
        if self.search_match_key == enabled {
            return;
        }
        self.search_match_key = enabled;
        self.rebuild_filter();
    }

    /// 过滤后的**可见行数**（折叠分支与过滤隐藏行都不计）。
    ///
    /// 公开这一读数，业务才报得出「无匹配」而不必自己重抄一份匹配判据（重抄必与
    /// `Tree::rebuild_filter` 迟早分叉）。过滤未生效时等于全部可见节点数。
    pub fn visible_row_count(&self) -> usize {
        self.visible_count()
    }

    /// 当前是否处于搜索过滤生效态：启用了 `searchable` 且关键词非空。
    fn filter_active(&self) -> bool {
        self.searchable && !self.search_keyword.is_empty()
    }

    /// 依据当前关键词重建 `filter_visible` / `filter_expand` 集合。
    /// 非过滤态直接清空两者（遍历时按“全部可见”处理）。
    fn rebuild_filter(&mut self) {
        self.row_proxy_cache.replace(None);
        self.filter_visible.clear();
        self.filter_expand.clear();
        if !self.filter_active() {
            return;
        }
        let needle = self.search_keyword.to_lowercase();
        // 深度优先：返回该子树（含自身）是否存在匹配；沿途登记可见与强制展开路径。
        // 额外把 `search_fields` 声明的字段纳入匹配（空表⇒只看 display_value+key）。
        // `match_key == false` 时 key() 不参与（数字内部 id 不再被纯数字关键词误命中）。
        fn walk(
            node: &InternalTreeNode,
            path: &mut Vec<usize>,
            needle: &str,
            search_fields: &[String],
            match_key: bool,
            visible: &mut HashSet<Vec<usize>>,
            expand: &mut HashSet<Vec<usize>>,
        ) -> bool {
            let mut self_match = node.data.display_value().to_lowercase().contains(needle)
                || (match_key && node.data.key().to_lowercase().contains(needle));
            if !search_fields.is_empty() {
                self_match |= search_fields.iter().any(|f| {
                    node.data
                        .get_value(f)
                        .is_some_and(|v| v.to_lowercase().contains(needle))
                });
            }
            let mut descendant_match = false;
            for (i, child) in node.children.iter().enumerate() {
                path.push(i);
                if walk(child, path, needle, search_fields, match_key, visible, expand) {
                    descendant_match = true;
                }
                path.pop();
            }
            if self_match || descendant_match {
                // 自身或子树含匹配 → 该节点可见
                visible.insert(path.clone());
            }
            if descendant_match {
                // 子树含匹配 → 需展开本节点以露出匹配后代
                expand.insert(path.clone());
            }
            self_match || descendant_match
        }
        for (i, root) in self.roots.iter().enumerate() {
            let mut path = vec![i];
            walk(root, &mut path, &needle, &self.search_fields, self.search_match_key, &mut self.filter_visible, &mut self.filter_expand);
        }
    }

    /// 给定路径的节点在当前状态下是否可见（非过滤态恒为 true）。
    #[inline]
    fn is_path_visible(&self, path: &[usize]) -> bool {
        if !self.filter_active() {
            return true;
        }
        self.filter_visible.contains(path)
    }

    /// 给定节点在当前状态下的有效展开态：用户展开，或过滤强制展开祖先。
    #[inline]
    fn is_effectively_expanded(&self, node: &InternalTreeNode, path: &[usize]) -> bool {
        node.expanded || (self.filter_active() && self.filter_expand.contains(path))
    }

    // ========== 节点查询 ==========

    /// 获取当前选中节点的路径
    pub fn get_selected_path(&self) -> Option<&[usize]> {
        self.selected_path.as_deref()
    }

    /// 获取选中节点的 key
    pub fn get_selected_key(&self) -> Option<String> {
        self.selected_path.as_ref().and_then(|path| {
            self.find_node_by_path(path).map(|node| node.data.key())
        })
    }

    /// 获取选中节点的 display_value
    pub fn get_selected_display_value(&self) -> Option<String> {
        self.selected_path.as_ref().and_then(|path| {
            self.find_node_by_path(path).map(|node| node.data.display_value())
        })
    }

    /// 获取所有勾选的节点 key 列表
    pub fn get_checked_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        Self::collect_checked_keys(&self.roots, &mut keys);
        keys
    }

    fn collect_checked_keys(nodes: &[InternalTreeNode], keys: &mut Vec<String>) {
        for node in nodes {
            if node.checked {
                keys.push(node.data.key());
            }
            Self::collect_checked_keys(&node.children, keys);
        }
    }

    /// 设置指定路径节点的勾选状态
    pub fn set_checked(&mut self, path: &[usize], checked: bool) {
        if let Some(node) = self.find_node_by_path_mut(path) {
            node.checked = checked;
        }
    }

    /// 设置勾选状态并同步祖先节点的 checked/indeterminate
    /// （供 View 侧初始化勾选状态使用；纯 set_checked 不会刷新父节点半选样式）
    pub fn set_checked_synced(&mut self, path: &[usize], checked: bool) {
        self.set_checked(path, checked);
        Self::propagate_up(&mut self.roots, path);
    }

    /// 向上传播复选框状态：从被点击节点的父节点开始，逐级更新 checked/indeterminate
    fn propagate_up(roots: &mut [InternalTreeNode], path: &[usize]) {
        // path 如 [0, 2, 1] 表示 roots[0].children[2].children[1]
        // 需要从 roots[0] 开始，逐级更新
        if path.is_empty() {
            return;
        }
        // 从第一级开始逐级更新
        // path[0..1] → roots[path[0]]
        // path[0..2] → roots[path[0]].children[path[1]]
        // ...
        // 每一级都需要根据子节点状态更新
        for len in (1..=path.len()).rev() {
            let sub_path = &path[..len];
            if let Some(node) = Self::find_node_by_path_in_slice(roots, sub_path) {
                InternalTreeNode::update_from_children(node);
            }
        }
    }

    /// 在节点切片中按路径查找可变引用（辅助方法）
    fn find_node_by_path_in_slice<'a>(nodes: &'a mut [InternalTreeNode], path: &[usize]) -> Option<&'a mut InternalTreeNode> {
        if path.is_empty() {
            return None;
        }
        let first = path[0];
        let node = nodes.get_mut(first)?;
        if path.len() == 1 {
            Some(node)
        } else {
            node.find_by_path_mut(&path[1..])
        }
    }

    /// 获取选中节点数据的 clone（作为 Box&lt;dyn Any&gt;）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.selected_path.as_ref().and_then(|path| {
            self.find_node_by_path(path).map(|node| node.data.clone_any())
        })
    }

    /// 根据路径查找内部节点（不可变）
    fn find_node_by_path(&self, path: &[usize]) -> Option<&InternalTreeNode> {
        if path.is_empty() {
            return None;
        }
        let root_idx = path[0];
        self.roots.get(root_idx)?.find_by_path(&path[1..])
    }

    /// 根据路径查找内部节点（可变）
    fn find_node_by_path_mut(&mut self, path: &[usize]) -> Option<&mut InternalTreeNode> {
        self.row_proxy_cache.replace(None);
        if path.is_empty() {
            return None;
        }
        let root_idx = path[0];
        self.roots.get_mut(root_idx)?.find_by_path_mut(&path[1..])
    }

    /// 根据扁平行索引获取 (path, node_data_key, node_data_display)
    fn get_node_at_row_index(&self, target: usize) -> Option<(Vec<usize>, String, String)> {
        let rows = self.row_proxy_with_paths();
        let path = rows.1.get(rows.0.view_to_source(target)?)?.clone();
        let node = self.find_node_by_path(&path)?;
        Some((path, node.data.key(), node.data.display_value()))
    }

    /// 源行号采用全树 DFS 顺序；展开/过滤只改变代理，路径状态不随可见行号漂移。
    pub fn row_proxy(&self) -> crate::component::virtual_view::RowProxy { self.row_proxy_with_paths().0.clone() }

    fn row_proxy_with_paths(&self) -> Arc<(crate::component::virtual_view::RowProxy, Vec<Vec<usize>>)> {
        if let Some(rows) = self.row_proxy_cache.borrow().as_ref() { return rows.clone(); }
        fn walk(tree: &Tree, nodes: &[InternalTreeNode], path: &mut Vec<usize>, parent_visible: bool,
                paths: &mut Vec<Vec<usize>>, order: &mut Vec<usize>) {
            for (i, node) in nodes.iter().enumerate() {
                path.push(i);
                let source = paths.len();
                paths.push(path.clone());
                let visible = parent_visible && tree.is_path_visible(path);
                if visible { order.push(source); }
                walk(tree, &node.children, path, visible && tree.is_effectively_expanded(node, path), paths, order);
                path.pop();
            }
        }
        let (mut paths, mut order) = (Vec::new(), Vec::new());
        walk(self, &self.roots, &mut Vec::new(), true, &mut paths, &mut order);
        let rows = Arc::new((crate::component::virtual_view::RowProxy::filtered(order, paths.len()), paths));
        self.row_proxy_cache.replace(Some(rows.clone()));
        rows
    }

    // ==========  同源行重排（根层） ==========

    /// 收集「根节点」在可见行序列中的起始行号：返回 `[(根索引, 起始行)]`。
    /// 遍历口径与 `collect_in_node` 完全一致（含过滤隐藏与强制展开），保证行号可对账。
    fn collect_root_rows(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut current = 0usize;
        for (i, root) in self.roots.iter().enumerate() {
            self.collect_root_row_in(root, &mut current, &mut vec![i], &mut out);
        }
        out
    }

    fn collect_root_row_in(&self, node: &InternalTreeNode, current: &mut usize, path_acc: &mut Vec<usize>, out: &mut Vec<(usize, usize)>) {
        if !self.is_path_visible(path_acc) {
            return;
        }
        if path_acc.len() == 1 {
            out.push((path_acc[0], *current));
        }
        *current += 1;
        if self.is_effectively_expanded(node, path_acc) {
            for (i, child) in node.children.iter().enumerate() {
                path_acc.push(i);
                self.collect_root_row_in(child, current, path_acc, out);
                path_acc.pop();
            }
        }
    }

    /// 把**可见行索引**折算为根层插入位（「插在第几个根节点之前」，`roots.len()` 表示末尾）。
    /// 行落在某根节点的子树内部时，插入位为该根之后的下一个根——等价于插在该根子树之后。
    fn root_insert_index_at_row(&self, row: usize) -> Option<usize> {
        let rows = self.collect_root_rows();
        if rows.is_empty() {
            return None;
        }
        for (idx, start) in &rows {
            if *start >= row {
                return Some(*idx);
            }
        }
        Some(self.roots.len())
    }

    ///  把第 `from` 个**根节点**（连同其整棵子树）移到根层插入位 `insert`（**移除前**语义）之间，
    /// 返回移动后的新根索引。
    ///
    /// 只重排 `roots`，子树节点随父整体位移，故选中路径只需按首级索引映射位移；
    /// 悬停行索引在换序后不再对应原来的行，置空。越界或位置未变返回 `None`。
    pub fn reorder_root(&mut self, from: usize, insert: usize) -> Option<usize> {
        if from >= self.roots.len() {
            return None;
        }
        let to = if insert > from { insert - 1 } else { insert };
        if to >= self.roots.len() || to == from {
            return None;
        }
        self.row_proxy_cache.replace(None);
        let node = self.roots.remove(from);
        self.roots.insert(to, node);
        if let Some(path) = self.selected_path.as_mut()
            && let Some(root_idx) = path.first_mut() {
                *root_idx = dnd_mapped_index(*root_idx, from, to);
            }
        self.hovered_row_index = None;
        Some(to)
    }

    // ==========  后续增强（T3）：嵌套落点解析 + 防成环 + 跨父级搬运 ==========

    /// 依据光标 y 在命中行的纵向三分区判定放置模式（行顶 `row_top`、行高 `row_height`）。
    fn drop_mode_in_row(&self, y: f32, row_top: f32) -> TreeDropMode {
        let frac = if self.row_height > 0.0 {
            ((y - row_top) / self.row_height).clamp(0.0, 0.999)
        } else {
            0.5
        };
        if frac < 1.0 / 3.0 {
            TreeDropMode::Before
        } else if frac > 2.0 / 3.0 {
            TreeDropMode::After
        } else {
            TreeDropMode::Into
        }
    }

    /// 光标 `y` 命中的**可见行号**：行高无效、落在表体上方、或越过末行（尾部空白区）返回 `None`。
    fn drop_row_at(&self, y: f32) -> Option<usize> {
        if self.row_height <= 0.0 {
            return None;
        }
        let rel = y - self.y + self.scroll_offset;
        if rel < 0.0 {
            return None;
        }
        let row = (rel / self.row_height).floor() as usize;
        if row >= self.visible_count() {
            return None;
        }
        Some(row)
    }

    ///  **落点路径解析**：把窗口坐标 `(x, y)` 折算为命中的目标节点路径 + 三分区放置模式。
    /// 光标落在表体之外、无有效行高、或越过末行（尾部空白区）返回 `None`（由调用方回退到根层重排）。
    pub fn resolve_drop_target(&self, x: f32, y: f32) -> Option<(Vec<usize>, TreeDropMode)> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        let row = self.drop_row_at(y)?;
        let (path, _, _) = self.get_node_at_row_index(row)?;
        let row_top = self.y + row as f32 * self.row_height - self.scroll_offset;
        Some((path, self.drop_mode_in_row(y, row_top)))
    }

    ///  **防成环判定**：`target` 是否为 `src` 自身或其后代（`src` 是 `target` 的前缀）。
    /// 把一个节点放入自身或其子孙下会形成环，非法。
    pub fn is_within_subtree(target: &[usize], src: &[usize]) -> bool {
        !src.is_empty()
            && target.len() >= src.len()
            && target[..src.len()] == src[..]
    }

    ///  校验一次树内移动是否合法：排除空路径、排除放入自身/子孙（成环），
    /// 并排除 Before/After 紧邻自身（同一行、原地无意义移动）。
    pub fn drag_move_valid(&self, src: &[usize], target: &[usize], mode: TreeDropMode) -> bool {
        if src.is_empty() || target.is_empty() {
            return false;
        }
        if Self::is_within_subtree(target, src) {
            return false;
        }
        if mode != TreeDropMode::Into && src == target {
            return false;
        }
        true
    }

    ///  **跨父级/嵌套搬运原语**：把 `src` 节点（连同整棵子树）移动到 `target` 处——
    /// `Into` 追加为 `target` 的末子并展开，`Before`/`After` 插入为 `target` 的同级前/后。
    ///
    /// 取出 `src` 会使其父节点列表中 `src` 之后的同级索引前移一位，故先把 `target` 路径按该
    /// **唯一受影响层级**校正（`target` 经 `src` 的父列表寻址且其该级索引 > `src` 索引时减一），
    /// 再执行插入。含 [`drag_move_valid`](Tree::drag_move_valid) 防成环校验；非法或路径越界返回 false。
    pub fn move_node(&mut self, src: &[usize], target: &[usize], mode: TreeDropMode) -> bool {
        if !self.drag_move_valid(src, target, mode) {
            return false;
        }
        // 先按「src 移除前」的原始 target 路径校正到「移除后」坐标（仅 src 父列表那一层会变）。
        let src_parent_len = src.len() - 1;
        let src_index = src[src_parent_len];
        let mut adjusted = target.to_vec();
        if adjusted.len() > src_parent_len
            && adjusted[..src_parent_len] == src[..src_parent_len]
            && adjusted[src_parent_len] > src_index
        {
            adjusted[src_parent_len] -= 1;
        }
        // 摘出 src 节点（连同子树）。
        let node = if src_parent_len == 0 {
            if src_index >= self.roots.len() {
                return false;
            }
            self.row_proxy_cache.replace(None);
            self.roots.remove(src_index)
        } else {
            match self.find_node_by_path_mut(&src[..src_parent_len]) {
                Some(p) => {
                    if src_index >= p.children.len() {
                        return false;
                    }
                    p.children.remove(src_index)
                }
                None => return false,
            }
        };
        // 依据放置模式插入。
        let ok = match mode {
            TreeDropMode::Into => match self.find_node_by_path_mut(&adjusted) {
                Some(tn) => {
                    tn.children.push(node);
                    tn.expanded = true;
                    true
                }
                None => false,
            },
            TreeDropMode::Before | TreeDropMode::After => {
                let t_parent_len = adjusted.len() - 1;
                let t_index = adjusted[t_parent_len];
                let pos = if mode == TreeDropMode::Before { t_index } else { t_index + 1 };
                if t_parent_len == 0 {
                    if pos > self.roots.len() {
                        false
                    } else {
                        self.roots.insert(pos, node);
                        true
                    }
                } else {
                    match self.find_node_by_path_mut(&adjusted[..t_parent_len]) {
                        Some(p) => {
                            if pos > p.children.len() {
                                false
                            } else {
                                p.children.insert(pos, node);
                                true
                            }
                        }
                        None => false,
                    }
                }
            }
        };
        if ok {
            // 搬运后行序整体变化，悬停行索引不再对应原行；选中若落在被搬子树内则清空。
            self.hovered_row_index = None;
            if let Some(sel) = self.selected_path.clone()
                && Self::is_within_subtree(&sel, src) {
                    self.selected_path = None;
                }
        }
        ok
    }

    // ========== 展开/折叠 ==========

    /// 切换指定路径节点的展开/折叠状态
    pub fn toggle_node(&mut self, path: &[usize]) {
        if let Some(node) = self.find_node_by_path_mut(path) {
            node.expanded = !node.expanded;
        }
    }

    /// 展开指定路径的节点
    pub fn expand_node(&mut self, path: &[usize]) {
        if let Some(node) = self.find_node_by_path_mut(path) {
            node.expanded = true;
        }
    }

    /// 折叠指定路径的节点
    pub fn collapse_node(&mut self, path: &[usize]) {
        if let Some(node) = self.find_node_by_path_mut(path) {
            node.expanded = false;
        }
    }

    /// 展开所有节点
    pub fn expand_all(&mut self) {
        self.row_proxy_cache.replace(None);
        fn expand_recursive(node: &mut InternalTreeNode) {
            node.expanded = true;
            for child in &mut node.children {
                expand_recursive(child);
            }
        }
        self.row_proxy_cache.replace(None);
        for root in &mut self.roots {
            expand_recursive(root);
        }
    }

    /// 折叠所有节点
    pub fn collapse_all(&mut self) {
        self.row_proxy_cache.replace(None);
        fn collapse_recursive(node: &mut InternalTreeNode) {
            node.expanded = false;
            for child in &mut node.children {
                collapse_recursive(child);
            }
        }
        self.row_proxy_cache.replace(None);
        for root in &mut self.roots {
            collapse_recursive(root);
        }
    }

    /// 收集当前所有展开节点的路径（供窗口 resize/reload 整树重建后恢复展开态）。
    /// 路径以每层子节点索引表示，与数据顺序绑定；重建后数据不变时路径仍然有效。
    pub fn collect_expanded_paths(&self) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        let mut path: Vec<usize> = Vec::new();
        Self::collect_expanded_in(&self.roots, &mut path, &mut out);
        out
    }

    fn collect_expanded_in(nodes: &[InternalTreeNode], path: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        for (i, node) in nodes.iter().enumerate() {
            path.push(i);
            if node.expanded {
                out.push(path.clone());
            }
            Self::collect_expanded_in(&node.children, path, out);
            path.pop();
        }
    }

    /// 恢复展开态：对每个路径调用 expand_node（数据重建后默认全折叠，需重新展开）。
    /// 路径在当前树中不存在时由 expand_node 静默跳过。
    pub fn restore_expanded_paths(&mut self, paths: &[Vec<usize>]) {
        // 必须先全折叠再按快照展开：`default-expand-all` 已在数据到达时把整棵树铺开，
        // 靠「只补展开」无法表达「用户当时是折叠的」，重建后会把用户折叠过的分支又弹开。
        // 快照本身记录的就是全部 expanded 节点的路径，先折叠再展开结果与快照严格一致。
        self.collapse_all();
        for path in paths {
            self.expand_node(path);
        }
        // 已有用户态快照接管：后续数据刷新不再重放 DSL 默认值覆盖它
        self.defaults_applied = true;
    }

    /// 恢复选中路径（数据重建后调用）：仅当路径在当前树中确实存在时才设置，避免残留越界路径。
    pub fn restore_selected_path(&mut self, path: &Option<Vec<usize>>) {
        if let Some(p) = path
            && self.find_node_by_path(p).is_some() {
                self.selected_path = Some(p.clone());
            }
    }

    // ========== 默认展开 / 默认选中 / 默认勾选 ==========

    /// 解析索引路径：`"1/0"` → `[1, 0]`。任一层不是数字则整条作废——
    /// 属性写错的代价只是默认值没生效，不影响其它属性也不 panic。
    pub fn parse_path(spec: &str) -> Option<Vec<usize>> {
        let mut path = Vec::new();
        for seg in spec.split('/') {
            let seg = seg.trim();
            if seg.is_empty() {
                continue;
            }
            path.push(seg.parse::<usize>().ok()?);
        }
        if path.is_empty() { None } else { Some(path) }
    }

    /// 解析路径列表（`default-expanded`）：`"0,1/0"` → `[[0], [1, 0]]`，非法片段单独丢弃。
    pub fn parse_path_list(spec: &str) -> Vec<Vec<usize>> {
        spec.split(',').filter_map(Self::parse_path).collect()
    }

    /// 解析 key 列表（`default-checked`）：`"k1, k2"` → `["k1", "k2"]`。
    pub fn parse_key_list(spec: &str) -> Vec<String> {
        spec.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// 按 `#[key]` 查节点路径（先序第一个命中）；key 不唯一时只认第一个。
    pub fn find_path_by_key(&self, key: &str) -> Option<Vec<usize>> {
        let mut path = Vec::new();
        Self::find_path_by_key_in(&self.roots, key, &mut path)
    }

    fn find_path_by_key_in(nodes: &[InternalTreeNode], key: &str, path: &mut Vec<usize>) -> Option<Vec<usize>> {
        for (i, node) in nodes.iter().enumerate() {
            path.push(i);
            if node.data.key() == key {
                let found = path.clone();
                path.pop();
                return Some(found);
            }
            if let Some(found) = Self::find_path_by_key_in(&node.children, key, path) {
                path.pop();
                return Some(found);
            }
            path.pop();
        }
        None
    }

    /// 展开到第 `level` 层：第 N 层节点可见 = 展开深度 1..N-1 的父节点（根为第 1 层）。
    fn expand_to_level(&mut self, level: usize) {
        fn rec(node: &mut InternalTreeNode, depth: usize, level: usize) {
            if depth < level && !node.children.is_empty() {
                node.expanded = true;
            }
            for child in &mut node.children {
                rec(child, depth + 1, level);
            }
        }
        self.row_proxy_cache.replace(None);
        for root in &mut self.roots {
            rec(root, 1, level);
        }
    }

    /// 按节点 key 展开其所有祖先与目标节点本身（`expanded-keys` 语义：展开该 key 以露出其子级）。
    pub fn expand_by_key(&mut self, key: &str) -> bool {
        fn rec(nodes: &mut [InternalTreeNode], path: &mut Vec<usize>, target: &str) -> Option<Vec<usize>> {
            for (i, node) in nodes.iter_mut().enumerate() {
                path.push(i);
                if node.data.key() == target {
                    let found = path.clone();
                    path.pop();
                    return Some(found);
                }
                if let Some(found) = rec(&mut node.children, path, target) {
                    return Some(found);
                }
                path.pop();
            }
            None
        }
        let mut path = Vec::new();
        let Some(found) = rec(&mut self.roots, &mut path, key) else {
            return false;
        };
        self.row_proxy_cache.replace(None);
        for depth in 0..found.len() {
            self.expand_node(&found[..=depth]);
        }
        true
    }

    /// 默认展开：`default-expand-all` 优先，否则叠加 `default-expanded` 路径与 `default-expand-level`。
    fn apply_default_expansion(&mut self) {
        if self.default_expand_all {
            self.expand_all();
            return;
        }
        let paths = self.default_expanded_paths.clone();
        for path in &paths {
            self.expand_node(path);
        }
        if self.default_expand_level > 1 {
            self.expand_to_level(self.default_expand_level);
        }
    }

    /// 默认选中：`default-selected` 先当 `#[key]`、再当索引路径解析；命中后展开其祖先链，
    /// 否则会出现「选中了却看不见」（路径埋在折叠的父节点里）。
    fn apply_default_selection(&mut self) {
        let Some(sel) = self.default_selected.clone() else { return };
        let Some(path) = self.resolve_selector(&sel) else { return };
        for depth in 1..path.len() {
            self.expand_node(&path[..depth]);
        }
        self.selected_path = Some(path);
    }

    /// 默认勾选：按 key 定位并联动子孙/祖先（`set_checked_synced`），与手点复选框结果一致。
    ///
    /// `force = true`（运行期重放 / `reapply-defaults` 的数据重建）先**清空全部勾选**
    /// 再按 spec 逐个勾上——语义是「勾选集合以声明的 spec 为准」：
    /// `default-checked` 是可绑定属性，绑定重放会在每次回调收尾整表重推，若无条件重置
    /// 会把用户手点的勾选冲掉，故同值（spec 未变）在 `set_attr` 入口短路；
    /// spec 变了（换用户 / 重新加载回读）就整体重置，杜绝「上一次的勾选残留」。
    /// `force = false`（数据首到）数据本身就是全新未勾的，直接按 spec 勾即可。
    fn apply_default_checks(&mut self, force: bool) {
        if !self.checkable {
            return;
        }
        if force {
            Self::clear_checked_in(&mut self.roots);
        }
        let keys = self.default_checked_keys.clone();
        for key in &keys {
            if let Some(path) = self.find_path_by_key(key) {
                // 与手点复选框逐字同语义：置勾 + 向下传播（容器 key = 全选其子树）+ 向上同步祖先。
                // 不能用 set_checked_synced：它不下钻，随后的 propagate_up 按「子全勾才勾父」
                // 会当场撤销容器自身的勾选（勾 B ⇒ B1 未勾 ⇒ B 被判回未勾）。
                if let Some(node) = self.find_node_by_path_mut(&path) {
                    node.checked = true;
                    node.indeterminate = false;
                    InternalTreeNode::propagate_down(node, true);
                }
                Self::propagate_up(&mut self.roots, &path);
            }
        }
    }

    /// 递归清空一棵子树内所有节点的勾选 / 半选态。
    fn clear_checked_in(nodes: &mut [InternalTreeNode]) {
        for node in nodes.iter_mut() {
            node.checked = false;
            node.indeterminate = false;
            Self::clear_checked_in(&mut node.children);
        }
    }

    /// 清空全部勾选（含父节点半选），不动展开/选中等其它状态。
    /// 供 View 侧做「丢弃未保存勾选、回到初始态」的命令式重置（配合 `set_default_checked` 重放）。
    pub fn clear_checked(&mut self) {
        Self::clear_checked_in(&mut self.roots);
    }

    /// 把默认值应用到当前数据上。
    ///
    /// `force = false`：仅在数据首次到达时应用一次——之后应用侧刷新 `data` 绑定不会把
    /// 用户手动折叠/切换的展开与选中态冲掉；`force = true`：运行期改这些属性时立即重放。
    fn apply_defaults(&mut self, force: bool) {
        if self.roots.is_empty() || (self.defaults_applied && !force) {
            return;
        }
        self.defaults_applied = true;
        self.apply_default_expansion();
        self.apply_default_selection();
        self.apply_default_checks(force);
    }

    /// `default-selected` 取值解析：先按 key，未命中且能解析成索引路径且节点存在时按路径。
    fn resolve_selector(&self, spec: &str) -> Option<Vec<usize>> {
        self.find_path_by_key(spec).or_else(|| {
            Self::parse_path(spec).filter(|p| self.find_node_by_path(p).is_some())
        })
    }

    /// 运行时切换复选框显隐：打开时补做默认勾选；关掉时节点自身 checked 态保留，
    /// 重新打开仍然在（不静默清掉用户已勾选的内容）。
    pub fn set_checkable(&mut self, checkable: bool) {
        if self.checkable == checkable {
            return;
        }
        self.checkable = checkable;
        if checkable {
            self.apply_default_checks(false);
        }
    }

    /// 运行时设默认展开全部，并当场重放（无需重建组件）。
    pub fn set_default_expand_all(&mut self, expand_all: bool) {
        self.default_expand_all = expand_all;
        self.apply_defaults(true);
    }

    /// 运行时设默认展开层级（根层为第 1 层）并当场重放。
    pub fn set_default_expand_level(&mut self, level: usize) {
        self.default_expand_level = level;
        self.apply_defaults(true);
    }

    /// 运行时设默认展开的索引路径（`"0,1/0"`）并当场重放。
    pub fn set_default_expanded(&mut self, spec: &str) {
        self.default_expanded_paths = Tree::parse_path_list(spec);
        self.apply_defaults(true);
    }

    /// 运行时设默认选中节点（`#[key]` 或索引路径）并当场重放。
    pub fn set_default_selected(&mut self, spec: &str) {
        let spec = spec.trim();
        self.default_selected = if spec.is_empty() { None } else { Some(spec.to_string()) };
        self.apply_defaults(true);
    }

    /// 运行时设默认勾选的 key（`"k1,k2"`，需 `checkable`）并当场重放。
    ///
    /// 命令式入口**总是**执行（调用方明确要重放）；`last_checked_spec` 只供
    /// `set_attr("default-checked")` 的绑定重放做同值短路——绑定重放每次回调收尾
    /// 都会整表重推，无差别 force 重置会把用户手点的勾选冲掉（见 `apply_default_checks`）。
    pub fn set_default_checked(&mut self, spec: &str) {
        self.last_checked_spec = Some(spec.to_string());
        self.default_checked_keys = Tree::parse_key_list(spec);
        self.apply_defaults(true);
    }

    /// 设置参与搜索匹配的额外字段名列表（`"name,org_code"`）并当场重建过滤集。
    /// 空串 ⇒ 退回「只看 display_value + key」的旧口径。
    pub fn set_search_fields(&mut self, spec: &str) {
        self.search_fields = Tree::parse_key_list(spec);
        self.rebuild_filter();
    }

    // ========== 可见行计算 ==========

    /// 获取可见节点总数量（过滤生效时仅计可见分支，与渲染/行映射保持一致）
    fn visible_count(&self) -> usize { self.row_proxy_with_paths().0.view_count() }

    /// 过滤态下递归累加可见节点数（跳过不可见节点，按有效展开下钻）
    fn count_visible_in(&self, nodes: &[InternalTreeNode], path: &mut Vec<usize>, count: &mut usize) {
        for (i, node) in nodes.iter().enumerate() {
            path.push(i);
            if self.is_path_visible(path) {
                *count += 1;
                if self.is_effectively_expanded(node, path) {
                    self.count_visible_in(&node.children, path, count);
                }
            }
            path.pop();
        }
    }

    /// 以 `node` 为根的子树占用的**可见行数**（含自身）：折叠的子树不计，过滤隐藏的后代不计。
    ///
    /// 口径必须与渲染递归、[`Tree::visible_count`] 严格一致——它是「整棵子树一次跳过」的步长，
    /// 数错一行就会表现为跳过头之后行背景与命中错位（比少画一行更难复现）。
    /// 非过滤态直接用节点自带的递归计数（该档 `is_effectively_expanded` 退化为 `node.expanded`）；
    /// 过滤态复用 [`Tree::count_visible_in`]，它自己在进入的每个节点上 push/pop 子索引，
    /// 故这里可以直接借用调用方的 `path_acc`（此刻它就是 `node` 的真实路径）而不另建副本。
    fn subtree_visible_count(&self, node: &InternalTreeNode, path_acc: &mut Vec<usize>) -> usize {
        if !self.filter_active() {
            return node.visible_count();
        }
        if !self.is_path_visible(path_acc) {
            return 0;
        }
        let mut count = 1usize;
        if self.is_effectively_expanded(node, path_acc) {
            self.count_visible_in(&node.children, path_acc, &mut count);
        }
        count
    }

    /// 本帧**真正要下钻的行下标区间**：向 [`virtual_view`](crate::component::virtual_view)
    /// 基座要，与 List 的 `visible_row_range`同一个出口，不再自写视口浮点判据。
    ///
    /// 树不需要「第二套按深度裁剪」的算式：可见行本来就是**深度优先展平后的一维序列**
    /// （折叠节点与其子树、过滤隐藏节点都不进序列，故 `count` 取 [`Tree::visible_count`]），
    /// 剩下的「滚动偏移 → 该渲染哪几行」与一维列表完全同形 ⇒ 直接复用一维列表基座
    /// 的硬约束（禁止三家各写一份裁剪循环）。
    ///
    /// `pitch` 由调用方传入而不读 `self.row_height`：模板行的步进取自模板 `height`
    /// （[`Tree::set_item_layout_template`] 已把它同步进 `row_height`，正常路径二者相等），
    /// 传**实际推进 `y_offset` 的那个值**才能保证区间与行位置同源。
    ///
    /// 缓冲 1 行：兜住视口顶那半行的箭头/复选框，以及惯性滚动过冲；多出的行落在
    /// `push_clip` 之外，逐像素不可见 ⇒ 观感不变，省掉的是深滚时逐行下钻计数的线性代价。
    fn visible_row_range(&self, count: usize, pitch: f32) -> VisibleRange {
        visible_range(&RowWindow::new(count, pitch, self.height, self.scroll_offset).with_overscan(1))
    }

    /// 虚拟化**结构读数**：「五千叶全展开、本帧只下钻几行」= [`VirtualStats::walked`]。
    /// 存在理由与口径约束见 [`VirtualStats`]（硬约束在消费侧同样生效：外部不得自估可视行数）。
    ///
    /// `count` 走 `Tree::visible_count`（折叠的子树与过滤隐藏的节点都不进序列，与绘制同源），
    /// 每帧数一次是线性代价 ⇒ 本函数属于**探针口**（滚动/渲染热路径请沿用渲染自己算好的那份），
    /// 不要把它的返回值存成每帧都刷的状态。`pitch` 取 [`Tree::row_height`]：DSL 写了行模板高度时，
    /// [`Tree::set_item_layout_template`] 已把它同步进该字段（正常路径二者相等），故与模板渲染臂
    /// 同源；模板高度被运行期改写的极端情形下，读数会偏保守（多算/少算 1 行），不影响绘制。
    /// 只读，不改任何状态。
    pub fn virtual_stats(&self) -> VirtualStats {
        let count = self.visible_count();
        let range = self.visible_row_range(count, self.row_height);
        VirtualStats::new(count, &range, self.scroll_offset, self.get_max_scroll_offset(), self.content_height_of(count))
    }

    /// 内容总高（按**已知行数**算）：唯一算式走基座 [`content_extent`](crate::component::virtual_view::content_extent)。
    ///
    /// `gap` 恒传 `0.0` —— Tree 没有行间距，行步进就是 `row_height`，故本函数与四处旧内联
    /// `行数 × row_height` **逐位相等**（收口，纯去重、不改数值），换来的是与 List 共用
    /// 同一份基座算式：基座那道「不为负」的钳制与非有限几何的兜底一并生效。
    ///
    /// 单独收 `count` 参数而不直接读 [`Tree::visible_count`]：[`Tree::draw_scrollbar`] 拿的是
    /// 本帧渲染已算好的行数（D3 的「每帧只数一次」），在这里再递归数一遍会白付一次线性代价。
    fn content_height_of(&self, count: usize) -> f32 {
        content_extent(count, self.row_height, 0.0)
    }

    /// 内容总高（自行数版，滚动/命中路径用；渲染路径优先用 [`Tree::content_height_of`]）。
    fn content_height(&self) -> f32 {
        self.content_height_of(self.visible_count())
    }

    /// 最大滚动偏移量
    fn get_max_scroll_offset(&self) -> f32 {
        let total_height = self.content_height();
        if total_height > self.height {
            total_height - self.height
        } else {
            0.0
        }
    }

    /// 滚动指定像素量（正值=向上滚，scroll_offset 减小）。默认汇入渐进/惯性动画追及，
    /// 两开关均关时回到旧的即时落位语义（零回归）。
    pub fn scroll_by(&mut self, delta: f32) {
        if !self.smooth_enabled && !self.inertia_enabled {
            let max_offset = self.get_max_scroll_offset();
            self.scroll_offset = (self.scroll_offset - delta).max(0.0).min(max_offset);
            return;
        }
        let mut a = self.y_anim.get();
        let snap = a.feed(self.scroll_offset, self.get_max_scroll_offset(), -delta, self.smooth_enabled, self.inertia_enabled);
        self.y_anim.set(a);
        if snap {
            self.scroll_offset = a.target;
        }
    }

    /// 每帧推进滚动动画（由 registry 顶层驱动 / 宿主 ScrollView 递归调用）。
    /// 返回 true 表示本帧有推进（需重绘），false 表示空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        let mut a = self.y_anim.get();
        if let Some(val) = a.step(self.scroll_offset, self.get_max_scroll_offset(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_offset = val;
            self.y_anim.set(a);
            return true;
        }
        false
    }

    /// 是否有滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().is_active()
    }

    /// 取消滚动动画（拖滑块为 1:1 落位语义，避免动画与拖拽互相拉扯）。
    fn cancel_scroll_anim(&mut self) {
        self.y_anim.get_mut().cancel();
    }

    /// 重建（resize/reload）后恢复滚动位置：按新可见行数与高度下的可滚范围钳制。
    /// 属瞬时定位语义：同步复位动画，避免旧 target 在新 offset 基础上被继续追及。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset = offset.clamp(0.0, self.get_max_scroll_offset());
        self.y_anim.set(ScrollAnimator::new());
    }

    // ========== 模板辅助方法（与 List 一致） ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        layout_util::attr_px(component, key)
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        layout_util::is_match_parent(component, key)
    }

    fn get_attr_weight(&self, component: &Component, key: &str) -> Option<f32> {
        layout_util::attr_weight(component, key)
    }

    /// 行内交叉轴（垂直）定位：五级回落「子件 `v-align` > 子件 `gravity`/`align` 简写 >
    /// 行模板 `v-align` > 行模板简写 > 贴顶」，取值与算式走主引擎同一出口
    /// （[`layout_util::v_shift`]）——此前只做两级 `v-align` 裸读，行模板上写
    /// `gravity: center` 属「写了不响」。缺省档传 `"top"` ⇒ 未声明时逐像素不变。
    /// 绘制与命中（`get_clicked_child`）必须共用本方法，否则小高度子件（如 28px 按钮落在
    /// 40px 行内）会「画在中间、点在上边」。
    fn child_y_in_row(&self, layout: &Component, child: &Component, top: f32, area_height: f32, child_height: f32) -> f32 {
        top + layout_util::v_shift(child, layout, "top", area_height, child_height)
    }

    /// 解析模板文本中的变量插值（支持数据项字段值）
    /// 支持 $index/$key/$name 与 {{field_name}} 从 TreeItemData::get_value 获取字段值
    fn resolve_template_with_data(&self, text: &str, index: usize, key: &str, display_value: &str, node_data: &dyn TreeItemData) -> String {
        // Tree 行模板原生支持 `{{field}}` 字段插值（见下方 while 循环），
        // 不套用 List 的「引导改用 `$field`」告警；否则 `{{badge}}` / `id={{id}}`
        // 这类正确写法会被误报成「构建期可能被视图级绑定消费掉」。
        let mut result = text.to_string();
        result = result.replace("$index", &index.to_string());
        result = result.replace("{{index}}", &index.to_string());
        result = result.replace("$key", key);
        result = result.replace("{{key}}", key);
        result = result.replace("$name", display_value);
        result = result.replace("{{name}}", display_value);
        // `$row.field`：显式行作用域前缀（Tree 既有只认内置 token，未引入裸 `$field` 以保旧语义；
        // 未命中字段时保留原文）。
        result = super::list::resolve_row_prefixed_fields(&result, |name| node_data.get_value(name));

        // 裸 `$field` 行字段插值（advice §12）：`$index`/`$key`/`$name` 已在上方按内置语义处理，
        // 其余 `$field` 仅当本行数据确有该字段时替换，未命中原样保留（零回归）。
        // 于是 Tree 行模板与 List/Repeater 常见 `$field` 写法同口径，同时兼容既有 `{{field}}`。
        if result.contains('$') {
            let mut out = String::with_capacity(result.len());
            let mut rest = result.as_str();
            while let Some(pos) = rest.find('$') {
                out.push_str(&rest[..pos]);
                let after = &rest[pos + 1..];
                let end = after
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(after.len());
                let name = &after[..end];
                if !name.is_empty()
                    && let Some(val) = node_data.get_value(name)
                {
                    out.push_str(&val);
                } else {
                    out.push('$');
                    out.push_str(name);
                }
                rest = &after[end..];
            }
            result = out;
        }

        // 处理 {{field_name}} 形式的字段插值
        while let Some(start) = result.find("{{") {
            if let Some(end) = result[start + 2..].find("}}") {
                let field_name = &result[start + 2..start + 2 + end];
                // 跳过已处理的内置变量
                if field_name == "index" || field_name == "key" || field_name == "name" {
                    // 这些已经被替换过了，但如果还有残留（理论上不会），跳过
                    break;
                }
                let replacement = node_data.get_value(field_name).unwrap_or_default();
                result = format!("{}{}{}", &result[..start], replacement, &result[start + 2 + end + 2..]);
            } else {
                break;
            }
        }

        result
    }

    /// 解析行模板颜色属性：兼容静态 `AttrValue::Color` / 带引号颜色串，以及
    /// `{{field}}` / `$field` / `$row.field` / `var(--token)` 行数据插值（advice §7、§11）。
    /// 按 `keys` 顺序取第一个能解析成颜色的属性，全部失败返回 `None` 交调用方用主题兜底。
    fn resolve_template_color(
        &self,
        component: &Component,
        keys: &[&str],
        index: usize,
        key: &str,
        display_value: &str,
        node_data: &dyn TreeItemData,
    ) -> Option<huiyu_gui_ui::style::color::Color> {
        for attr in keys {
            let Some(v) = component.attributes.get(*attr) else { continue };
            let raw = match v {
                AttrValue::Color(c) | AttrValue::String(c) | AttrValue::Interpolation(c)
                | AttrValue::Template(c) | AttrValue::Expression(c) => c.clone(),
                _ => continue,
            };
            let resolved = if raw.contains("{{") || raw.contains('$') || raw.contains("var(--") {
                self.resolve_template_with_data(&raw, index, key, display_value, node_data)
            } else {
                raw
            };
            if let Some(c) = crate::component::widget::widget_trait::parse_color(&resolved) {
                return Some(c);
            }
        }
        None
    }

    /// 行模板尺寸属性解析：`width` / `height` / `space` 除静态 `Number` 外，还支持
    /// `{{field}}` / `$field` 数值插值（advice §30）。未命中或不可解析时回退 `layout_util::size_or`。
    fn size_or_row(
        &self,
        component: &Component,
        key: &str,
        fallback: f32,
        row: Option<&RowDataCtx<'_>>,
    ) -> f32 {
        if let Some(row) = row
            && let Some(v) = component.attributes.get(key) {
                let raw = match v {
                    AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Interpolation(s)
                    | AttrValue::Template(s) | AttrValue::Expression(s) => Some(s.as_str()),
                    _ => None,
                };
                if let Some(raw) = raw
                    && (raw.contains("{{") || raw.contains('$') || raw.contains("var(--")) {
                    let resolved = self.resolve_template_with_data(
                        raw, row.index, &row.key, &row.display_value, row.data,
                    );
                    let num = resolved.trim()
                        .trim_end_matches("px")
                        .trim_end_matches("dp")
                        .trim_end_matches("pt")
                        .trim_end_matches("hx")
                        .trim()
                        .parse::<f32>();
                    if let Ok(n) = num {
                        let (w, h) = huiyu_gui_ui::tree::locate::clamp_to_size_constraints(
                            component,
                            if key == "width" { n } else { 0.0 },
                            if key == "height" { n } else { 0.0 },
                            0.0,
                            0.0,
                        );
                        return if key == "width" { w } else { h };
                    }
                }
            }
        layout_util::size_or(component, key, fallback)
    }

    /// Tree 自绘 HLayout 行模板的可见子件过滤（advice #46）。
    /// 主布局 `locate` 的 `hidden` 判定在绑定回灌后进行；Tree 行模板则按 `RowDataCtx`
    /// 现场插值，`AttrValue::Interpolation("field")` 直接喂 `is_hidden_component` 恒判可见。
    /// 此处先解析 `hidden: "{{field}}"` 行字段，再回落静态 `hidden` 判定；绘制与命中共用
    /// `calc_hlayout_child_positions`，故一处修复即同时校准热区。
    fn visible_hlayout_children<'a>(
        &self,
        layout: &'a Component,
        row: Option<&RowDataCtx<'_>>,
    ) -> Vec<&'a Component> {
        layout.children.iter().filter(|ch| {
            if let (Some(r), Some(attr)) = (row, ch.attributes.get("hidden")) {
                let raw = match attr {
                    AttrValue::Interpolation(s) | AttrValue::Expression(s) => format!("{{{{{s}}}}}"),
                    AttrValue::String(s) | AttrValue::Template(s) if s.contains("{{") || s.contains('$') => s.clone(),
                    _ => return !layout_util::is_hidden(ch),
                };
                let resolved = self.resolve_template_with_data(&raw, r.index, &r.key, &r.display_value, r.data);
                if resolved != raw {
                    let hidden = !matches!(
                        resolved.trim().to_ascii_lowercase().as_str(),
                        "" | "0" | "false" | "no" | "off" | "none"
                    );
                    return !hidden;
                }
            }
            !layout_util::is_hidden(ch)
        }).collect()
    }

    /// 计算 HLayout 中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        _item_h: f32,
        row: Option<&RowDataCtx<'_>>,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        // (x, y, width, component)
        let mut positions = Vec::new();
        let space = row
            .and_then(|r| {
                layout.attributes.get("space").and_then(|v| match v {
                    AttrValue::String(s) | AttrValue::Interpolation(s) | AttrValue::Template(s)
                    | AttrValue::Expression(s) => {
                        let raw = self.resolve_template_with_data(s, r.index, &r.key, &r.display_value, r.data);
                        raw.trim().trim_end_matches("px").trim().parse::<f32>().ok()
                    }
                    _ => None,
                })
            })
            .unwrap_or_else(|| layout_util::attr_px(layout, "space").unwrap_or(0.0));
        let (padding_left, _padding_top, padding_right, _padding_bottom) = layout_util::padding(layout);
        // hidden 子件不参与水平流（不占位、不占 gap）；行模板 `hidden: "{{field}}"`
        // 需按本行数据现场解析（advice #46）。
        let children = self.visible_hlayout_children(layout, row);
        // 与 List 同口径：间距按可见子件 n-1 个 gap 一次预留，弹性子件只吃「扣完间距与
        // 内边距」的剩余宽度。
        let gap_total = layout_util::gap_total(space, children.len());
        let mut fixed_total = 0.0f32;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;

        for child in &children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                fixed_total += self.size_or_row(child, "width", 80.0, row);
            }
        }

        let remaining_width =
            (item_w - padding_left - padding_right - fixed_total - gap_total).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // `justify-content`：与 List 同口径——只有「剩余宽度没人分」时才算主轴余量
        // （有 match_parent 子件时它已被上面平分掉），`start`／未声明 ⇒ `(0, 0)` 逐位不变。
        let main_slack = if match_parent_count > 0 { 0.0 } else { remaining_width };
        let (lead, extra_gap) =
            layout_util::justify(layout, main_slack, children.len(), total_weight > 0.0);

        let mut x_offset = padding_left + lead;
        for (placed, child) in children.iter().enumerate() {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                self.size_or_row(child, "width", 80.0, row)
            };

            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的那段余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                x_offset += space + extra_gap;
            }
            positions.push((item_x + x_offset, item_y, w, *child));
            x_offset += w;
        }
        positions
    }

    // ========== 节点图标（数据字段 icon 驱动，取图片文件） ==========

    /// 从路径加载图片为 RGBA 像素（统一经 AssetProvider + image 解码）。返回 (像素数据, 宽, 高)。
    fn load_icon_rgba(path: &str) -> Option<(Arc<Vec<u8>>, u32, u32)> {
        let d = crate::common::asset_image::load_rgba(path)?;
        Some((d.data, d.width, d.height))
    }

    /// 读取缓存的节点图标；未命中则加载并写入缓存（含失败负缓存，避免每帧重试磁盘）。
    fn get_or_load_icon(&self, path: &str) -> Option<(Arc<Vec<u8>>, u32, u32)> {
        if let Some(cached) = self.icon_cache.borrow().get(path) {
            return cached.clone();
        }
        let loaded = Self::load_icon_rgba(path);
        self.icon_cache.borrow_mut().insert(path.to_string(), loaded.clone());
        loaded
    }

    /// 在行内绘制节点图标：等比缩放至 `box_size` 方框内、垂直居中于 `center_y`、左对齐于 `x`。
    /// 返回图标列占用的水平宽度（含右侧间距）；加载失败返回 0（文本不右移）。
    fn draw_node_icon(&self, render: &mut dyn Render, path: &str, x: f32, center_y: f32, box_size: f32) -> f32 {
        let (data, iw, ih) = match self.get_or_load_icon(path) {
            Some(v) => v,
            None => return 0.0,
        };
        if iw == 0 || ih == 0 {
            return 0.0;
        }
        let scale = (box_size / iw as f32).min(box_size / ih as f32);
        let dw = iw as f32 * scale;
        let dh = ih as f32 * scale;
        let dy = center_y - dh / 2.0;
        let img = ImageData::new(data, iw, ih, x, dy, dw, dh);
        render.draw_shape(Shape::Image(img));
        box_size + 6.0
    }

    /// 读取节点数据中的 `icon` 字段（图片路径）；空字符串视为无图标。
    fn node_icon_path(node_data: &dyn TreeItemData) -> Option<String> {
        node_data
            .get_value("icon")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// 该路径的节点在内容起始处占掉多少「自动节点图标」宽度：判据与
    /// [`Tree::render_item_with_template`] 调用 [`Tree::draw_node_icon`] 的那一段逐条一致
    /// （`icon` 非空 + 位图取得到 + 原图非 0×0 ⇒ 占 `16 + 6` px，否则占 0）。
    ///
    /// 命中侧（`get_clicked_child`）必须与绘制侧同口径，否则带 `icon` 的行里模板子件的
    /// `@click` 热区会比画面左移一整个图标位。位图经 `icon_cache` 取（含失败负缓存），
    /// 故这里多问一次不会重复解码、也不会多读一次磁盘。
    fn node_icon_room(&self, path: &[usize]) -> f32 {
        if !self.auto_icon {
            return 0.0;
        }
        // 16.0 = 渲染侧传给 draw_node_icon 的 box_size，6.0 = 其返回的右间距（两者改动需同步）。
        const ICON_ROOM: f32 = 16.0_f32 + 6.0_f32;
        self.find_node_by_path(path)
            .and_then(|n| Tree::node_icon_path(&*n.data))
            .and_then(|p| self.get_or_load_icon(&p))
            .map(|(_, iw, ih)| if iw == 0 || ih == 0 { 0.0 } else { ICON_ROOM })
            .unwrap_or(0.0)
    }


    // ========== 模板渲染方法 ==========

    /// 使用模板渲染单个树节点行
    fn render_item_with_template(&self, args: RenderItemWithTemplateArgs<'_>) {
    let RenderItemWithTemplateArgs { render, template, item_x, item_y, item_w, item_h, depth, is_hovered, is_selected, index, key, display_value, has_children, is_expanded, checked, indeterminate, node_data } = args;
        // 行背景
        self.draw_row_background(render, item_y, item_h, is_hovered, is_selected);

        // 缩进区域
        let indent_x = item_x + (depth as f32) * self.indent_width;
        let theme = crate::theme::get_theme();

        // 展开/折叠图标（箭头）
        let icon_size = 5.0_f32;
        let icon_cx = indent_x + 8.0;
        let icon_cy = item_y + item_h / 2.0;
        let icon_color = theme.on_surface_color;
        // 始终预留箭头列宽度（20px），即使叶子节点无箭头——保证子节点相对父节点有可见缩进。
        let arrow_offset = 20.0_f32;

        if has_children {
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let line_width = 2.0;
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(icon_color)));
            if is_expanded {
                // V 形向下箭头
                let left_line = Line {
                    p1: Point::new((icon_cx - icon_size) as i32, (icon_cy - icon_size / 2.0) as i32),
                    p2: Point::new(icon_cx as i32, (icon_cy + icon_size / 2.0) as i32),
                    width: line_width,
                    color: icon_color,
                };
                let right_line = Line {
                    p1: Point::new(icon_cx as i32, (icon_cy + icon_size / 2.0) as i32),
                    p2: Point::new((icon_cx + icon_size) as i32, (icon_cy - icon_size / 2.0) as i32),
                    width: line_width,
                    color: icon_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(left_line, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(right_line, line_draw_attr)));
            } else {
                // > 形向右箭头
                let top_line = Line {
                    p1: Point::new((icon_cx - icon_size / 2.0) as i32, (icon_cy - icon_size) as i32),
                    p2: Point::new((icon_cx + icon_size / 2.0) as i32, icon_cy as i32),
                    width: line_width,
                    color: icon_color,
                };
                let bottom_line = Line {
                    p1: Point::new((icon_cx + icon_size / 2.0) as i32, icon_cy as i32),
                    p2: Point::new((icon_cx - icon_size / 2.0) as i32, (icon_cy + icon_size) as i32),
                    width: line_width,
                    color: icon_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(top_line, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(bottom_line, line_draw_attr)));
            }
            // arrow_offset already 20.0 (unconditionally reserved)

        }

        // 复选框（如果启用），在箭头右边
        let mut checkbox_offset = 0.0_f32;
        if self.checkable {
            let checkbox_x = indent_x + arrow_offset;
            checkbox_offset = self.draw_checkbox(render, checkbox_x, item_y, item_h, checked, indeterminate);
        }

        // 内容区起始位置 = 缩进 + 箭头 + 复选框
        let content_start_x = indent_x + arrow_offset + checkbox_offset;
        // 节点图标（若数据含 icon 字段且未关闭 auto-icon）：绘制于内容起始处，模板内容整体右移
        let mut icon_offset = 0.0_f32;
        if self.auto_icon && let Some(p) = Tree::node_icon_path(node_data) {
            icon_offset = self.draw_node_icon(render, &p, content_start_x, icon_cy, 16.0);
        }
        let content_start_x = content_start_x + icon_offset;
        let content_w = item_w - (content_start_x - item_x);

        if content_w <= 0.0 {
            return;
        }

        if super::row_template::has_stack(template) {
            super::row_template::render(render, template, (content_start_x, item_y, content_w, item_h), &|raw| self.resolve_template_with_data(raw, index, key, display_value, node_data));
            return;
        }
        let tag = template.tag.as_str();
        match tag {
            "HLayout" | "BoxLayout" => {
                self.render_hlayout_item(RenderHlayoutItemArgs { render, layout: template, item_x: content_start_x, item_y, item_w: content_w, item_h, index, key, display_value, is_hovered, node_data });
            }
            _ => {
                // 单个组件作为模板
                match tag {
                    "Label" | "Text" => {
                        self.render_label_at(RenderLabelAtArgs { render, component: template, x: content_start_x, y: item_y, width: content_w, height: item_h, index, key, display_value, node_data });
                    }
                    "Button" => {
                        self.render_button_at(RenderButtonAtArgs { render, component: template, x: content_start_x, y: item_y, width: content_w, height: item_h, index, key, display_value, is_hovered, node_data });
                    }
                    // `Image` 此前在这张分派表里根本没有一档，
                    // 落到 `_ => {}` 静默不画 ⇒ 树内无法逐行放彩色胶囊/图标，类型列只能退化成文字。
                    "Image" => {
                        self.render_image_at(RenderImageAtArgs { render, component: template, x: content_start_x, y: item_y, width: content_w, height: item_h, index, key, display_value, node_data });
                    }
                    _ => {}
                }
            }
        }
    }

    fn render_hlayout_item(&self, args: RenderHlayoutItemArgs<'_>) {
    let RenderHlayoutItemArgs { render, layout, item_x, item_y, item_w, item_h, index, key, display_value, is_hovered, node_data } = args;
        // HLayout 背景（支持行数据颜色插值 / var(--token)）
        let bg_color = self.resolve_template_color(
            layout, &["background-color", "background"], index, key, display_value, node_data,
        );

        if let Some(color) = bg_color {
            let rect = Rectangle::new(item_x as i32, item_y as i32, item_w as i32, item_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        let row = Some(RowDataCtx { data: node_data, index, key: key.to_string(), display_value: display_value.to_string() });
        let child_positions = self.calc_hlayout_child_positions(layout, item_x, item_y, item_w, item_h, row.as_ref());
        for (child_x, _child_y, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.size_or_row(child, "height", item_h, row.as_ref())
            };

            // 行内交叉轴对齐：子件 v-align 优先、行模板 v-align 兜底，未声明时仍贴顶。
            let child_y = self.child_y_in_row(layout, child, item_y, item_h, child_height);
            let tag = child.tag.as_str();
            match tag {
                "Label" | "Text" => {
                    self.render_label_at(RenderLabelAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, key, display_value, node_data });
                }
                "Button" => {
                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, key, display_value, is_hovered, node_data });
                }
                // 行模板内嵌的 `Image` 同样落位（与单件模板同一分支）
                "Image" => {
                    self.render_image_at(RenderImageAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, key, display_value, node_data });
                }
                _ => {}
            }
        }
    }

    /// 渲染行模板内的 `Image` 子件。
    ///
    /// 语义与 `Table` 的同名方法逐条对齐，避免「同一种模板在表里画得出、在树里画不出」：
    /// `src` 支持 `{{field}}` 插值（每行可取不同图）；位图经本组件的 [`Tree::icon_cache`]
    /// 缓存（含**失败负缓存**，路径写错时不会每帧重试磁盘）；按 Contain 等比缩放并在槽内居中。
    ///
    /// 尺寸档取模板子件自身声明的 `width`/`height`（由 `calc_hlayout_child_positions` 给出），
    /// 未声明时沿用行内既有缺省；本分支只新增绘制，不参与滚动缓存的改动。
    fn render_image_at(&self, args: RenderImageAtArgs<'_>) {
    let RenderImageAtArgs { render, component, x, y, width, height, index, key, display_value, node_data } = args;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let raw_src = component
            .attributes
            .get("src")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        if raw_src.is_empty() {
            return;
        }
        let path = self.resolve_template_with_data(&raw_src, index, key, display_value, node_data);
        if path.is_empty() {
            return;
        }
        let (data, iw, ih) = match self.get_or_load_icon(&path) {
            Some(v) => v,
            None => return,
        };
        if iw == 0 || ih == 0 {
            return;
        }
        let scale = (width / iw as f32).min(height / ih as f32);
        let dw = iw as f32 * scale;
        let dh = ih as f32 * scale;
        let dx = x + (width - dw) / 2.0;
        let dy = y + (height - dh) / 2.0;
        render.draw_shape(Shape::Image(ImageData::new(data, iw, ih, dx, dy, dw, dh)));
    }

    fn render_label_at(&self, args: RenderLabelAtArgs<'_>) {
    let RenderLabelAtArgs { render, component, x, y, width, height, index, key, display_value, node_data } = args;
        let theme = crate::theme::get_theme();

        // 标签背景（自定义样式：Label 的 background-color/background 绘制整格底色，
        // 支持 `{{field}}` / `$field` / `var(--token)` 插值）
        if let Some(color) = self.resolve_template_color(
            component, &["background-color", "background"], index, key, display_value, node_data,
        ) {
            let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, bg_attr)));
        }

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "$name".to_string());
        let text = self.resolve_template_with_data(&raw_text, index, key, display_value, node_data);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = self.resolve_template_color(
            component, &["color"], index, key, display_value, node_data,
        ).unwrap_or(theme.list_item_text_color);

        // 文字对齐取自主引擎同一出口（[`layout_util::self_h_align`]）：缺省 `"left"`
        // 与 `row_label_text_x` 未声明档等值 ⇒ 既有页面零变化。
        let h_align = layout_util::self_h_align(component, "left");

        let text_width = row_text_width(render, &text, font_size);
        let text_x = row_label_text_x(text_width, x, width, Some(h_align.as_str()));

        let text_y = y + (height - font_size) / 2.0;

        // advice #47：行模板 Label 支持 `font-weight`（含 `{{field}}` 行插值），
        // 激活树节点可按行加粗（原型 `.tree-node.selected { font-weight: 550 }`）。
        let mut font = Font::new(theme.font_family.clone(), font_size);
        if let Some(attr) = component.attributes.get("font-weight") {
            let raw = match attr {
                AttrValue::Interpolation(s) | AttrValue::Expression(s) => format!("{{{{{s}}}}}"),
                AttrValue::String(s) | AttrValue::Template(s) => s.clone(),
                AttrValue::Number(n, _) => n.to_string(),
                _ => String::new(),
            };
            let resolved = self.resolve_template_with_data(&raw, index, key, display_value, node_data);
            let w = resolved.trim().to_ascii_lowercase();
            font.weight = match w.as_str() {
                "bolder" | "bold" | "semibold" | "extrabold" | "black" => FontWeight::Bold,
                "medium" => FontWeight::Medium,
                _ => match w.parse::<u32>() {
                    Ok(n) if n >= 700 => FontWeight::Bold,
                    Ok(n) if n >= 550 => FontWeight::SemiBold,
                    Ok(n) if n >= 450 => FontWeight::Medium,
                    _ => FontWeight::Normal,
                },
            };
        }
        let text_obj = Text::new(text_x as i32, text_y as i32, text).with_font(font);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(&self, args: RenderButtonAtArgs<'_>) {
    let RenderButtonAtArgs { render, component, x, y, width, height, index, key, display_value, is_hovered, node_data } = args;
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = self.resolve_template_with_data(&raw_text, index, key, display_value, node_data);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = if is_hovered {
            self.resolve_template_color(
                component,
                &["hover-background-color", "background-color", "background"],
                index, key, display_value, node_data,
            ).unwrap_or(theme.list_button_bg_hover)
        } else {
            self.resolve_template_color(
                component, &["background-color", "background"], index, key, display_value, node_data,
            ).unwrap_or(theme.list_button_bg_normal)
        };

        let text_color = if is_hovered {
            self.resolve_template_color(
                component, &["hover-color", "color"], index, key, display_value, node_data,
            ).unwrap_or(theme.list_button_text_hover)
        } else {
            self.resolve_template_color(
                component, &["color"], index, key, display_value, node_data,
            ).unwrap_or(theme.list_button_text_normal)
        };

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本：默认水平居中；`h-align: left/right`（或 `gravity` 简写）贴内缘。
        // 缺省传 `"center"` 与旧「未声明即居中」档等值。
        let h_align = layout_util::self_h_align(component, "center");
        let text_width = row_text_width(render, &text, font_size);
        let text_x = row_button_text_x(text_width, x, width, Some(h_align.as_str()));
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    // ========== 无模板时的默认渲染 ==========

    /// 使用默认样式渲染单个树节点行（无模板时使用）
    fn render_item_default(&self, args: RenderItemDefaultArgs<'_>) {
    let RenderItemDefaultArgs { render, item_y, depth, is_hovered, is_selected, _key, display_value, has_children, is_expanded, checked, indeterminate, icon } = args;
        let theme = crate::theme::get_theme();

        // 行背景
        self.draw_row_background(render, item_y, self.row_height, is_hovered, is_selected);

        let x_indent = self.x + (depth as f32) * self.indent_width;

        // 展开/折叠图标（箭头）
        let icon_size = 5.0_f32;
        let icon_cx = x_indent + 8.0;
        let icon_cy = item_y + self.row_height / 2.0;
        let icon_color = theme.on_surface_color;
        // 始终预留箭头列宽度（20px），即使叶子节点无箭头——保证子节点相对父节点有可见缩进。
        let arrow_offset = 20.0_f32;

        if has_children {
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let line_width = 2.0;
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(icon_color)));
            if is_expanded {
                // V 形向下箭头
                let left_line = Line {
                    p1: Point::new((icon_cx - icon_size) as i32, (icon_cy - icon_size / 2.0) as i32),
                    p2: Point::new(icon_cx as i32, (icon_cy + icon_size / 2.0) as i32),
                    width: line_width,
                    color: icon_color,
                };
                let right_line = Line {
                    p1: Point::new(icon_cx as i32, (icon_cy + icon_size / 2.0) as i32),
                    p2: Point::new((icon_cx + icon_size) as i32, (icon_cy - icon_size / 2.0) as i32),
                    width: line_width,
                    color: icon_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(left_line, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(right_line, line_draw_attr)));
            } else {
                // > 形向右箭头
                let top_line = Line {
                    p1: Point::new((icon_cx - icon_size / 2.0) as i32, (icon_cy - icon_size) as i32),
                    p2: Point::new((icon_cx + icon_size / 2.0) as i32, icon_cy as i32),
                    width: line_width,
                    color: icon_color,
                };
                let bottom_line = Line {
                    p1: Point::new((icon_cx + icon_size / 2.0) as i32, icon_cy as i32),
                    p2: Point::new((icon_cx - icon_size / 2.0) as i32, (icon_cy + icon_size) as i32),
                    width: line_width,
                    color: icon_color,
                };
                render.draw_shape(Shape::Line(ShapeAttr(top_line, line_draw_attr.clone())));
                render.draw_shape(Shape::Line(ShapeAttr(bottom_line, line_draw_attr)));
            }
            // arrow_offset already 20.0 (unconditionally reserved)

        }

        // 复选框（如果启用），在箭头右边
        let mut checkbox_offset = 0.0_f32;
        if self.checkable {
            let checkbox_x = x_indent + arrow_offset;
            checkbox_offset = self.draw_checkbox(render, checkbox_x, item_y, self.row_height, checked, indeterminate);
        }

        // 内容起始位置（箭头列 + 复选框之后）
        let content_x = x_indent + arrow_offset + checkbox_offset;
        // 节点图标（若数据含 icon 字段）：占一列，文本再依次右移
        let mut icon_offset = 0.0_f32;
        if let Some(p) = icon {
            icon_offset = self.draw_node_icon(render, p, content_x, icon_cy, 16.0);
        }

        // 节点文本，偏移箭头+复选框+图标宽度
        let text_x = content_x + icon_offset;
        let font_size = 13.0;
        let text_y = item_y + (self.row_height - font_size) / 2.0;
        let text_color = if is_selected {
            theme.on_surface_color
        } else {
            theme.list_item_text_color
        };
        let text_obj = Text::new(text_x as i32, text_y as i32, display_value.to_string())
            .with_font(Font::new(theme.font_family.clone(), 13.0));
        let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, text_draw_attr)));
    }

    // ========== 鼠标交互 ==========

    /// 处理鼠标按下事件
    ///
    /// 返回被点击节点的 Some((path, key))，
    /// 如果使用了模板且点击了子组件（如 Button），额外返回 handler 名
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> Option<TreeClickInfo> {
        if self.is_point_on_scrollbar(mx, my) {
            self.is_dragging_scrollbar = true;
            // 拖滑块为 1:1 直接落位语义：取消进行中的渐进/惯性动画，并以当前视觉位置
            // 为拖拽基准，否则动画与拖拽互相拉扯（表现为滑块跳跃/漂移）。
            self.cancel_scroll_anim();
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset = self.scroll_offset;
            return None;
        }

        let clicked = self.get_clicked_node_info(mx, my);
        if let Some(ref info) = clicked {
            // 如果启用了复选框，判断是否点击了复选框区域
            // path.len() 从 1 开始（根节点 path=[0]），渲染 depth 从 0 开始，需要 -1
            let depth = info.path.len().saturating_sub(1);
            let item_y = self.y - self.scroll_offset + info.row_index as f32 * self.row_height;
            let has_children = self.find_node_by_path(&info.path)
                .map(|n| n.data.has_children())
                .unwrap_or(false);

            if self.checkable && self.is_click_on_checkbox(mx, my, self.x, item_y, depth, has_children) {
                // 点击复选框：切换复选框状态，同时选中当前节点（不触发展开/折叠）
                self.selected_path = Some(info.path.clone());
                if let Some(node) = self.find_node_by_path_mut(&info.path) {
                    let new_checked = !node.checked;
                    node.checked = new_checked;
                    node.indeterminate = false;
                    InternalTreeNode::propagate_down(node, new_checked);
                }
                Self::propagate_up(&mut self.roots, &info.path);
            } else {
                // 非复选框区域：选中节点 + 展开/折叠
                self.selected_path = Some(info.path.clone());
                if has_children {
                    self.toggle_node(&info.path);
                }
            }

            // 触发回调
            let cb_key = info.key.clone();
            let cb_value = self.find_node_by_path(&info.path)
                .map(|node| ItemValue::Value(Value::String(node.data.display_value())));

            if let (Some(ref mut cb), Some(val)) = (self.click_callback.as_mut(), cb_value) {
                cb(cb_key, val);
            }
        }
        clicked
    }

    /// 按窗口逻辑坐标反查鼠标落点所属节点的 key 与行数据快照（advice §15）。
    /// 复用 `get_clicked_node_info` 的同一命中判据，保证 `@contextmenu` / `@click`
    /// 回调拿到的节点与用户右键/点击的那一行逐字一致，无需业务层再按选中态兜底。
    pub fn node_data_at_point(&self, mx: f32, my: f32) -> Option<(String, Box<dyn std::any::Any + Send + Sync>)> {
        let info = self.get_clicked_node_info(mx, my)?;
        let node = self.find_node_by_path(&info.path)?;
        Some((info.key, node.data.clone_any()))
    }

    /// 行模板中声明 `inline-edit: "true"` 的 Label 在窗口逻辑坐标下的精确矩形 `(x, y, w, h)`。
    ///
    /// 与 `render_item_with_template` / `get_clicked_child` 共用同一套行几何算式（缩进、
    /// 箭头列、勾选列、节点图标、HLayout 间距与 v-align），使内联编辑器直接落在原文字位置，
    /// 不再按双击鼠标落点反推偏移。模板未标记或节点被过滤/折叠时返回 `None`。
    pub fn inline_edit_rect_for_node(&self, key: &str) -> Option<(f32, f32, f32, f32)> {
        let template = self.item_layout_template.as_ref()?;
        if super::row_template::has_stack(template) {
            return None;
        }
        let (row_index, path, display) = (0..self.visible_count()).find_map(|i| {
            let (p, k, d) = self.get_node_at_row_index(i)?;
            (k == key).then_some((i, p, d))
        })?;
        let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
        let item_y = self.y - self.scroll_offset + row_index as f32 * item_height;
        let depth = path.len().saturating_sub(1);
        let content_start_x = self.base_content_x()
            + (depth as f32) * self.indent_width
            + self.node_icon_room(&path);
        let content_w = self.width - (content_start_x - self.x);
        if content_w <= 0.0 {
            return None;
        }
        let node = self.find_node_by_path(&path)?;
        let row = RowDataCtx {
            data: &*node.data,
            index: row_index,
            key: node.data.key(),
            display_value: display,
        };
        let positions = self.calc_hlayout_child_positions(
            template, content_start_x, item_y, content_w, item_height, Some(&row),
        );
        for (cx, _cy, cw, child) in positions {
            if !Self::is_inline_edit_target(child) {
                continue;
            }
            let ch = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.size_or_row(child, "height", item_height, Some(&row))
            };
            let cy = self.child_y_in_row(template, child, item_y, item_height, ch);
            return Some((cx, cy, cw, ch));
        }
        None
    }

    /// 行/页签模板子件是否声明为内联编辑目标（`inline-edit: "true"`）。
    pub(crate) fn is_inline_edit_target(component: &Component) -> bool {
        match component.attributes.get("inline-edit") {
            Some(AttrValue::Bool(b)) => *b,
            Some(AttrValue::String(s)) | Some(AttrValue::Interpolation(s)) => {
                s.eq_ignore_ascii_case("true") || s == "1"
            }
            _ => false,
        }
    }

    /// 根据鼠标坐标获取被点击的节点信息
    pub fn get_clicked_node_info(&self, mx: f32, my: f32) -> Option<TreeClickInfo> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let row_index = (relative_y / self.row_height).floor() as usize;
        let visible_count = self.visible_count();

        if row_index >= visible_count {
            return None;
        }

        let (path, key, _) = self.get_node_at_row_index(row_index)?;

        // 检查是否点击了模板中的子组件
        let child_handler = self.get_clicked_child(mx, my, row_index);

        Some(TreeClickInfo { row_index, path, key, child_handler })
    }

    /// depth-0 行内容的起始 x（恒预留的 20px 箭头列 + `checkable` 时的 20px 复选框列）。
    ///
    /// 与 `Tree::base_content_x` 同源（命中侧也走它），供业务在 `Tree` 外自建表头时把列头与第一列数据对齐，
    /// 免去手算 20+10。注意：行模板内第一个 `Label` 还有 `x+10` 的内缩、且数据带非空 `icon` 时会自动右移
    /// 22px——那两项都随模板/数据变化，不属本值；业务若要让表头与模板文字严格齐平，需再自加这两项中适用者。
    pub fn content_start_x(&self) -> f32 {
        self.base_content_x()
    }

    /// depth-0 内容起点基线：命中/公开查询的唯一算式（箭头列 20 + 可选复选框列 20）。
    #[inline]
    fn base_content_x(&self) -> f32 {
        self.x + 20.0 + if self.checkable { 20.0 } else { 0.0 }
    }

    /// 检测是否点击了模板中的子组件（如带 @click 的 Button）
    /// 返回 (@click handler name)
    pub fn get_clicked_child(&self, mx: f32, my: f32, row_index: usize) -> Option<String> {
        let template = self.item_layout_template.as_ref()?;
        let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
        let item_y = self.y - self.scroll_offset + row_index as f32 * item_height;

        let (_, _, _display) = self.get_node_at_row_index(row_index)?;

        // 计算当前行的深度以确定内容起始 X 坐标（与渲染一致：箭头列 20px，勾选模式下再加复选框列 20px）
        let (path, _key, _) = self.get_node_at_row_index(row_index)?;
        // depth 与渲染 / 其余命中路径一致：根节点 path=[i]（len=1）对应渲染 depth=0，故取 len-1。
        // 此前用 path.len() 会把行内容（如 @click 按钮）命中区整体右移一个 indent_width。
        let depth = path.len().saturating_sub(1);
        let mut content_start_x = self.base_content_x() + (depth as f32) * self.indent_width;
        // 余项：渲染侧在内容起始处还会自动画一枚 16px 节点图标（数据带非空 `icon` 且位图能解码时，
        // 见 `render_item_with_template` 的 `icon_offset`）并把模板整体右移 `16 + 6`。命中侧此前漏了这一段
        // ⇒ 带 icon 的节点行里，模板子件的 `@click` 热区比画面上的按钮**左移 22px**（点按钮右侧没反应、
        // 点按钮左侧的空白反倒触发）。此处按与绘制完全相同的判据补回，无 icon 的行逐位不变。
        content_start_x += self.node_icon_room(&path);
        let content_w = self.width - (content_start_x - self.x);

        if content_w <= 0.0 {
            return None;
        }

        if super::row_template::has_stack(template) {
            let node = self.find_node_by_path(&path)?;
            let key = node.data.key();
            let display = node.data.display_value();
            return super::row_template::hit(template, (content_start_x, item_y, content_w, item_height), &|raw| self.resolve_template_with_data(raw, row_index, &key, &display, &*node.data), mx, my).map(|h| h.0);
        }
        let row = self.find_node_by_path(&path).map(|node| {
            let key = node.data.key();
            let display = node.data.display_value();
            RowDataCtx { data: &*node.data, index: row_index, key, display_value: display }
        });
        let child_positions = self.calc_hlayout_child_positions(template, content_start_x, item_y, content_w, item_height, row.as_ref());
        for (child_x, _child_y, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.size_or_row(child, "height", item_height, row.as_ref())
            };

            // 命中区与绘制同口径：同样按 v-align 求子件的行内 y。
            let child_y = self.child_y_in_row(template, child, item_y, item_height, child_height);

            if mx >= child_x && mx <= child_x + child_width
                && my >= child_y && my <= child_y + child_height
                && let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                    return Some(handler.clone());
                }
        }
        None
    }

    /// 处理鼠标释放
    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar = false;
    }

    /// 是否正在拖拽滚动条
    pub fn is_scrolling(&self) -> bool {
        self.is_dragging_scrollbar
    }

    /// 处理滚动条拖拽
    pub fn handle_mouse_drag(&mut self, my: f32) {
        if self.is_dragging_scrollbar {
            // 拖拽期间持续取消动画（幂等）：防 Android 触屏在滑块上合成的滚轮重新激活追及
            self.cancel_scroll_anim();
            let total_height = self.content_height();
            if total_height > self.height && total_height > 0.0 {
                let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
                let scrollable_range = self.height - scrollbar_height;
                if scrollable_range > 0.0 {
                    let max_offset = total_height - self.height;
                    let delta_pixels = my - self.scrollbar_drag_start_y;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset = (self.scrollbar_drag_start_offset + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }
    }

    fn is_point_on_scrollbar(&self, mx: f32, my: f32) -> bool {
        if let Some((sx, sy, sh)) = self.scrollbar_rect() {
            mx >= sx && mx <= sx + 6.0 && my >= sy && my <= sy + sh
        } else {
            false
        }
    }

    fn scrollbar_rect(&self) -> Option<(f32, f32, f32)> {
        // 命中用的总高与绘制（draw_scrollbar）、可滚上限（get_max_scroll_offset）同源，
        // 都出自基座 content_extent ⇒ 不会出现「滑块画在这、点上去算的是另一段」。
        let total_height = self.content_height();
        if total_height > self.height && total_height > 0.0 {
            let max_scroll = total_height - self.height;
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / max_scroll) * (self.height - scrollbar_height);
            Some((self.x + self.width - 8.0, scrollbar_y, scrollbar_height))
        } else {
            None
        }
    }

    // ========== 渲染辅助方法 ==========

    /// 绘制复选框
    /// 返回复选框占据的宽度（用于后续内容偏移）
    fn draw_checkbox(&self, render: &mut dyn Render, x: f32, y: f32, row_h: f32, checked: bool, indeterminate: bool) -> f32 {
        let theme = crate::theme::get_theme();
        let box_size = 14.0_f32;
        let box_x = x;
        let box_y = y + (row_h - box_size) / 2.0;

        // 复选框边框和背景
        let is_active = checked || indeterminate;
        let border_color = if is_active {
            theme.primary_color
        } else {
            theme.border_color
        };
        let rect = Rectangle::new(box_x as i32, box_y as i32, box_size as i32, box_size as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(if is_active {
                theme.primary_color
            } else {
                Color::rgba(0, 0, 0, 0)
            })))
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let cx = box_x + box_size / 2.0;
        let cy = box_y + box_size / 2.0;

        if checked {
            // 全选：绘制勾号
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let check_color = Color::rgb(255, 255, 255);
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(check_color)));

            let left_line = Line {
                p1: Point::new((cx - 4.0) as i32, cy as i32),
                p2: Point::new((cx - 1.0) as i32, (cy + 3.0) as i32),
                width: 2.0,
                color: check_color,
            };
            let right_line = Line {
                p1: Point::new((cx - 1.0) as i32, (cy + 3.0) as i32),
                p2: Point::new((cx + 4.0) as i32, (cy - 3.0) as i32),
                width: 2.0,
                color: check_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(left_line, line_draw_attr.clone())));
            render.draw_shape(Shape::Line(ShapeAttr(right_line, line_draw_attr)));
        } else if indeterminate {
            // 半选：绘制横线 "—"
            use huiyu_gui_graphics::basic_shape::line::Line;
            use huiyu_gui_graphics::basic_shape::point::Point;
            let line_color = Color::rgb(255, 255, 255);
            let line_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(line_color)));

            let dash_line = Line {
                p1: Point::new((cx - 4.0) as i32, cy as i32),
                p2: Point::new((cx + 4.0) as i32, cy as i32),
                width: 2.0,
                color: line_color,
            };
            render.draw_shape(Shape::Line(ShapeAttr(dash_line, line_draw_attr)));
        }

        // 返回复选框+间距占据的宽度
        box_size + 6.0
    }

    /// 判断鼠标点击是否在复选框区域
    /// 复选框位于箭头右边，x = indent_x + arrow_offset
    fn is_click_on_checkbox(&self, mx: f32, my: f32, item_x: f32, item_y: f32, depth: usize, _has_children: bool) -> bool {
        if !self.checkable {
            return false;
        }
        let indent_x = item_x + (depth as f32) * self.indent_width;
        let arrow_offset = 20.0_f32; // 与渲染一致：始终预留箭头列
        let checkbox_x = indent_x + arrow_offset;
        // 命中区放宽到「整个复选框列 + 整行高度」：列宽 = 方框(14) + 右间距(6) = 20（与 draw_checkbox
        // 返回的占位列宽一致）。此前仅判定居中的 14×14 方框本体，鼠标在方框上下留白或右侧间距点击
        // 会落入 handle_mouse_pressed 的 else 分支被当作展开/折叠，表现为“点复选框有时触发展开”。
        // 箭头列 [indent_x, indent_x+20] 与本列互不重叠，展开仍可经箭头 / 行正文命中。
        let box_size = 14.0_f32;
        let col_w = box_size + 6.0;
        mx >= checkbox_x && mx <= checkbox_x + col_w
            && my >= item_y && my <= item_y + self.row_height
    }

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 未显式配置边框且未获得焦点时，不绘制任何边框——避免嵌在卡片内的 Tree
        // 凭空画出一圈 theme.border_color 默认方框（表现为两侧多余竖线/毛刺，视觉像遮挡父容器边框）。
        if self.border_width.is_none() && self.border_color.is_none() && !self.is_focused {
            return;
        }

        let actual_border_width = self.border_width.unwrap_or(1.0);
        let border_style = if let Some(ref color) = self.border_color {
            crate::ui::gradient_util::resolve_paint(Some(color), theme.border_color)
        } else if self.is_focused {
            ColorStyle::Color(theme.border_focused_color)
        } else {
            ColorStyle::Color(theme.border_color)
        };

        let radius = self.border_radius.min(self.width.min(self.height) / 2.0);

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            match border_style {
                // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                ColorStyle::Color(border_color) => {
                    let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
                    let bottom = Rectangle::new(self.x as i32, (self.y + self.height - actual_border_width) as i32, self.width as i32, actual_border_width as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
                    let left = Rectangle::new(self.x as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr)));
                    let right = Rectangle::new((self.x + self.width - actual_border_width) as i32, self.y as i32, actual_border_width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
                }
                // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                    let draw_attr = DrawAttr::new()
                        .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                }
                ColorStyle::None => {}
            }
        }
    }

    /// 绘制单行背景（悬停/选中/普通）
    fn draw_row_background(&self, render: &mut dyn Render, y: f32, row_h: f32, is_hovered: bool, is_selected: bool) {
        let theme = crate::theme::get_theme();

        let bg_style = if is_selected {
            if let Some(ref clicked_bg) = self.clicked_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(clicked_bg), theme.list_item_bg_selected)
            } else {
                ColorStyle::Color(theme.list_item_bg_selected)
            }
        } else if is_hovered {
            if let Some(ref hover_bg) = self.hover_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(hover_bg), theme.list_item_bg_hover)
            } else {
                ColorStyle::Color(theme.list_item_bg_hover)
            }
        } else if let Some(ref bg) = self.background_color {
            bg.clone()
        } else {
            // 未显式设置背景时用浅色 surface_color，与整体 Tree 背景（render 里同为
            // surface_color）保持一致；旧硬编码深色 rgb(40,42,48) 与浅色主题脱节。
            ColorStyle::Color(theme.surface_color)
        };

        let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, row_h as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 绘制 `drop-into` 的 Into 档整行提示：行内铺一层主色淡底 + 上下各一条主色细边，
    /// 与「同级插入」的插入线在观感上彻底分开（颜色全部由主题 `primary_color` 派生，不硬编码）。
    fn draw_drop_into_band(&self, render: &mut dyn Render, row: usize) {
        let theme = crate::theme::get_theme();
        let y = self.y + row as f32 * self.row_height - self.scroll_offset;
        let h = self.row_height.max(1.0);
        let edge = 2.0;
        let primary = ColorStyle::Color(theme.primary_color);
        let wash = ColorStyle::Color(Color { alpha: 48, ..theme.primary_color });

        let band = Rectangle::new(self.x as i32, y as i32, self.width as i32, h as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(wash));
        render.draw_shape(Shape::Rectangle(ShapeAttr(band, draw_attr)));
        let top = Rectangle::new(self.x as i32, y as i32, self.width as i32, edge as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(primary.clone()));
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr)));
        let bottom = Rectangle::new(self.x as i32, (y + h - edge) as i32, self.width as i32, edge as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(primary));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr)));
    }

    /// 绘制滚动条。`count` = 本次重绘已算好的可见行总数（与 [`Tree::visible_row_range`] 同源），
    /// 不再在这里自己递归一次——内容总高、可滚上限、绘制区间必须共用同一个行数，
    /// 分叉的代价是快滑时滑块与内容错峰（命中到相邻行）。
    fn draw_scrollbar(&self, render: &mut dyn Render, count: usize) {
        let theme = crate::theme::get_theme();
        let total_height = self.content_height_of(count);
        if total_height > self.height && total_height > 0.0 {
            let max_scroll = total_height - self.height;
            let scrollbar_height = (self.height * (self.height / total_height)).max(10.0);
            let scrollbar_y = self.y + (self.scroll_offset / max_scroll) * (self.height - scrollbar_height);
            // 滑块坐标/尺寸 round 而非截断：与内容滚动的取整节奏一致，快滑时不出现错峰跳格。
            let rect = Rectangle::new((self.x + self.width - 8.0) as i32, scrollbar_y.round() as i32, 6, scrollbar_height.round() as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 判断给定路径是否匹配目标节点
    fn path_matches_current(&self, path: &[usize], target: &InternalTreeNode) -> bool {
        self.find_node_by_path(path)
            .is_some_and(|n| n.data.key() == target.data.key())
    }
}

// ======================== 6. Widget trait 实现 ========================

impl Tree {
    /// C3 专用：只遍历并绘制旧/新 hover 行区间，边框、滚动条等不变图元不收集。
    fn render_hover_rows_only(&self, render: &mut dyn Render, clip: (f32, f32, f32, f32)) {
        let (x, y, w, h) = clip;
        let theme = crate::theme::get_theme();
        let bg_style = if let Some(ref color) = self.background_color {
            color.clone()
        } else {
            ColorStyle::Color(theme.surface_color)
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(x as i32, y as i32, w as i32, h as i32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)),
        )));
        render.push_clip_f32(x, y, w, h);
        let count = self.visible_count();
        let pitch = self.row_height.max(f32::EPSILON);
        let start = ((y - self.y + self.scroll_offset) / pitch).floor().max(0.0) as usize;
        let end = (((y + h - self.y + self.scroll_offset) / pitch).ceil() as usize).min(count);
        let range = crate::component::virtual_view::VisibleRange { start, end };
        let mut y_offset = self.y - self.scroll_offset;
        let mut row_counter = 0usize;
        let mut path: Vec<usize> = Vec::new();
        if let Some(template) = self.item_layout_template.as_ref() {
            let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
            self.render_nodes_with_template(RenderNodesWithTemplateArgs { render, nodes: &self.roots, depth: 0, y_offset: &mut y_offset, row_counter: &mut row_counter, item_height, path_acc: &mut path, range: &range });
        } else {
            self.render_nodes_default(RenderNodesDefaultArgs { render, nodes: &self.roots, depth: 0, y_offset: &mut y_offset, row_counter: &mut row_counter, path_acc: &mut path, range: &range });
        }
        render.pop_clip();
    }
}

impl Widget for Tree {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }

    // =====  C3 通用钩子 =====

    /// 返回 hover 行区间（与 `render()` 将消费的 `hover_damage` 同源）。仅增量脏帧且已
    /// 登记行裁剪时返回；否则回退 `None` 整控件重画。注册表据此做兜底 clip + 局部脏区登记。
    fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> {
        if self.incremental_render.get() {
            self.hover_damage.get().map(|r| vec![r])
        } else {
            None
        }
    }

    // =====  A3 拖拽行级能力：Tree 是行级拖拽源 + 行级落点（扁平行索引）=====
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        if self.row_height <= 0.0 {
            return None;
        }
        let relative_y = y - self.y + self.scroll_offset;
        if relative_y < 0.0 {
            return None;
        }
        let row = (relative_y / self.row_height).floor() as usize;
        if row >= self.visible_count() {
            return None;
        }
        let (_path, _key, display) = self.get_node_at_row_index(row)?;
        let item_y = self.y + row as f32 * self.row_height - self.scroll_offset;
        Some((row, display, (self.x, item_y, self.width, self.row_height)))
    }
    fn drag_item_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        let (path, _key, _display) = self.get_node_at_row_index(index)?;
        self.find_node_by_path(&path).map(|node| node.data.clone_any())
    }
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        if self.row_height <= 0.0 {
            return Some(0);
        }
        let rel = (y - self.y + self.scroll_offset) / self.row_height;
        let idx = rel.floor().max(0.0) as usize;
        Some(idx.min(self.visible_count()))
    }
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        // Into 档由整行亮色表达（`drop-into` 开启时登记），此时不能再画插入线——
        // 线说的是「插到这行之前」，与即将发生的「放入该行内部」语义相反。
        if self.drop_into_preview.is_some() {
            return None;
        }
        let y = self.y + index as f32 * self.row_height - self.scroll_offset;
        Some((self.x, y - 1.0, self.width, 2.0))
    }
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let before = self.scroll_offset;
        self.cancel_scroll_anim();
        if y < self.y + edge {
            self.scroll_offset = (self.scroll_offset - self.row_height).max(0.0);
        } else if y > self.y + self.height - edge {
            let max = self.get_max_scroll_offset();
            self.scroll_offset = (self.scroll_offset + self.row_height).min(max);
        } else {
            return false;
        }
        (self.scroll_offset - before).abs() > 0.01
    }

    // =====  框架自动接管同源拖放：根层换序（回写模型）+ 跨父级/嵌套搬运（仅重绘） =====
    fn dnd_self_target_default(&self) -> bool {
        true
    }

    ///  增强：拖放悬停预览——`drop-into` 开启且光标落在某行中间三分之一（Into 档）时，
    /// 记下该行供整行亮色绘制；其余档（同级插入）仍由插入线表达。
    /// 关闭时一律不登记，观感与旧版逐字一致（零回归）。
    fn dnd_set_preview(&mut self, x: f32, y: f32) -> bool {
        let next = if self.drop_into {
            match self.resolve_drop_target(x, y) {
                Some((_, TreeDropMode::Into)) => self.drop_row_at(y),
                _ => None,
            }
        } else {
            None
        };
        if next == self.drop_into_preview {
            return false;
        }
        self.drop_into_preview = next;
        true
    }

    fn dnd_clear_preview(&mut self) -> bool {
        self.drop_into_preview.take().is_some()
    }

    fn dnd_auto_drop(&mut self, src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        // 过滤态下行号与路径集合缓存均按当前顺序编址，换序会使缓存失效 → 不接管。
        if self.filter_active() {
            return DndAuto::Ignored;
        }
        let Some(row) = src_index else {
            return DndAuto::Ignored;
        };
        let Some((src_path, _, _)) = self.get_node_at_row_index(row) else {
            return DndAuto::Ignored;
        };
        // 根层源：沿用既有「按行插入根重排」——与旧行为/绑定行模型回写完全一致，
        // 不因引入三分区而改变平铺树拖拽手感（中点仍按行号归入相邻根之间）。
        if src_path.len() == 1 {
            // DSL `drop-into: true` 时，根层源落在某行中间三分之一 = 就地放入该节点内部（改父子）。
            // 只此一档改走搬运；Before/After 仍走根重排，保住绑定行模型的 `Reordered` 回写通道。
            // 这正是「子节点拖出成根后再拖不回父节点」的缺口：根层源此前一律只做同级换序。
            if self.drop_into
                && let Some((target_path, TreeDropMode::Into)) = self.resolve_drop_target(x, y)
                    && self.drag_move_valid(&src_path, &target_path, TreeDropMode::Into)
                        && self.move_node(&src_path, &target_path, TreeDropMode::Into)
                    {
                        return DndAuto::Restructured;
                    }
            let Some(insert_row) = self.drop_index_at(x, y) else {
                return DndAuto::Ignored;
            };
            let Some(insert) = self.root_insert_index_at_row(insert_row) else {
                return DndAuto::Ignored;
            };
            return match self.reorder_root(src_path[0], insert) {
                Some(to) => DndAuto::Reordered { from: src_path[0], to },
                None => DndAuto::Ignored,
            };
        }
        // 嵌套源（跨父级/放入他节点）：按光标命中的目标路径 + 三分区模式就地搬运子树。
        // 子树不是绑定行模型，故返回 Restructured（仅触发重绘、不入模型回写队）；成环或非法 → 不介入（交应用侧 @drop）。
        if let Some((target_path, mode)) = self.resolve_drop_target(x, y)
            && self.drag_move_valid(&src_path, &target_path, mode) && self.move_node(&src_path, &target_path, mode) {
                return DndAuto::Restructured;
            }
        DndAuto::Ignored
    }
    fn render(&self, render: &mut dyn Render) {
        // C3：一次性消费 hover 行裁剪；全量帧丢弃，避免整树绘制被裁成一行。
        let incremental = self.incremental_render.replace(false);
        let hover_clip = self.hover_damage.take().filter(|_| incremental);
        if let Some(clip) = hover_clip {
            self.render_hover_rows_only(render, clip);
            return;
        }
        let has_data = !self.roots.is_empty();
        let has_template = self.item_layout_template.is_some();

        // 无数据也无模板时，无需渲染
        if !has_data && !has_template {
            return;
        }

        // 先绘制背景，覆盖旧内容（确保收起节点后旧内容被清除）
        {
            let theme = crate::theme::get_theme();
            let bg_style = if let Some(ref color) = self.background_color {
                color.clone()
            } else {
                ColorStyle::Color(theme.surface_color)
            };
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));
        }

        self.draw_border(render);

        // 裁剪内容区域（确保宽高有效）
        let clip_w = self.width.max(0.0) as u32;
        let clip_h = self.height.max(0.0) as u32;
        if clip_w > 0 && clip_h > 0 {
            render.push_clip(self.x as i32, self.y as i32, clip_w, clip_h);
        }

        // 可见行总数只数一次：它既是行区间的上界，又是滚动条的内容总高。
        // 旧写法在 `draw_scrollbar` 里又递归数了一遍 ⇒ 每次重绘白付一次全树遍历（深滚时线性）。
        let row_count = if has_data { self.visible_count() } else { 0 };

        if has_data {
            if has_template {
                self.render_with_template(render, row_count);
            } else {
                self.render_default(render, row_count);
            }
        }

        // 增强：`drop-into` 的 Into 档——整行亮色提示「松手就放入该节点内部」。
        // 放在行内容之后、滚动条之前，仍在裁剪区内，不会涂到行外的列内容。
        if let Some(row) = self.drop_into_preview {
            self.draw_drop_into_band(render, row);
        }

        self.draw_scrollbar(render, row_count);

        // 恢复裁剪区域
        if clip_w > 0 && clip_h > 0 {
            render.pop_clip();
        }
    }

    fn set_render_incremental(&mut self, incremental: bool) {
        self.incremental_render.set(incremental);
        if !incremental {
            self.hover_damage.set(None);
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    /// 运行时属性回填（DSL `{{}}` 绑定 / `set_widget_attr` / 设计器实时编辑）：
    /// 与 create_widget 的 Tree 分支同一口径，未识别项交公共几何兜底。
    ///
    /// 默认值类属性（`default-*`）写完立即重放：构建期写在 `.ui` 里只能命中「数据到达前」这一次，
    /// 运行期再改就得当场生效，否则用户看不到反馈。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            // 复选框：`show-checkbox` 为 Element Plus 口径别名，与 `checkable` 等价
            "checkable" | "show-checkbox" => self.set_checkable(parse_flag(value)),
            // 关闭按业务字段名 `icon` 隐式自动绘图（advice §13）
            "auto-icon" => self.auto_icon = parse_flag(value),
            // 运行期可绑定的展开状态（advice §16）：无需业务层按 widget id 反查实例手调
            // `expand_all()` / `collapse_all()`。同值短路避免绑定重放冲掉用户手点。
            "expand-level" => {
                let level = value.trim().parse::<usize>().unwrap_or(0);
                if self.last_expand_level != Some(level) {
                    self.last_expand_level = Some(level);
                    if level == 0 {
                        self.collapse_all();
                    } else {
                        self.expand_to_level(level);
                    }
                }
            }
            "expanded-keys" => {
                let spec = value.trim().to_string();
                if self.last_expanded_keys.as_deref() != Some(spec.as_str()) {
                    let first_empty_spec = self.last_expanded_keys.is_none() && spec.is_empty();
                    self.last_expanded_keys = Some(spec.clone());
                    // 首次收到空 spec 只登记「尚无显式展开键」，不得 collapse_all()：
                    // 首帧绑定重放若晚于用户点击，会把用户刚展开的根节点误收起。
                    if !first_empty_spec {
                        self.collapse_all();
                        for raw in spec.split(',') {
                            let target = raw.trim();
                            if !target.is_empty() {
                                self.expand_by_key(target);
                            }
                        }
                    }
                }
            }
            "drop-into" => self.drop_into = parse_flag(value),
            "default-expand-all" => self.set_default_expand_all(parse_flag(value)),
            "default-expand-level" => {
                self.set_default_expand_level(value.trim().parse::<usize>().unwrap_or(0))
            }
            "default-expanded" => self.set_default_expanded(value),
            "default-selected" => self.set_default_selected(value),
            // 绑定重放每次回调收尾都会把同一份 spec 整表重推：同值短路，避免
            // force 重置把用户手点的勾选冲掉；spec 变了才整体重放（换用户/重新加载回读）。
            "default-checked" => {
                if self.last_checked_spec.as_deref() == Some(value) {
                    return;
                }
                self.set_default_checked(value);
            }
            // 搜索参与字段（逗号串）/ 默认值重放开关（布尔）。
            "search-fields" => self.set_search_fields(value),
            "reapply-defaults" => self.reapply_defaults = parse_flag(value),
            // 可绑定关键词（与 List 的 `filter-text` 对齐）/ key 是否参与匹配。
            "filter-text" | "search-keyword" => self.set_search_keyword(value),
            "search-match-key" => self.set_search_match_key(parse_flag(value)),
            "searchable" => self.set_searchable(parse_flag(value)),
            // 换肤重放经 `set_widget_attr` 下发伪类运行期键；不接则树的悬停/点击底色停在旧皮肤。
            "hover-bg-color" => self.hover_bg_color = Some(value.to_string()),
            "clicked-bg-color" => self.clicked_bg_color = Some(value.to_string()),
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }
}

// Tree 内部渲染方法
impl Tree {
    /// 使用模板递归渲染所有树节点。`count` = 可见行总数（由 `render` 算好一次，滚动条共用）。
    fn render_with_template(&self, render: &mut dyn Render, count: usize) {
        let template = self.item_layout_template.as_ref().unwrap();
        let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
        let range = self.visible_row_range(count, item_height);
        let mut y_offset = self.y - self.scroll_offset;
        let mut row_counter = 0usize;
        let mut path: Vec<usize> = Vec::new();
        self.render_nodes_with_template(RenderNodesWithTemplateArgs { render, nodes: &self.roots, depth: 0, y_offset: &mut y_offset, row_counter: &mut row_counter, item_height, path_acc: &mut path, range: &range });
    }

    fn render_nodes_with_template(&self, args: RenderNodesWithTemplateArgs<'_>) {
    let RenderNodesWithTemplateArgs { render, nodes, depth, y_offset, row_counter, item_height, path_acc, range } = args;
        let template = self.item_layout_template.as_ref().unwrap();

        for (i, node) in nodes.iter().enumerate() {
            path_acc.push(i);
            // 被过滤隐藏的节点：不占行、不计数、不下钻
            if !self.is_path_visible(path_acc) {
                path_acc.pop();
                continue;
            }
            let expanded = self.is_effectively_expanded(node, path_acc);
            // 视口裁剪：上界/下界都改问基座区间，不再拿 y 与视口边做浮点比较。
            if *row_counter < range.start {
                // 整棵子树都在区间之上 ⇒ 一次跳过它占用的行数。旧的逐行判据在这里仍要
                // 一行一行地加 y_offset 并递归下钻计数，深滚时代价线性增长——这正是 Tree
                // 接入区间后真正省下来的那部分（不是省绘制，省的是遍历）。
                let rows = self.subtree_visible_count(node, path_acc);
                if *row_counter + rows <= range.start {
                    // 一次乘到位：与命中侧的 `self.y + row × pitch − offset` 同形。
                    // 旧的逐行 `+= pitch` 在深滚处会因浮点累加漂移而与命中行错开半像素。
                    *y_offset += rows as f32 * item_height;
                    *row_counter += rows;
                    path_acc.pop();
                    continue;
                }
                // 子树横跨区间上缘：本行仍不画，但要**先占位再下钻**——顺序必须与绘制分支
                // （`y_offset += ; row_counter += 1; 下钻`）逐字一致。旧写法把 `row_counter += 1`
                // 放在下钻之后，于是每个「行在视口之上而子孙仍在视口内」的祖先都少计一次，
                // 深滚进子树时行号整体滞后一个「祖先数」，表现为区间末尾多画几行、悬停行号错位。
                *y_offset += item_height;
                *row_counter += 1;
                if expanded {
                    self.render_nodes_with_template(RenderNodesWithTemplateArgs { render, nodes: &node.children, depth: depth + 1, y_offset, row_counter, item_height, path_acc, range });
                }
                path_acc.pop();
                continue;
            }
            if *row_counter >= range.end {
                // 行号随深度优先单调递增 ⇒ 本行之后（含所有兄弟与祖先的兄弟）都在视口之下，整层收尾。
                path_acc.pop();
                return;
            }

            let is_hovered = self.hovered_row_index == Some(*row_counter);
            let is_selected = self.selected_path.as_ref()
                .is_some_and(|p| self.path_matches_current(p, node));

            let key = node.data.key();
            let display = node.data.display_value();
            let has_children = node.data.has_children();
            let is_expanded = expanded;
            let checked = node.checked;
            let indeterminate = node.indeterminate;

            self.render_item_with_template(RenderItemWithTemplateArgs { render, template, item_x: self.x, item_y: *y_offset, item_w: self.width, item_h: item_height, depth, is_hovered, is_selected, index: *row_counter, key: &key, display_value: &display, has_children, is_expanded, checked, indeterminate, node_data: &*node.data });

            *y_offset += item_height;
            *row_counter += 1;

            if expanded {
                self.render_nodes_with_template(RenderNodesWithTemplateArgs { render, nodes: &node.children, depth: depth + 1, y_offset, row_counter, item_height, path_acc, range });
            }
            path_acc.pop();
        }
    }

    /// 默认无模板渲染。`count` = 可见行总数（由 `render` 算好一次，滚动条共用）。
    fn render_default(&self, render: &mut dyn Render, count: usize) {
        let range = self.visible_row_range(count, self.row_height);
        let mut y_offset = self.y - self.scroll_offset;
        let mut row_counter = 0usize;
        let mut path: Vec<usize> = Vec::new();
        self.render_nodes_default(RenderNodesDefaultArgs { render, nodes: &self.roots, depth: 0, y_offset: &mut y_offset, row_counter: &mut row_counter, path_acc: &mut path, range: &range });
    }

    fn render_nodes_default(&self, args: RenderNodesDefaultArgs<'_>) {
    let RenderNodesDefaultArgs { render, nodes, depth, y_offset, row_counter, path_acc, range } = args;
        for (i, node) in nodes.iter().enumerate() {
            path_acc.push(i);
            // 被过滤隐藏的节点：不占行、不计数、不下钻
            if !self.is_path_visible(path_acc) {
                path_acc.pop();
                continue;
            }
            let expanded = self.is_effectively_expanded(node, path_acc);
            // 视口裁剪：与模板路径同一份区间判据，两套递归不得各写一份口径。
            if *row_counter < range.start {
                let rows = self.subtree_visible_count(node, path_acc);
                if *row_counter + rows <= range.start {
                    // 一次乘到位：与命中侧的 `self.y + row × pitch − offset` 同形
                    // （逐行 `+= pitch` 在深滚处会因浮点累加漂移而与命中行错开半像素）。
                    *y_offset += rows as f32 * self.row_height;
                    *row_counter += rows;
                    path_acc.pop();
                    continue;
                }
                *y_offset += self.row_height;
                *row_counter += 1; // 先占位再下钻：与绘制分支同序（理由见模板路径的注释）
                if expanded {
                    self.render_nodes_default(RenderNodesDefaultArgs { render, nodes: &node.children, depth: depth + 1, y_offset, row_counter, path_acc, range });
                }
                path_acc.pop();
                continue;
            }
            if *row_counter >= range.end {
                path_acc.pop();
                return;
            }

            let is_hovered = self.hovered_row_index == Some(*row_counter);
            let is_selected = self.selected_path.as_ref()
                .is_some_and(|p| self.path_matches_current(p, node));

            let icon_path = Tree::node_icon_path(&*node.data);
            self.render_item_default(RenderItemDefaultArgs { render, item_y: *y_offset, depth, is_hovered, is_selected, _key: &node.data.key(), display_value: &node.data.display_value(), has_children: node.data.has_children(), is_expanded: expanded, checked: node.checked, indeterminate: node.indeterminate, icon: icon_path.as_deref() });

            *y_offset += self.row_height;
            *row_counter += 1;

            if expanded {
                self.render_nodes_default(RenderNodesDefaultArgs { render, nodes: &node.children, depth: depth + 1, y_offset, row_counter, path_acc, range });
            }
            path_acc.pop();
        }
    }
}

// ======================== 7. Clickable trait 实现 ========================

impl Clickable for Tree {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== 8. Hoverable trait 实现 ========================

impl Hoverable for Tree {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let old_row = self.hovered_row_index;
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_row_index = None;
        } else {
            let relative_y = my - self.y + self.scroll_offset;
            let row_index = (relative_y / self.row_height.max(f32::EPSILON)).floor() as usize;
            let visible_count = self.visible_count();
            self.hovered_row_index = if row_index < visible_count { Some(row_index) } else { None };
        }
        if old_row != self.hovered_row_index {
            self.hover_damage.set(None);
            if crate::component::widget::widget_trait::c3_hover_clip_enabled()
                && !self.is_dragging_scrollbar
                && !self.scroll_anim_active()
            {
                self.hover_damage.set(self.hover_damage_rect(old_row));
            }
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_row_index.is_some()
    }
}

// ======================== 9. 单元测试 ========================

#[cfg(test)]
include!("../../../core_tests/component/widget/tree.rs");
