//! 表格控件模块
//!
//! 仿照 Tree 组件实现的表格控件，支持：
//! - 表格数据绑定（泛型 TableItemData trait）
//! - 模板布局渲染（TableRowLayout，支持 HLayout/Label/Button 等子组件）
//! - 列定义（TableColumn：字段名、标题、宽度、对齐方式）
//! - 点击回调返回 (key: String, value: ItemValue)
//! - 子组件点击事件（如模板中 Button 的 @click 回调）
//! - 悬停高亮、选中状态、垂直/水平滚动条
//! - 排序功能（点击表头列排序）
//! - 主题颜色（非硬编码）

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::widget_trait::{Widget, Clickable};
use crate::component::widget::list::FieldGettable;
use crate::operation::hoverable::Hoverable;

use huiyu_gui_common::value::{Value, ItemValue};

use crate::component::widget::common::Alignment;

// ======================== 1. 数据接口 ========================

/// 表格行数据项的统一访问接口
///
/// 类似 Tree 的 TreeItemData，但不包含 children（表格无层级结构）
pub trait TableItemData: Send + Sync + 'static {
    /// 获取行的唯一标识键（用于点击回调时识别行）
    fn key(&self) -> String;

    /// 按字段名获取值，返回字符串表示（用于模板渲染 {{field}} 和列数据绑定）
    fn get_value(&self, field_name: &str) -> Option<String>;

    /// 获取默认显示值（当模板中未指定字段名时使用）
    fn display_value(&self) -> String;

    /// 按字段名设置值（用于双击编辑后写回数据），默认不做任何操作
    fn set_value(&mut self, _field_name: &str, _value: &str) {}

    /// 将自身 clone 为 Box<dyn Any>，用于回调传参时 downcast 为具体类型
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync>;

    /// 将自身 clone 为 Box<dyn TableItemData>，用于缓存
    fn clone_box(&self) -> Box<dyn TableItemData>;
}

use std::sync::RwLock;
use std::sync::Arc;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// 从 &dyn Any 按字段名读取值的函数类型（用于 {{field_name}} 模板插值）
type AnyGetFieldFn = fn(&dyn std::any::Any, &str) -> Option<String>;

/// 从 &dyn Any 克隆为 Box<dyn Any> 的函数类型（用于 AnyTableItemData::clone_any 返回实际类型）
type AnyCloneFn = fn(&dyn std::any::Any) -> Option<Box<dyn std::any::Any + Send + Sync>>;

/// 全局字段读取注册表（按字段名读取任意字段值，用于模板 {{field_name}} 插值）
static TABLE_ITEM_FIELD_GETTERS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyGetFieldFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 全局克隆注册表（从 &dyn Any 克隆为 Box<dyn Any>，保留实际类型）
static TABLE_ITEM_CLONE_FNS: once_cell::sync::Lazy<RwLock<HashMap<std::any::TypeId, AnyCloneFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册按字段名读取函数（由 FieldAccessor 宏自动调用，用于模板 {{field_name}} 插值）
pub fn register_table_item_field_getter<T: 'static>(getter: AnyGetFieldFn) {
    let type_id = std::any::TypeId::of::<T>();
    let mut registry = TABLE_ITEM_FIELD_GETTERS.write().unwrap();
    registry.insert(type_id, getter);
}

/// 注册克隆函数（由 FieldAccessor 宏自动调用，用于 AnyTableItemData::clone_any 返回实际类型）
pub fn register_table_item_clone_fn<T: Clone + Send + Sync + 'static>() {
    let type_id = std::any::TypeId::of::<T>();
    let mut registry = TABLE_ITEM_CLONE_FNS.write().unwrap();
    registry.insert(type_id, |any: &dyn std::any::Any| {
        any.downcast_ref::<T>().map(|v| Box::new(v.clone()) as Box<dyn std::any::Any + Send + Sync>)
    });
}

/// 从 &dyn Any 按字段名读取值（用于模板 {{field_name}} 插值）
fn try_get_field_from_any(any: &dyn std::any::Any, field_name: &str) -> Option<String> {
    let type_id = any.type_id();
    let registry = TABLE_ITEM_FIELD_GETTERS.read().unwrap();
    if let Some(getter) = registry.get(&type_id) {
        getter(any, field_name)
    } else {
        None
    }
}

/// 从 &dyn Any 克隆为 Box<dyn Any>（保留实际类型，用于 AnyTableItemData::clone_any）
fn try_clone_from_any(any: &dyn std::any::Any) -> Option<Box<dyn std::any::Any + Send + Sync>> {
    let type_id = any.type_id();
    let registry = TABLE_ITEM_CLONE_FNS.read().unwrap();
    if let Some(clone_fn) = registry.get(&type_id) {
        clone_fn(any)
    } else {
        None
    }
}

/// 尝试将 Box<dyn Any + Send + Sync> 转为 Vec<Box<dyn TableItemData>>
/// 对于 Vec<T> 类型，将每个元素包装为 AnyTableItemData；对于单个 T 类型，包装为单元素 Vec
pub fn try_any_to_table_items(any: Box<dyn std::any::Any + Send + Sync>) -> Option<Vec<Box<dyn TableItemData>>> {
    // 尝试作为 Vec<Box<dyn Any>> 处理
    let result = any.downcast::<Vec<Box<dyn std::any::Any + Send + Sync>>>();
    match result {
        Ok(vec) => {
            let items: Vec<Box<dyn TableItemData>> = vec.into_iter()
                .map(|item| Box::new(AnyTableItemData::new(item)) as Box<dyn TableItemData>)
                .collect();
            Some(items)
        }
        Err(any) => {
            // 单个值包装为单元素 Vec
            let item: Box<dyn TableItemData> = Box::new(AnyTableItemData::new(any));
            Some(vec![item])
        }
    }
}

// 基础类型的 TableItemData 实现：key 为字符串表示
macro_rules! impl_table_item_for_primitive {
    ($($t:ty),*) => {
        $(
            impl TableItemData for $t {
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
                fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(self.clone()) }
            }
        )*
    };
}

impl_table_item_for_primitive!(bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char);

/// 为所有实现了 FieldGettable 的类型提供 TableItemData 的 blanket 实现
/// 使得用户自定义结构体可以直接作为表格行数据使用
impl<T> TableItemData for T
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

    fn clone_box(&self) -> Box<dyn TableItemData> {
        Box::new(self.clone())
    }
}

impl TableItemData for str {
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
    fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(self.to_string()) }
}

impl TableItemData for String {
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
    fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(self.clone()) }
}

/// 包装 Arc<dyn Any + Send + Sync> 实现 TableItemData
/// 用于从 View 字段（Vec<T>）通过 get_field_as_any_vec 传递数据到 Table
pub(crate) struct AnyTableItemData {
    /// 使用 Arc 内部存储，使得 clone_any 可以对任意类型都生效
    inner: std::sync::Arc<dyn std::any::Any + Send + Sync>,
}

impl AnyTableItemData {
    pub fn new(any: Box<dyn std::any::Any + Send + Sync>) -> Self {
        Self {
            inner: std::sync::Arc::from(any),
        }
    }
}

impl TableItemData for AnyTableItemData {
    fn key(&self) -> String {
        // 尝试通过全局注册表读取 key
        if let Some(value) = try_get_field_from_any(&*self.inner, "key") {
            return value;
        }
        if let Some(value) = try_get_field_from_any(&*self.inner, "id") {
            return value;
        }
        self.display_value()
    }

    fn get_value(&self, field_name: &str) -> Option<String> {
        // 优先使用通用字段读取注册表
        if let Some(value) = try_get_field_from_any(&*self.inner, field_name) {
            return Some(value);
        }
        // 回退
        match field_name {
            "key" | "id" => Some(self.key()),
            "name" | "label" | "title" | "value" => Some(self.display_value()),
            _ => None,
        }
    }

    fn display_value(&self) -> String {
        // 尝试通过全局注册表读取 display_value
        if let Some(display) = try_get_field_from_any(&*self.inner, "name") {
            return display;
        }
        if let Some(display) = try_get_field_from_any(&*self.inner, "label") {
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
        if let Some(cloned) = try_clone_from_any(&*self.inner) {
            return cloned;
        }
        // 未注册类型：使用 ArcAnyWrapper 包装
        let cloned_arc = self.inner.clone();
        Box::new(ArcAnyWrapper(cloned_arc))
    }

    fn clone_box(&self) -> Box<dyn TableItemData> {
        // 克隆 Arc（增加引用计数），然后包装为新的 AnyTableItemData
        let cloned_inner = self.inner.clone();
        Box::new(AnyTableItemData {
            inner: cloned_inner,
        })
    }
}

/// Arc 包装器，用于在 clone_any 中传递 Arc 引用
/// 调用方通过 downcast_ref::<ArcAnyWrapper>() 拿到 Arc，再 downcast 内部类型
#[allow(dead_code)]
#[derive(Clone)]
struct ArcAnyWrapper(std::sync::Arc<dyn std::any::Any + Send + Sync>);

// ======================== 2. 列定义 ========================

/// 表格列定义
#[derive(Clone)]
pub struct TableColumn {
    /// 字段名（用于数据绑定，对应 TableItemData::get_value(field)）
    pub field: String,
    /// 表头显示文本
    pub title: String,
    /// 列宽度（像素）
    pub width: f32,
    /// 文本对齐方式
    pub align: Alignment,
    /// 是否可编辑（双击进入编辑模式）
    pub editable: bool,
    /// 枚举选项：非空时该列为下拉选择列，编辑时弹出选项列表而非自由文本
    pub options: Vec<String>,
    /// 单元格自定义模板（来自 DSL 中 `Column { ... }` 的子节点，如 Label/Button/Image）。
    /// 非空时该列每格按模板横向布局渲染，取代默认的纯文本单元格。
    pub cell_template: Vec<Component>,
}

impl TableColumn {
    pub fn new(field: &str, title: &str, width: f32) -> Self {
        Self {
            field: field.to_string(),
            title: title.to_string(),
            width,
            align: Alignment::Start,
            editable: false,
            options: Vec::new(),
            cell_template: Vec::new(),
        }
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }

    pub fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// 设为下拉选择列（枚举值选项）
    pub fn with_options(mut self, options: Vec<String>) -> Self {
        self.options = options;
        self
    }

    /// 设置单元格自定义模板（Column 子节点集合）
    pub fn with_template(mut self, template: Vec<Component>) -> Self {
        self.cell_template = template;
        self
    }
}

// ======================== 2.5 单元格合并（span-method） ========================

/// span-method 回调入参，对应 Element UI 的 `{ row, column, rowIndex, columnIndex }`。
///
/// 通过引用间接携带这四个参数：`row` 为当前行数据、`column` 为当前列定义、
/// `row_index`/`col_index` 为当前单元格的下标。
pub struct SpanArgs<'a> {
    /// 当前行数据
    pub row: &'a dyn TableItemData,
    /// 当前列定义
    pub column: &'a TableColumn,
    /// 当前行下标（rowIndex）
    pub row_index: usize,
    /// 当前列下标（columnIndex）
    pub col_index: usize,
    /// 全量行数据：便于按相邻行取值分组，计算纵向合并（rowspan）。
    pub rows: &'a [Box<dyn TableItemData>],
    /// 读取任意单元格当前显示值的闭包（`(row_index, field) -> String`），
    /// 已计入表内编辑覆盖缓存——用它分组可让「编辑后同值」的行也正确合并。
    pub value_of: &'a dyn Fn(usize, &str) -> String,
}

/// 单元格合并计算函数：返回 `(rowspan, colspan)`；返回 `(0, 0)` 表示该格被上方/
/// 左侧的锚点覆盖（与 Element UI `span-method` 语义一致）。
pub type SpanMethodFn = fn(&SpanArgs) -> (usize, usize);

/// 全局 span-method 注册表（名字 → 纯函数）。DSL 里 `span-method: "名字"` 按名查找，
/// 与 `TABLE_ITEM_FIELD_GETTERS` 等注册表同构；用 `register_table_span_method` 登记。
static TABLE_SPAN_METHODS: once_cell::sync::Lazy<RwLock<HashMap<String, SpanMethodFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册一个命名 span-method，供 DSL `span-method: "名字"` 引用。
///
/// 一般在应用 `configure` 或视图 `on_create` 里调用一次即可。
pub fn register_table_span_method(name: &str, f: SpanMethodFn) {
    let mut map = TABLE_SPAN_METHODS.write().unwrap();
    map.insert(name.to_string(), f);
}

/// 单元格合并状态（渲染 / 命中测试内部使用）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum CellSpan {
    /// 普通单元格（1×1）
    Plain,
    /// 被合并覆盖：`owner` 为覆盖它的锚点 `(row, col)`
    Covered { owner: (usize, usize) },
    /// 合并锚点，占 `rs` 行 `cs` 列
    Anchor { rs: usize, cs: usize },
}

// ======================== 3. 点击回调类型 ========================

/// 表格行点击回调类型
///
/// 回调参数为 (key: String, value: ItemValue<Value>)
/// - key: 行的唯一标识（由 TableItemData::key() 提供）
/// - value: 行数据的泛型包装
pub type TableClickCallback = Box<dyn FnMut(String, ItemValue<Value>) + Send>;

// ======================== 4. 点击信息结构体 ========================

/// 表格行点击返回信息
#[derive(Clone, Debug)]
pub struct TableClickInfo {
    /// 被点击行的索引
    pub row_index: usize,
    /// 被点击列的索引
    pub col_index: usize,
    /// 被点击行的 key
    pub key: String,
    /// 如果点击了模板中的子组件（如 @click 的 Button），则为 handler 名
    pub child_handler: Option<String>,
}

// ======================== 5. Table 控件主体 ========================

/// 复选框绘制状态（用于首列选择列的表头/行复选框）
#[derive(Clone, Copy, PartialEq, Eq)]
enum CheckState {
    /// 未勾选
    Unchecked,
    /// 已勾选（显示勾）
    Checked,
    /// 部分勾选（indeterminate，显示短横线，仅用于表头全选）
    Indeterminate,
}

/// 表格控件结构体
///
/// 仿照 Tree 实现，支持数据绑定、模板布局、滚动、选择、排序，
/// 点击回调返回 (key, ItemValue) 而非索引。
pub struct Table {
    /// 表格控件的 x 坐标位置
    pub x: f32,
    /// 表格控件的 y 坐标位置
    pub y: f32,
    /// 表格控件的宽度
    pub width: f32,
    /// 表格控件的高度
    pub height: f32,

    /// 列定义
    columns: Vec<TableColumn>,

    /// 行数据
    data: Vec<Box<dyn TableItemData>>,

    /// 行布局模板（可选），来自 UI 文件中的 TableRowLayout 子定义
    row_layout_template: Option<Component>,

    /// 表头高度
    pub header_height: f32,
    /// 每行高度
    pub row_height: f32,

    /// 垂直滚动偏移量
    pub scroll_offset_y: f32,
    /// 水平滚动偏移量
    pub scroll_offset_x: f32,

    /// 当前选中的行索引
    pub selected_row: Option<usize>,
    /// 当前选中的列索引
    pub selected_col: Option<usize>,

    /// 当前悬停的行索引
    hovered_row: Option<usize>,
    /// 当前悬停的列索引
    hovered_col: Option<usize>,

    /// 表格控件是否获得焦点
    pub is_focused: bool,
    /// 是否处于按下状态
    pub is_pressed: bool,

    // 垂直滚动条拖动状态
    is_dragging_scrollbar_y: bool,
    scrollbar_drag_start_y: f32,
    scrollbar_drag_start_offset_y: f32,

    // 水平滚动条拖动状态
    is_dragging_scrollbar_x: bool,
    scrollbar_drag_start_x: f32,
    scrollbar_drag_start_offset_x: f32,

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

    /// 行点击回调
    click_callback: Option<TableClickCallback>,

    /// 排序列索引
    sort_column: Option<usize>,
    /// 排序方向（升序/降序）
    sort_ascending: bool,

    /// 正在编辑的行索引
    editing_row: Option<usize>,
    /// 正在编辑的列索引
    editing_col: Option<usize>,
    /// 编辑中的文本内容
    editing_text: String,
    /// 最近一次提交编辑的变更记录 (row, field, value)，供事件派发器读取后发出 @change
    pub last_committed: Option<(usize, String, String)>,
    /// 编辑覆盖缓存：(row_index, field) → 已提交的新值。
    /// 绑定的行数据多为不可变 Arc 或仅提供 getter 的 FieldGettable，`set_value` 无法真正写回，
    /// 故在表格内缓存已提交值；渲染单元格与再次进入编辑时优先读取该缓存，保证编辑后单元格
    /// 立即显示新值。重新设置数据（set_data* / clear_data）时清空。
    edit_overrides: HashMap<(usize, String), String>,
    /// 下拉选择列编辑时是否展开选项面板（当前编辑列为枚举列时置 true）
    pub dropdown_open: bool,

    /// 是否启用首列复选框（选择列）：为 true 时在表格最左侧固定绘制一列复选框，
    /// 表头复选框可一键全选 / 取消全选，行复选框切换该行勾选状态。
    pub selectable: bool,
    /// 首列复选框列宽（像素）
    pub checkbox_width: f32,
    /// 已勾选行的索引集合（对应 `data` 中下标）
    checked_rows: HashSet<usize>,

    /// span-method 回调的注册名（DSL `span-method: "名字"`）；为 None 时不合并。
    pub span_method: Option<String>,

    /// 列模板内 `Image` 子件的图标位图缓存：路径 → 已解码 RGBA，避免每帧每格重复解码。
    icon_cache: RefCell<HashMap<String, Arc<crate::common::asset_image::DecodedRgba>>>,
}

impl Table {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            columns: Vec::new(),
            data: Vec::new(),
            row_layout_template: None,
            header_height: 30.0,
            row_height: 30.0,
            scroll_offset_y: 0.0,
            scroll_offset_x: 0.0,
            selected_row: None,
            selected_col: None,
            hovered_row: None,
            hovered_col: None,
            is_focused: false,
            is_pressed: false,
            is_dragging_scrollbar_y: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset_y: 0.0,
            is_dragging_scrollbar_x: false,
            scrollbar_drag_start_x: 0.0,
            scrollbar_drag_start_offset_x: 0.0,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            clicked_bg_color: None,
            click_callback: None,
            sort_column: None,
            sort_ascending: true,
            editing_row: None,
            editing_col: None,
            editing_text: String::new(),
            last_committed: None,
            edit_overrides: HashMap::new(),
            dropdown_open: false,
            selectable: false,
            checkbox_width: 40.0,
            checked_rows: HashSet::new(),
            span_method: None,
            icon_cache: RefCell::new(HashMap::new()),
        }
    }

    // ========== 数据设置 ==========

    /// 重新绑定数据时退出编辑态并清空编辑覆盖缓存（行索引与数据已对应新集合）
    fn reset_edit_state_on_rebind(&mut self) {
        self.edit_overrides.clear();
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text = String::new();
        self.dropdown_open = false;
        // 勾选态按行下标存储，数据重新绑定后下标语义改变，需清空
        self.checked_rows.clear();
    }

    /// 设置表格数据，从泛型列表构建
    pub fn set_data<T: TableItemData + 'static>(&mut self, items: Vec<T>) {
        self.data = items.into_iter()
            .map(|item| Box::new(item) as Box<dyn TableItemData>)
            .collect();
        self.reset_edit_state_on_rebind();
        // 如果有排序列，重新排序
        if self.sort_column.is_some() {
            self.apply_sort();
        }
    }

    /// 从 Box<dyn TableItemData> 列表设置表格数据
    pub fn set_data_from_items(&mut self, items: Vec<Box<dyn TableItemData>>) {
        self.data = items;
        self.reset_edit_state_on_rebind();
        if self.sort_column.is_some() {
            self.apply_sort();
        }
    }

    /// 从 Box<dyn Any + Send + Sync> 列表设置表格数据
    /// 返回 true 表示设置成功
    pub fn set_data_any(&mut self, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        self.data = items.into_iter()
            .map(|item| {
                let any_table_item = AnyTableItemData::new(item);
                Box::new(any_table_item) as Box<dyn TableItemData>
            })
            .collect();
        self.reset_edit_state_on_rebind();
        if self.sort_column.is_some() {
            self.apply_sort();
        }
        true
    }

    /// 清空所有数据
    pub fn clear_data(&mut self) {
        self.data.clear();
        self.reset_edit_state_on_rebind();
        self.selected_row = None;
        self.selected_col = None;
    }

    /// 获取行数
    pub fn get_row_count(&self) -> usize {
        self.data.len()
    }

    /// 获取列数
    pub fn get_col_count(&self) -> usize {
        self.columns.len()
    }

    /// 获取列定义
    pub fn get_columns(&self) -> &[TableColumn] {
        &self.columns
    }

    // ========== 列管理 ==========

    /// 添加列定义
    pub fn add_column(&mut self, field: &str, title: &str, width: f32) {
        self.columns.push(TableColumn::new(field, title, width));
    }

    /// 添加带对齐方式的列定义
    pub fn add_column_with_align(&mut self, field: &str, title: &str, width: f32, align: Alignment) {
        self.columns.push(TableColumn::new(field, title, width).with_alignment(align));
    }

    /// 添加带编辑属性的列定义
    pub fn add_column_with_editable(&mut self, field: &str, title: &str, width: f32, editable: bool) {
        self.columns.push(TableColumn::new(field, title, width).with_editable(editable));
    }

    /// 添加列定义（可指定下拉枚举选项）
    /// options 非空时该列为下拉选择列。
    pub fn add_column_full(&mut self, field: &str, title: &str, width: f32, editable: bool, options: Vec<String>) {
        self.columns.push(
            TableColumn::new(field, title, width)
                .with_editable(editable)
                .with_options(options),
        );
    }

    /// 添加列定义（附带单元格自定义模板）：template 为该列每格按横向布局渲染的子组件集合。
    pub fn add_column_with_template(
        &mut self,
        field: &str,
        title: &str,
        width: f32,
        editable: bool,
        options: Vec<String>,
        template: Vec<Component>,
    ) {
        self.columns.push(
            TableColumn::new(field, title, width)
                .with_editable(editable)
                .with_options(options)
                .with_template(template),
        );
    }

    /// 设置行布局模板（从 UI 文件的 TableRowLayout 解析而来）
    pub fn set_row_layout_template(&mut self, template: Component) {
        self.row_layout_template = Some(template);
    }

    /// 设置表级可编辑属性：为 true 时让所有列变为可编辑（等价于 DSL 中 Table 的 editable: true）
    pub fn set_editable(&mut self, editable: bool) {
        if editable {
            for col in self.columns.iter_mut() {
                col.editable = true;
            }
        }
    }

    // ========== 回调设置 ==========

    /// 设置行点击回调
    ///
    /// 回调签名为 FnMut(String, ItemValue<Value>)
    /// - key: 被点击行的唯一标识
    /// - value: 行数据的泛型包装（包装为 ItemValue 枚举）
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

    /// 设置表头高度
    pub fn set_header_height(&mut self, height: f32) {
        self.header_height = height;
    }

    // ========== 选中查询 ==========

    /// 获取选中行的 key
    pub fn get_selected_key(&self) -> Option<String> {
        self.selected_row.and_then(|row| {
            self.data.get(row).map(|item| item.key())
        })
    }

    /// 获取选中行的 display_value
    pub fn get_selected_display_value(&self) -> Option<String> {
        self.selected_row.and_then(|row| {
            self.data.get(row).map(|item| item.display_value())
        })
    }

    /// 获取选中行数据的 clone（作为 Box<dyn Any>）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.selected_row.and_then(|row| {
            self.data.get(row).map(|item| item.clone_any())
        })
    }

    // ========== 可见行计算 ==========

    /// 获取可见行数（不含表头）
    #[allow(dead_code)]
    fn visible_count(&self) -> usize {
        self.data.len()
    }

    /// 计算所有列的总宽度（含选择列 gutter，与渲染起点 first_col_x 保持一致）
    fn total_content_width(&self) -> f32 {
        self.gutter() + self.columns.iter().map(|c| c.width).sum::<f32>()
    }

    /// 列宽自适应填充：当各列固定宽度之和小于表格可用宽度时，按比例把剩余宽度分摊到每一列，
    /// 使列恰好铺满表格容器，避免右侧留出一大片空白（数据看起来「位置不对」）。
    /// 仅在不会触发横向滚动（列总宽 < 表宽）时拉伸；列总宽 >= 表宽时保持原样，交由横向滚动处理。
    /// 在 create_widget 解析完列后调用一次，把结果烘焙进 `col.width`，
    /// 使渲染与命中测试（均读取 `col.width`）自动保持一致。
    pub fn balance_column_widths(&mut self, table_width: f32) {
        if self.columns.is_empty() || table_width <= 0.0 {
            return;
        }
        // 可用宽度需扣除选择列 gutter（复选框列），否则列会铺到复选框下方
        let avail = (table_width - self.gutter()).max(0.0);
        let total: f32 = self.columns.iter().map(|c| c.width).sum();
        if total > 0.0 && total < avail {
            let scale = avail / total;
            for col in self.columns.iter_mut() {
                col.width *= scale;
            }
        }
    }

    /// 最大垂直滚动偏移量
    fn get_max_scroll_offset_y(&self) -> f32 {
        let total_height = self.data.len() as f32 * self.row_height;
        let available_height = self.height - self.header_height;
        if total_height > available_height {
            total_height - available_height
        } else {
            0.0
        }
    }

    /// 最大水平滚动偏移量
    #[allow(dead_code)]
    fn get_max_scroll_offset_x(&self) -> f32 {
        let total_width = self.total_content_width();
        if total_width > self.width {
            total_width - self.width
        } else {
            0.0
        }
    }

    /// 滚动指定像素量（垂直）
    pub fn scroll_by(&mut self, delta_y: f32) {
        let max_offset = self.get_max_scroll_offset_y();
        self.scroll_offset_y = (self.scroll_offset_y - delta_y).max(0.0).min(max_offset);
    }

    /// 重建（resize/reload）后恢复垂直滚动位置：按新行高/行数与高度下的可滚范围钳制。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset_y = offset.clamp(0.0, self.get_max_scroll_offset_y());
    }

    // ========== 排序 ==========

    /// 按指定列排序
    fn sort_by_column(&mut self, col_index: usize) {
        if col_index >= self.columns.len() {
            return;
        }

        if let Some(sort_col) = self.sort_column {
            if sort_col == col_index {
                self.sort_ascending = !self.sort_ascending;
            } else {
                self.sort_column = Some(col_index);
                self.sort_ascending = true;
            }
        } else {
            self.sort_column = Some(col_index);
            self.sort_ascending = true;
        }

        self.apply_sort();
    }

    /// 应用当前排序设置
    fn apply_sort(&mut self) {
        if let Some(col_idx) = self.sort_column {
            if col_idx >= self.columns.len() {
                return;
            }
            let field = self.columns[col_idx].field.clone();
            let ascending = self.sort_ascending;
            self.data.sort_by(|a, b| {
                let va = a.get_value(&field).unwrap_or_default();
                let vb = b.get_value(&field).unwrap_or_default();
                if ascending {
                    va.cmp(&vb)
                } else {
                    vb.cmp(&va)
                }
            });
        }
    }

    // ========== 模板辅助方法 ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        component.attributes.get(key).and_then(|v| match v {
            AttrValue::Number(n, unit) => {
                let unit_str = unit.as_deref();
                Some(match unit_str {
                    Some("hx") => *n,
                    Some("dp") => n * 96.0 / 160.0,
                    Some("pt") => n * 96.0 / 72.0,
                    Some("px") => *n,
                    _ => *n,
                })
            }
            _ => None,
        })
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        matches!(component.attributes.get(key), Some(AttrValue::MatchParent))
    }

    /// 解析模板文本中的变量插值（支持数据项字段值）
    fn resolve_template_with_data(&self, text: &str, index: usize, key: &str, display_value: &str, row_data: &dyn TableItemData) -> String {
        let mut result = text.to_string();
        result = result.replace("$index", &index.to_string());
        result = result.replace("{{index}}", &index.to_string());
        result = result.replace("$key", key);
        result = result.replace("{{key}}", key);
        result = result.replace("$name", display_value);
        result = result.replace("{{name}}", display_value);

        // 处理 {{field_name}} 形式的字段插值
        while let Some(start) = result.find("{{") {
            if let Some(end) = result[start + 2..].find("}}") {
                let field_name = &result[start + 2..start + 2 + end];
                // 跳过已处理的内置变量
                if field_name == "index" || field_name == "key" || field_name == "name" {
                    break;
                }
                let replacement = self.edit_overrides.get(&(index, field_name.to_string()))
                    .cloned()
                    .or_else(|| row_data.get_value(field_name))
                    .unwrap_or_default();
                result = format!("{}{}{}", &result[..start], replacement, &result[start + 2 + end + 2..]);
            } else {
                break;
            }
        }

        result
    }

    /// 计算 HLayout 中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        let mut positions = Vec::new();
        let mut x_offset = 0.0f32;
        let mut match_parent_count = 0usize;

        for child in &layout.children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else {
                let w = self.get_attr_px(child, "width").unwrap_or(80.0);
                x_offset += w;
            }
        }

        let remaining_width = (item_w - x_offset).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        let mut x_offset = 0.0f32;
        for child in &layout.children {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else {
                self.get_attr_px(child, "width").unwrap_or(80.0)
            };
            let _h = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            positions.push((item_x + x_offset, item_y, w, child));
            x_offset += w;
        }
        positions
    }

    // ========== 模板渲染方法 ==========

    /// 渲染 Label 组件
    fn render_label_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        index: usize,
        key: &str,
        display_value: &str,
        row_data: &dyn TableItemData,
    ) {
        let theme = crate::theme::get_theme();
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "$name".to_string());
        let text = self.resolve_template_with_data(&raw_text, index, key, display_value, row_data);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_item_text_color);

        let h_align = component.attributes.get("h-align")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                _ => None,
            });

        // 以真实测量宽度定位（旧实现按 len()*字号*0.6 估算，CJK 失真致居中/右对齐错位）
        let text_width = self.measure_width(&*render, &text, font_size);
        let text_x = match h_align.as_deref() {
            Some("center") => x + (width - text_width) / 2.0,
            Some("right") => x + width - text_width - 8.0,
            _ => x + 8.0,
        };

        let text_y = y + (height - font_size) / 2.0;

        // 可选标签底色：配置 background-color 时按文本宽度绘制一枚圆角胶囊（Tag 观感）
        let bg = component.attributes.get("background-color")
            .or(component.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));
        if let Some(bg_color) = bg {
            let hpad = self.get_attr_px(component, "padding").unwrap_or(10.0);
            let radius = self.get_attr_px(component, "border-radius")
                .or_else(|| self.get_attr_px(component, "radius"))
                .unwrap_or(4.0);
            let tag_w = text_width + hpad * 2.0;
            let tag_h = (font_size + 12.0).min(height);
            let tag_x = text_x - hpad;
            let tag_y = y + (height - tag_h) / 2.0;
            let tag_rect = Rectangle::new_with_radius(
                tag_x as i32,
                tag_y as i32,
                tag_w as i32,
                tag_h as i32,
                Radius::new_with_same(Unit::Px(radius.max(0.0) as i32)),
            );
            let tag_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(tag_rect, tag_attr)));
        }

        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    /// 渲染 Button 组件
    fn render_button_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        index: usize,
        key: &str,
        display_value: &str,
        is_hovered: bool,
        row_data: &dyn TableItemData,
    ) {
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = self.resolve_template_with_data(&raw_text, index, key, display_value, row_data);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let bg_color = if is_hovered {
            component.attributes.get("hover-background-color")
                .or(component.attributes.get("background-color"))
                .or(component.attributes.get("background"))
                .and_then(|v| match v {
                    AttrValue::Color(c) => Some(c.clone()),
                    _ => None,
                })
                .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
                .unwrap_or(theme.list_button_bg_hover)
        } else {
            component.attributes.get("background-color")
                .or(component.attributes.get("background"))
                .and_then(|v| match v {
                    AttrValue::Color(c) => Some(c.clone()),
                    _ => None,
                })
                .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
                .unwrap_or(theme.list_button_bg_normal)
        };

        let text_color = if is_hovered {
            component.attributes.get("hover-color")
                .or(component.attributes.get("color"))
                .and_then(|v| match v {
                    AttrValue::Color(c) => Some(c.clone()),
                    _ => None,
                })
                .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
                .unwrap_or(theme.list_button_text_hover)
        } else {
            component.attributes.get("color")
                .and_then(|v| match v {
                    AttrValue::Color(c) => Some(c.clone()),
                    _ => None,
                })
                .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
                .unwrap_or(theme.list_button_text_normal)
        };

        // 按钮背景（支持圆角与描边：朴素按钮 = 浅底 + 边框；危险按钮 = 纯色底）
        let radius = self.get_attr_px(component, "border-radius")
            .or_else(|| self.get_attr_px(component, "radius"))
            .unwrap_or(0.0);
        let border_width = self.get_attr_px(component, "border-width").unwrap_or(0.0);
        let border_color = component.attributes.get("border-color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));

        let rect = if radius > 0.0 {
            Rectangle::new_with_radius(
                x as i32, y as i32, width as i32, height as i32,
                Radius::new_with_same(Unit::Px(radius as i32)),
            )
        } else {
            Rectangle::new(x as i32, y as i32, width as i32, height as i32)
        };
        let mut draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        if border_width > 0.0 {
            if let Some(bc) = border_color {
                draw_attr = draw_attr.stroke_attr(StrokeAttr::new().line_width(border_width as u32).color_style(ColorStyle::Color(bc)));
            }
        }
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本居中（真实测量宽度）
        let text_width = self.measure_width(&*render, &text, font_size);
        let text_x = x + (width - text_width) / 2.0;
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    // ========== 列单元格自定义模板 ==========

    /// 计算某列单元格模板内各子组件在单元格矩形 [cell_x, cell_w] 内的横向排布：
    /// 返回 `(子件 x, 子件宽, 子件)`。固定宽度按 `width` 取值，`match_parent` 均分剩余；
    /// 子件之间留 `space`（默认 6px）间隙，内容区左右各留 8px 内边距。
    fn cell_child_positions<'a>(
        &self,
        children: &'a [Component],
        cell_x: f32,
        cell_w: f32,
    ) -> Vec<(f32, f32, &'a Component)> {
        let pad = 8.0f32;
        let gap = children
            .first()
            .and_then(|c| self.get_attr_px(c, "space"))
            .unwrap_or(6.0);
        let avail = (cell_w - pad * 2.0).max(0.0);

        let mut fixed = 0.0f32;
        let mut mp_count = 0usize;
        for c in children {
            if self.is_match_parent(c, "width") {
                mp_count += 1;
            } else {
                fixed += self.get_attr_px(c, "width").unwrap_or(80.0);
            }
        }
        let gaps = gap * children.len().saturating_sub(1) as f32;
        let mp_w = if mp_count > 0 {
            ((avail - fixed - gaps).max(0.0)) / mp_count as f32
        } else {
            0.0
        };

        let mut x = cell_x + pad;
        let mut out = Vec::with_capacity(children.len());
        for c in children {
            let w = if self.is_match_parent(c, "width") {
                mp_w
            } else {
                self.get_attr_px(c, "width").unwrap_or(80.0)
            };
            out.push((x, w, c));
            x += w + gap;
        }
        out
    }

    /// 用列模板渲染一个单元格：横向排布子件（Label/Button/Image），各自垂直居中于单元格。
    fn render_cell_template(
        &self,
        render: &mut dyn Render,
        children: &[Component],
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        index: usize,
        key: &str,
        display_value: &str,
        is_hovered: bool,
        row_data: &dyn TableItemData,
    ) {
        let positions = self.cell_child_positions(children, x, width);
        for (cx, cw, child) in positions {
            let ch = self
                .get_attr_px(child, "height")
                .filter(|h| *h > 0.0)
                .unwrap_or((height - 12.0).max(16.0))
                .min(height);
            let cy = y + (height - ch) / 2.0;
            match child.tag.as_str() {
                "Label" | "Text" => {
                    self.render_label_at(render, child, cx, cy, cw, ch, index, key, display_value, row_data);
                }
                "Button" => {
                    self.render_button_at(render, child, cx, cy, cw, ch, index, key, display_value, is_hovered, row_data);
                }
                "Image" => {
                    self.render_image_at(render, child, cx, cy, cw, ch, index, key, display_value, row_data);
                }
                _ => {}
            }
        }
    }

    /// 渲染列模板内的 `Image` 子件（图标）。`src` 支持 `{{field}}` 插值；位图经 `icon_cache`
    /// 缓存，避免每帧每格重复解码。按 Contain 等比缩放并在槽内居中。
    fn render_image_at(
        &self,
        render: &mut dyn Render,
        component: &Component,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        index: usize,
        key: &str,
        display_value: &str,
        row_data: &dyn TableItemData,
    ) {
        let raw_src = component.attributes.get("src")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let path = self.resolve_template_with_data(&raw_src, index, key, display_value, row_data);
        if path.is_empty() {
            return;
        }

        let decoded = {
            let mut cache = self.icon_cache.borrow_mut();
            if let Some(d) = cache.get(&path) {
                Some(Arc::clone(d))
            } else {
                crate::common::asset_image::load_rgba(&path).map(|d| {
                    let arc = Arc::new(d);
                    cache.insert(path.clone(), Arc::clone(&arc));
                    Arc::clone(&arc)
                })
            }
        };
        let decoded = match decoded {
            Some(d) => d,
            None => return,
        };

        let iw = decoded.width as f32;
        let ih = decoded.height as f32;
        if iw <= 0.0 || ih <= 0.0 {
            return;
        }
        let scale = (width / iw).min(height / ih);
        let dw = iw * scale;
        let dh = ih * scale;
        let dx = x + (width - dw) / 2.0;
        let dy = y + (height - dh) / 2.0;
        let img = ImageData::new(Arc::clone(&decoded.data), decoded.width, decoded.height, dx, dy, dw, dh);
        render.draw_shape(Shape::Image(img));
    }

    // ========== 鼠标交互 ==========

    /// 处理鼠标按下事件
    ///
    /// 返回被点击行的 Some(TableClickInfo)，
    /// 如果使用了模板且点击了子组件（如 Button），额外返回 handler 名
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> Option<TableClickInfo> {
        // 下拉选项面板优先：命中选项→选中并提交；点击面板外其他区域→先提交关闭再继续常规处理
        if self.dropdown_open {
            if let Some(idx) = self.dropdown_option_index(mx, my) {
                if let Some(col) = self.editing_col {
                    if let Some(opt) = self.columns[col].options.get(idx).cloned() {
                        self.editing_text = opt;
                        self.commit_edit();
                    }
                }
                return None;
            }
            if !self.is_point_on_scrollbar_y(mx, my) && !self.is_point_on_scrollbar_x(mx, my) {
                self.commit_edit();
            }
        }

        // 检查是否点击了垂直滚动条
        if self.is_point_on_scrollbar_y(mx, my) {
            self.is_dragging_scrollbar_y = true;
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset_y = self.scroll_offset_y;
            return None;
        }

        // 检查是否点击了水平滚动条
        if self.is_point_on_scrollbar_x(mx, my) {
            self.is_dragging_scrollbar_x = true;
            self.scrollbar_drag_start_x = mx;
            self.scrollbar_drag_start_offset_x = self.scroll_offset_x;
            return None;
        }

        // 检查是否在表格范围内
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        // 选择列 gutter 命中：表头切换全选，行切换该行勾选；不触发排序/选中/编辑，也不派发 @click
        if self.gutter_hit(mx) {
            if my <= self.y + self.header_height {
                self.toggle_all();
            } else {
                let relative_y = my - self.y - self.header_height + self.scroll_offset_y;
                let row_index = (relative_y / self.row_height).floor() as usize;
                if row_index < self.data.len() {
                    self.toggle_row_checked(row_index);
                }
            }
            return None;
        }

        // 检查是否点击了表头
        if my >= self.y && my <= self.y + self.header_height {
            let mut x_offset = self.first_col_x();
            for (i, col) in self.columns.iter().enumerate() {
                if mx >= x_offset && mx <= x_offset + col.width {
                    self.sort_by_column(i);
                    return Some(TableClickInfo {
                        row_index: 0,
                        col_index: i,
                        key: String::new(),
                        child_handler: None,
                    });
                }
                x_offset += col.width;
            }
            return None;
        }

        // 计算点击的行索引
        let relative_y = my - self.y - self.header_height + self.scroll_offset_y;
        let row_index = (relative_y / self.row_height).floor() as usize;

        if row_index >= self.data.len() {
            return None;
        }

        // 计算点击的列索引
        let mut col_index = 0usize;
        let mut x_offset = self.first_col_x();
        for (i, col) in self.columns.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + col.width {
                col_index = i;
                break;
            }
            x_offset += col.width;
        }

        // span-method：命中被覆盖格时，归并到覆盖它的锚点列
        if let Some(f) = self.span_fn() {
            let grid = self.build_span_grid(f);
            if let Some(CellSpan::Covered { owner }) = grid.get(row_index).and_then(|r| r.get(col_index)) {
                col_index = owner.1;
            }
        }

        self.selected_row = Some(row_index);
        self.selected_col = Some(col_index);

        let key = self.data[row_index].key();

        // 检查是否点击了模板中的子组件
        let child_handler = self.get_clicked_child(mx, my, row_index, col_index);

        // 触发回调
        let cb_key = key.clone();
        let cb_value = self.data.get(row_index)
            .map(|item| ItemValue::Value(Value::String(item.display_value())));

        if let (Some(ref mut cb), Some(val)) = (self.click_callback.as_mut(), cb_value) {
            cb(cb_key, val);
        }

        Some(TableClickInfo {
            row_index,
            col_index,
            key,
            child_handler,
        })
    }

    /// 处理双击事件：如果双击的列可编辑，进入编辑模式
    pub fn handle_mouse_dbclick(&mut self, mx: f32, my: f32) {
        // 如果已在编辑中，先确认编辑
        if self.editing_row.is_some() {
            self.commit_edit();
        }

        // 不在表格范围内
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return;
        }

        // 选择列 gutter：复选框点击不进入编辑
        if self.gutter_hit(mx) {
            return;
        }

        // 不在数据行区域
        if my <= self.y + self.header_height {
            return;
        }

        // 计算行索引
        let relative_y = my - self.y - self.header_height + self.scroll_offset_y;
        let row_index = (relative_y / self.row_height).floor() as usize;
        if row_index >= self.data.len() {
            return;
        }

        // 计算列索引
        let mut col_index = 0usize;
        let mut x_offset = self.first_col_x();
        for (i, col) in self.columns.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + col.width {
                col_index = i;
                break;
            }
            x_offset += col.width;
        }

        // 检查该列是否可编辑
        // span-method：命中被覆盖格 → 归并到其锚点；锚点/普通格 → 直接编辑该格
        let mut edit_row = row_index;
        let mut edit_col = col_index;
        if let Some(f) = self.span_fn() {
            let grid = self.build_span_grid(f);
            if let Some(cell) = grid.get(row_index).and_then(|r| r.get(col_index)) {
                if let CellSpan::Covered { owner } = *cell {
                    edit_row = owner.0;
                    edit_col = owner.1;
                }
            }
        }

        if edit_row < self.data.len()
            && edit_col < self.columns.len()
            && self.columns[edit_col].editable
        {
            let cell_text = self.cell_text(edit_row, &self.columns[edit_col].field, &*self.data[edit_row]);
            self.editing_row = Some(edit_row);
            self.editing_col = Some(edit_col);
            self.editing_text = cell_text;
            // 枚举列（options 非空）：展开下拉选项面板；否则为自由文本编辑
            self.dropdown_open = !self.columns[edit_col].options.is_empty();
        }
    }

    /// 读取单元格显示文本：优先返回编辑覆盖缓存中的已提交值，
    /// 否则回退到行数据自身的 get_value(field)，再回退到 display_value。
    fn cell_text(&self, row_idx: usize, field: &str, row_data: &dyn TableItemData) -> String {
        if let Some(v) = self.edit_overrides.get(&(row_idx, field.to_string())) {
            return v.clone();
        }
        row_data.get_value(field).unwrap_or_else(|| row_data.display_value())
    }

    /// 确认编辑，将编辑文本写回数据
    pub fn commit_edit(&mut self) {
        if let (Some(row), Some(col)) = (self.editing_row, self.editing_col) {
            if row < self.data.len() && col < self.columns.len() {
                let field = self.columns[col].field.clone();
                let value = self.editing_text.clone();
                self.data[row].set_value(&field, &value);
                // 绑定数据多为不可变 Arc / 仅提供 getter 的 FieldGettable，set_value 常为空操作，
                // 故在表格内缓存已提交值，渲染与再次编辑时优先读取，确保编辑后单元格立即显示新值。
                self.edit_overrides.insert((row, field.clone()), value.clone());
                self.last_committed = Some((row, field, value));
            }
        }
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text = String::new();
        self.dropdown_open = false;
    }

    /// 取出并清空最近一次编辑提交记录（供事件派发器读取以发出 @change）
    pub fn take_last_committed(&mut self) -> Option<(usize, String, String)> {
        self.last_committed.take()
    }

    /// 取消编辑
    pub fn cancel_edit(&mut self) {
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text = String::new();
        self.dropdown_open = false;
    }

    /// 处理编辑状态下的键盘输入
    pub fn handle_edit_key(&mut self, key: &str) -> bool {
        if self.editing_row.is_none() {
            return false;
        }

        match key {
            "Enter" => {
                self.commit_edit();
                true
            }
            "Escape" => {
                self.cancel_edit();
                true
            }
            "Backspace" if !self.dropdown_open => {
                self.editing_text.pop();
                true
            }
            "Delete" if !self.dropdown_open => {
                self.editing_text.clear();
                true
            }
            // 下拉枚举列：↑/↓ 在选项间移动高亮，Enter 提交
            "ArrowDown" | "ArrowUp" if self.dropdown_open => {
                if let Some(col) = self.editing_col {
                    let opts = &self.columns[col].options;
                    if !opts.is_empty() {
                        let cur = opts.iter().position(|o| *o == self.editing_text).unwrap_or(0);
                        let next = if key == "ArrowDown" {
                            (cur + 1) % opts.len()
                        } else {
                            (cur + opts.len() - 1) % opts.len()
                        };
                        self.editing_text = opts[next].clone();
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// 处理编辑状态下的字符输入
    pub fn handle_edit_char(&mut self, c: char) -> bool {
        if self.editing_row.is_none() {
            return false;
        }
        // 下拉枚举列不接受自由文本输入（只能通过选项点击/方向键选择）
        if self.dropdown_open {
            return true;
        }
        if !c.is_control() {
            self.editing_text.push(c);
            true
        } else {
            false
        }
    }

    /// 检查是否正在编辑
    pub fn is_editing(&self) -> bool {
        self.editing_row.is_some()
    }

    /// 计算某列在指定单元格 x 起点（考虑水平滚动偏移）
    fn col_x(&self, col_idx: usize) -> f32 {
        let mut x = self.first_col_x();
        for i in 0..col_idx.min(self.columns.len()) {
            x += self.columns[i].width;
        }
        x
    }

    // ========== 单元格合并（span-method）辅助 ==========

    /// 命令式设置 span-method 注册名（None 关闭合并）。
    pub fn set_span_method(&mut self, name: Option<String>) {
        self.span_method = name;
    }

    /// 按注册名从全局表取出 span-method 纯函数；未设置或未注册时返回 None（不合并）。
    fn span_fn(&self) -> Option<SpanMethodFn> {
        let name = self.span_method.as_ref()?;
        let map = TABLE_SPAN_METHODS.read().unwrap();
        map.get(name).copied()
    }

    /// 调用 span 函数计算某格 (r, c) 的 (rowspan, colspan)，并对越界做钳制；
    /// 返回 (0, 0) 表示被覆盖。r/c 需保证在数据范围内。
    fn span_of(&self, f: SpanMethodFn, r: usize, c: usize) -> (usize, usize) {
        let row: &dyn TableItemData = &*self.data[r];
        let col = &self.columns[c];
        let value_of = |ri: usize, field: &str| -> String {
            self.data
                .get(ri)
                .map(|d| self.cell_text(ri, field, &**d))
                .unwrap_or_default()
        };
        let args = SpanArgs {
            row,
            column: col,
            row_index: r,
            col_index: c,
            rows: &self.data,
            value_of: &value_of,
        };
        let (rs, cs) = f(&args);
        if rs == 0 && cs == 0 {
            return (0, 0);
        }
        let rs = rs.max(1).min(self.data.len() - r);
        let cs = cs.max(1).min(self.columns.len() - c);
        (rs, cs)
    }

    /// 依据 span 函数构建整张合并占位网格（rows×cols）。
    /// 规则：锚点 (rs>1||cs>1) 占据其矩形区域，区域内非锚点格标为 Covered 并记 owner；
    /// 用户显式返回 (0,0) 但未落在任何锚点区域内时，视为独立空格（owner 记自身）。
    fn build_span_grid(&self, f: SpanMethodFn) -> Vec<Vec<CellSpan>> {
        let nr = self.data.len();
        let nc = self.columns.len();
        let mut grid = vec![vec![CellSpan::Plain; nc.max(1)]; nr];
        for r in 0..nr {
            for c in 0..nc {
                // 仅处理尚未被上方/左侧锚点覆盖的格
                if grid[r][c] != CellSpan::Plain {
                    continue;
                }
                let (rs, cs) = self.span_of(f, r, c);
                if rs == 0 && cs == 0 {
                    grid[r][c] = CellSpan::Covered { owner: (r, c) };
                    continue;
                }
                if rs > 1 || cs > 1 {
                    grid[r][c] = CellSpan::Anchor { rs, cs };
                    for rr in r..r + rs {
                        for cc in c..c + cs {
                            if rr == r && cc == c {
                                continue;
                            }
                            if rr < nr && cc < nc {
                                grid[rr][cc] = CellSpan::Covered { owner: (r, c) };
                            }
                        }
                    }
                }
            }
        }
        grid
    }

    /// 合并锚点单元格绘制：占 (rs,cs) 区域，铺底色 + 文本 +（可选）边框。
    /// 在所有普通行绘制完成后统一置顶绘制，规避被后续行背景覆盖。
    fn render_merged_anchor(&self, render: &mut dyn Render, r: usize, c: usize, rs: usize, cs: usize) {
        let theme = crate::theme::get_theme();
        let x = self.col_x(c);
        let w = self.col_x(c + cs) - x;
        let y = self.y + self.header_height + (r as f32) * self.row_height - self.scroll_offset_y;
        let h = rs as f32 * self.row_height;

        // 编辑态：合并锚点同样可编辑，铺满合并区绘制编辑框（白底 + 顶边主色 + 文本/光标/下拉箭头）
        if self.editing_row == Some(r) && self.editing_col == Some(c) {
            let edit_bg = Color::rgb(255, 255, 255);
            let bg_rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(edit_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));
            let border_rect = Rectangle::new(x as i32, y as i32, w as i32, 2);
            let border_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_attr)));

            let font_size = 13.0;
            let text_x = x + 6.0;
            let text_y = y + (h - font_size) / 2.0;
            let text_color = Color::rgb(0, 0, 0);
            let text = Text::new(text_x as i32, text_y as i32, self.editing_text.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));

            let col = &self.columns[c];
            if col.options.is_empty() {
                let cursor_x = text_x + self.editing_text.len() as f32 * font_size * 0.6;
                let cursor = Rectangle::new(cursor_x as i32, (y + 4.0) as i32, 1, (h - 8.0) as i32);
                let cursor_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(cursor, cursor_attr)));
            } else {
                let arrow_x = x + w - 20.0;
                let arrow = Text::new(arrow_x as i32, text_y as i32, "▼".to_string())
                    .with_font(Font::new(theme.font_family.clone(), 10.0));
                let arrow_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
                render.draw_shape(Shape::Text(ShapeAttr(arrow, arrow_attr)));
            }
            return;
        }

        // 合并区底色：覆盖下方行可能露出的条纹，取表格背景
        let bg_style = match &self.background_color {
            Some(c) => c.clone(),
            None => ColorStyle::Color(theme.surface_color),
        };
        let bg_rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));

        // 文本：沿用锚点所在列的对齐方式，垂直居中于合并区
        let col = &self.columns[c];
        let cell_text = self.cell_text(r, &col.field, &*self.data[r]);
        let font_size = 13.0;
        let left_pad = 10.0;
        let right_pad = 10.0;
        let avail_w = (w - left_pad - right_pad).max(0.0);
        let display_text = self.fit_text(&*render, &cell_text, font_size, avail_w);
        let text_w = self.measure_width(&*render, &display_text, font_size);
        let text_x = match col.align {
            Alignment::Start => x + left_pad,
            Alignment::Center => x + (w - text_w) / 2.0,
            Alignment::End => x + w - right_pad - text_w,
            Alignment::Stretch => x + left_pad,
        };
        let text_y = y + (h - font_size) / 2.0;
        let text = Text::new(text_x as i32, text_y as i32, display_text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));

        // 边框（仅显式配置边框时）：画合并区右缘与底缘分隔线
        if self.has_custom_border() {
            let line_color = theme.border_color;
            let vr = Rectangle::new((x + w - 1.0) as i32, y as i32, 1, h as i32);
            let vr_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(vr, vr_attr)));
            let hr = Rectangle::new(x as i32, (y + h - 1.0) as i32, w as i32, 1);
            let hr_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(hr, hr_attr)));
        }
    }

    // ========== 首列复选框（选择列）辅助 ==========

    /// 选择列占用的左侧留白宽度（gutter）：未启用复选框时为 0。
    fn gutter(&self) -> f32 {
        if self.selectable { self.checkbox_width } else { 0.0 }
    }

    /// 第一数据列的左边缘 x（已计入选择列 gutter 与横向滚动偏移）。
    fn first_col_x(&self) -> f32 {
        self.x + self.gutter() - self.scroll_offset_x
    }

    /// 某行的 y 区间内复选框方块的绘制位置：返回 (box_left_x, box_top_y, box_size)。
    /// 水平居中于选择列，垂直居中于该行/表头单元格。
    fn checkbox_geom(&self, cell_top: f32, cell_h: f32) -> (f32, f32, f32) {
        let box_size = 16.0f32;
        let cx = self.x + self.gutter() / 2.0;
        let cy = cell_top + cell_h / 2.0;
        (cx - box_size / 2.0, cy - box_size / 2.0, box_size)
    }

    /// 命中测试：坐标是否落在左侧选择列 gutter（固定在表格左缘，不随横向滚动）。
    fn gutter_hit(&self, mx: f32) -> bool {
        self.selectable && mx >= self.x && mx <= self.x + self.gutter()
    }

    /// 表头全选复选框的状态：全部勾选 / 全部未勾选 / 部分勾选（indeterminate）。
    fn header_check_state(&self) -> CheckState {
        if self.data.is_empty() || self.checked_rows.is_empty() {
            CheckState::Unchecked
        } else if self.checked_rows.len() >= self.data.len() {
            CheckState::Checked
        } else {
            CheckState::Indeterminate
        }
    }

    /// 某行是否已勾选。
    pub fn is_row_checked(&self, row_idx: usize) -> bool {
        self.checked_rows.contains(&row_idx)
    }

    /// 已勾选行下标（升序）。
    pub fn checked_row_indices(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.checked_rows.iter().copied().collect();
        v.sort_unstable();
        v
    }

    /// 已勾选行的 key 列表。
    pub fn get_checked_keys(&self) -> Vec<String> {
        self.checked_rows.iter().filter_map(|&i| self.data.get(i)).map(|d| d.key()).collect()
    }

    /// 已勾选行的数据 clone（作为 Box<dyn Any>）。
    pub fn get_checked_cloned_any(&self) -> Vec<Box<dyn std::any::Any + Send + Sync>> {
        self.checked_rows.iter().filter_map(|&i| self.data.get(i)).map(|d| d.clone_any()).collect()
    }

    /// 切换某行勾选状态。
    pub fn toggle_row_checked(&mut self, row_idx: usize) {
        if row_idx >= self.data.len() {
            return;
        }
        if !self.checked_rows.remove(&row_idx) {
            self.checked_rows.insert(row_idx);
        }
    }

    /// 表头全选切换：已全选则清空，否则全选。
    pub fn toggle_all(&mut self) {
        if self.checked_rows.len() >= self.data.len() && !self.data.is_empty() {
            self.checked_rows.clear();
        } else {
            self.checked_rows = (0..self.data.len()).collect();
        }
    }

    /// 命令式设置勾选行集合（重置为给定下标，越界忽略）。
    pub fn set_checked_rows(&mut self, rows: &[usize]) {
        self.checked_rows = rows.iter().copied().filter(|&i| i < self.data.len()).collect();
    }

    /// 设置是否启用选择列。
    pub fn set_selectable(&mut self, selectable: bool) {
        self.selectable = selectable;
    }

    /// 绘制单个复选框方块（供表头与行复用）。
    /// state 决定填充与勾 / 短横线标记。
    fn draw_checkbox(&self, render: &mut dyn Render, box_x: f32, box_y: f32, size: f32, state: CheckState) {
        let theme = crate::theme::get_theme();

        let (filled, mark) = match state {
            CheckState::Unchecked => (false, None),
            CheckState::Checked => (true, Some(true)),
            CheckState::Indeterminate => (true, Some(false)),
        };

        let bg = if filled { theme.primary_color } else { theme.checkbox_unchecked_bg };
        let border = if filled { theme.primary_color } else { theme.checkbox_border_normal };

        // 边框：外层方块（边框色）+ 内层方块（背景色），规避 stroke 毛边
        let bw = 1.0f32;
        let outer = Rectangle::new(box_x as i32, box_y as i32, size as i32, size as i32);
        let outer_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(outer, outer_attr)));
        let inner = Rectangle::new((box_x + bw) as i32, (box_y + bw) as i32, (size - 2.0 * bw) as i32, (size - 2.0 * bw) as i32);
        let inner_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(inner, inner_attr)));

        match mark {
            None => {}
            Some(true) => {
                // 勾（两段折线），白色
                let check_color = theme.checkbox_check_mark_color;
                let lw = size * 0.1;
                let padding = size * 0.22;
                let sx = box_x + padding;
                let sy = box_y + size * 0.55;
                let midx = sx + size * 0.25;
                let midy = sy + size * 0.2;
                let ex = box_x + size - padding;
                let ey = box_y + padding;
                let short = Line { p1: Point::new(sx as i32, sy as i32), p2: Point::new(midx as i32, midy as i32), width: lw, color: check_color };
                let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(lw as u32).color_style(ColorStyle::Color(check_color)));
                render.draw_shape(Shape::Line(ShapeAttr(short, attr.clone())));
                let long = Line { p1: Point::new(midx as i32, midy as i32), p2: Point::new(ex as i32, ey as i32), width: lw, color: check_color };
                render.draw_shape(Shape::Line(ShapeAttr(long, attr)));
            }
            Some(false) => {
                // indeterminate：一条水平短横线
                let mark_color = theme.checkbox_check_mark_color;
                let lw = size * 0.12;
                let line = Line {
                    p1: Point::new((box_x + size * 0.28) as i32, (box_y + size / 2.0) as i32),
                    p2: Point::new((box_x + size * 0.72) as i32, (box_y + size / 2.0) as i32),
                    width: lw,
                    color: mark_color,
                };
                let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(lw as u32).color_style(ColorStyle::Color(mark_color)));
                render.draw_shape(Shape::Line(ShapeAttr(line, attr)));
            }
        }
    }

    /// 用与文本绘制一致的字体族测量像素宽度（逻辑像素）。
    /// 旧代码用 `chars.len() * font_size * 0.6` 估算，CJK 按 UTF-8 字节（每字 3 字节）严重失真，
    /// 导致居中/右对齐的单元格文本「位置不对」。改用真实测量保证对齐像素准确。
    fn measure_width(&self, render: &dyn Render, text: &str, font_size: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let family = crate::theme::get_theme().font_family.clone();
        render.get_text_width_font(text, font_size, &family, false, false)
    }

    /// 将单元格文本裁剪到可用宽度内：超出则逐字符截断并追加省略号，
    /// 确保文本右缘不越过本列分隔线（修复「数据串到分隔线」）。
    fn fit_text(&self, render: &dyn Render, text: &str, font_size: f32, avail_w: f32) -> String {
        if text.is_empty() || avail_w <= 0.0 {
            return text.to_string();
        }
        if self.measure_width(render, text, font_size) <= avail_w {
            return text.to_string();
        }
        let mut chars: Vec<char> = text.chars().collect();
        loop {
            if chars.is_empty() {
                return "…".to_string();
            }
            chars.pop();
            let mut candidate: String = chars.iter().collect();
            candidate.push('…');
            if self.measure_width(render, &candidate, font_size) <= avail_w {
                return candidate;
            }
        }
    }

    /// 下拉选项面板的整体矩形 (x, y, width, height)；未展开或当前列非枚举列时返回 None。
    /// 优先在编辑单元格下方展开；下方空间不足则向上翻转。
    pub fn dropdown_rect(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.dropdown_open {
            return None;
        }
        let row = self.editing_row?;
        let col = self.editing_col?;
        let c = self.columns.get(col)?;
        if c.options.is_empty() {
            return None;
        }
        let item_h = self.row_height;
        let w = c.width.max(120.0);
        let h = item_h * c.options.len() as f32 + 4.0;
        let x = self.col_x(col);
        let cell_y = self.y + self.header_height + (row as f32) * self.row_height - self.scroll_offset_y;
        // 默认在单元格下方；若超出表格底边则翻到上方
        let mut y = cell_y + self.row_height;
        if y + h > self.y + self.height {
            y = (cell_y - h).max(self.y + self.header_height);
        }
        Some((x, y, w, h))
    }

    /// 点击是否落在下拉面板范围内（用于失焦前置提交时判定是否应保留编辑态）
    pub fn dropdown_hit(&self, mx: f32, my: f32) -> bool {
        match self.dropdown_rect() {
            Some((x, y, w, h)) => mx >= x && mx <= x + w && my >= y && my <= y + h,
            None => false,
        }
    }

    /// 点击命中的下拉选项索引；未命中返回 None
    fn dropdown_option_index(&self, mx: f32, my: f32) -> Option<usize> {
        let (x, y, w, h) = self.dropdown_rect()?;
        if !(mx >= x && mx <= x + w && my >= y && my <= y + h) {
            return None;
        }
        let top_pad = 2.0;
        let rel = my - y - top_pad;
        if rel < 0.0 {
            return None;
        }
        let idx = (rel / self.row_height).floor() as usize;
        let col = self.editing_col?;
        if idx < self.columns[col].options.len() {
            Some(idx)
        } else {
            None
        }
    }

    /// 检测是否点击了模板中的子组件（如带 @click 的 Button）。
    /// 优先行级模板（TableRowLayout）；无行模板时按被点击列的单元格自定义模板做命中测试。
    pub fn get_clicked_child(&self, mx: f32, my: f32, row: usize, col: usize) -> Option<String> {
        // 行级模板路径
        if let Some(template) = self.row_layout_template.as_ref() {
            let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
            let item_y = self.y + self.header_height - self.scroll_offset_y + row as f32 * item_height;
            let child_positions = self.calc_hlayout_child_positions(template, self.x - self.scroll_offset_x, item_y, self.width, item_height);
            for (child_x, _child_y, child_width, child) in child_positions {
                let child_height = if self.is_match_parent(child, "height") {
                    item_height
                } else {
                    self.get_attr_px(child, "height").unwrap_or(item_height)
                };
                if mx >= child_x && mx <= child_x + child_width
                    && my >= item_y && my <= item_y + child_height
                {
                    if let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                        return Some(handler.clone());
                    }
                }
            }
            return None;
        }

        // 列单元格自定义模板路径：命中被点击列模板中带 @click 的子件
        let col_def = self.columns.get(col)?;
        if col_def.cell_template.is_empty() {
            return None;
        }
        let cell_x = self.col_x(col);
        let cell_y = self.y + self.header_height - self.scroll_offset_y + row as f32 * self.row_height;
        let positions = self.cell_child_positions(&col_def.cell_template, cell_x, col_def.width);
        for (cx, cw, child) in positions {
            let ch = self
                .get_attr_px(child, "height")
                .filter(|h| *h > 0.0)
                .unwrap_or((self.row_height - 12.0).max(16.0))
                .min(self.row_height);
            let cy = cell_y + (self.row_height - ch) / 2.0;
            if mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch {
                if let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                    return Some(handler.clone());
                }
            }
        }
        None
    }

    /// 处理鼠标释放
    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar_y = false;
        self.is_dragging_scrollbar_x = false;
    }

    /// 处理滚动条拖拽
    pub fn handle_mouse_drag(&mut self, mx: f32, my: f32) {
        // 垂直滚动条拖拽
        if self.is_dragging_scrollbar_y {
            let total_height = self.data.len() as f32 * self.row_height;
            let available_height = self.height - self.header_height;
            if total_height > available_height && total_height > 0.0 {
                let scrollbar_height = (available_height * (available_height / total_height)).max(10.0);
                let scrollable_range = available_height - scrollbar_height;
                if scrollable_range > 0.0 {
                    let max_offset = total_height - available_height;
                    let delta_pixels = my - self.scrollbar_drag_start_y;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset_y = (self.scrollbar_drag_start_offset_y + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }

        // 水平滚动条拖拽
        if self.is_dragging_scrollbar_x {
            let total_width = self.total_content_width();
            if total_width > self.width && total_width > 0.0 {
                let scrollbar_width = (self.width * (self.width / total_width)).max(10.0);
                let scrollable_range = self.width - scrollbar_width;
                if scrollable_range > 0.0 {
                    let max_offset = total_width - self.width;
                    let delta_pixels = mx - self.scrollbar_drag_start_x;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset_x = (self.scrollbar_drag_start_offset_x + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }
    }

    fn is_point_on_scrollbar_y(&self, mx: f32, my: f32) -> bool {
        if let Some((sx, sy, sh)) = self.scrollbar_y_rect() {
            mx >= sx && mx <= sx + 6.0 && my >= sy && my <= sy + sh
        } else {
            false
        }
    }

    fn is_point_on_scrollbar_x(&self, mx: f32, my: f32) -> bool {
        if let Some((sx, sy, sw)) = self.scrollbar_x_rect() {
            mx >= sx && mx <= sx + sw && my >= sy && my <= sy + 6.0
        } else {
            false
        }
    }

    fn scrollbar_y_rect(&self) -> Option<(f32, f32, f32)> {
        let total_height = self.data.len() as f32 * self.row_height;
        let available_height = self.height - self.header_height;
        if total_height > available_height && total_height > 0.0 {
            let max_scroll = total_height - available_height;
            let scrollbar_height = (available_height * (available_height / total_height)).max(10.0);
            let scrollbar_y = self.y + self.header_height + (self.scroll_offset_y / max_scroll) * (available_height - scrollbar_height);
            Some((self.x + self.width - 8.0, scrollbar_y, scrollbar_height))
        } else {
            None
        }
    }

    fn scrollbar_x_rect(&self) -> Option<(f32, f32, f32)> {
        let total_width = self.total_content_width();
        if total_width > self.width && total_width > 0.0 {
            let max_scroll = total_width - self.width;
            let scrollbar_width = (self.width * (self.width / total_width)).max(10.0);
            let scrollbar_x = self.x + (self.scroll_offset_x / max_scroll) * (self.width - scrollbar_width);
            Some((scrollbar_x, self.y + self.height - 8.0, scrollbar_width))
        } else {
            None
        }
    }

    // ========== 渲染辅助方法 ==========

    /// 是否显式配置过边框（`border-color` 或 `border-width`）。
    ///
    /// 未配置时，表格默认不再绘制外框线、表头底线、列分隔线（避免主题默认
    /// 深灰色 `border_color` 在浅色页面上表现为一条不请自来的"灰色框线"），
    /// 仅在获得焦点时保留焦点描边。
    fn has_custom_border(&self) -> bool {
        self.border_color.is_some() || self.border_width.is_some()
    }

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        if !self.has_custom_border() && !self.is_focused {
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

    /// 绘制行背景（悬停/选中/普通）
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
            ColorStyle::Color(theme.surface_color)
        };

        let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, row_h as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 绘制垂直滚动条
    fn draw_scrollbar_y(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let total_height = self.data.len() as f32 * self.row_height;
        let available_height = self.height - self.header_height;
        if total_height > available_height && total_height > 0.0 {
            let max_scroll = total_height - available_height;
            let scrollbar_height = (available_height * (available_height / total_height)).max(10.0);
            let scrollbar_y = self.y + self.header_height + (self.scroll_offset_y / max_scroll) * (available_height - scrollbar_height);
            let rect = Rectangle::new((self.x + self.width - 8.0) as i32, scrollbar_y as i32, 6, scrollbar_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 绘制水平滚动条
    fn draw_scrollbar_x(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let total_width = self.total_content_width();
        if total_width > self.width && total_width > 0.0 {
            let max_scroll = total_width - self.width;
            let scrollbar_width = (self.width * (self.width / total_width)).max(10.0);
            let scrollbar_x = self.x + (self.scroll_offset_x / max_scroll) * (self.width - scrollbar_width);
            let rect = Rectangle::new(scrollbar_x as i32, (self.y + self.height - 8.0) as i32, scrollbar_width as i32, 6);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    // ========== 表头渲染 ==========

    /// 渲染表头行
    fn render_header(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 表头背景
        let header_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.header_height as i32);
        let header_bg = theme.surface_color;
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, draw_attr)));

        // 选择列表头复选框（点击可全选/取消全选）
        if self.selectable {
            let (bx, by, size) = self.checkbox_geom(self.y, self.header_height);
            self.draw_checkbox(render, bx, by, size, self.header_check_state());
        }

        let mut x_offset = self.first_col_x();
        for (i, col) in self.columns.iter().enumerate() {
            // 排序列高亮
            if Some(i) == self.sort_column {
                let sort_color = Color::rgba(
                    theme.primary_color.red,
                    theme.primary_color.green,
                    theme.primary_color.blue,
                    40,
                );
                let sort_rect = Rectangle::new(x_offset as i32, self.y as i32, col.width as i32, self.header_height as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(sort_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(sort_rect, draw_attr)));
            }

            // 列分隔线（仅在显式配置边框时绘制，否则不显示默认灰色框线）
            if self.has_custom_border() {
                let line_color = theme.border_color;
                let line_rect = Rectangle::new((x_offset + col.width - 1.0) as i32, self.y as i32, 1, self.header_height as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(line_rect, draw_attr)));
            }

            // 标题文本（含排序指示器）
            let title_with_sort = if Some(i) == self.sort_column {
                format!("{} {}", col.title, if self.sort_ascending { "↑" } else { "↓" })
            } else {
                col.title.clone()
            };
            let text_color = theme.on_surface_color;
            let font_size = 13.0;
            // 表头标题同样按列宽裁剪（留左右内边距），避免长标题串到列分隔线。
            let avail_w = (col.width - 20.0).max(0.0);
            let display_title = self.fit_text(&*render, &title_with_sort, font_size, avail_w);
            let text_x = x_offset + 10.0;
            let text_y = self.y + (self.header_height - font_size) / 2.0;
            let text = Text::new(text_x as i32, text_y as i32, display_title)
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

            x_offset += col.width;
        }

        // 表头底线（仅在显式配置边框时绘制）
        if self.has_custom_border() {
            let bottom_line_color = theme.border_color;
            let bottom_line = Rectangle::new(self.x as i32, (self.y + self.header_height - 1.0) as i32, self.width as i32, 1);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bottom_line_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, draw_attr)));
        }
    }

    // ========== 数据行渲染 ==========

    /// 使用默认样式渲染数据行（无模板时使用）
    fn render_row_default(&self, render: &mut dyn Render, row_idx: usize, y: f32, grid: Option<&Vec<Vec<CellSpan>>>) {
        let theme = crate::theme::get_theme();
        let is_hovered = self.hovered_row == Some(row_idx);
        let is_selected = self.selected_row == Some(row_idx);

        // 行背景
        self.draw_row_background(render, y, self.row_height, is_hovered, is_selected);

        // 选择列行复选框（固定于左缘 gutter，不随横向滚动）
        if self.selectable {
            let (bx, by, size) = self.checkbox_geom(y, self.row_height);
            let st = if self.is_row_checked(row_idx) { CheckState::Checked } else { CheckState::Unchecked };
            self.draw_checkbox(render, bx, by, size, st);
        }

        let row_data = &self.data[row_idx];
        let mut x_offset = self.first_col_x();

        for (col_idx, col) in self.columns.iter().enumerate() {
            // span-method：覆盖格与合并锚点均跳过（锚点留待 pass 2 置顶绘制）
            if let Some(g) = grid {
                if let Some(cell) = g.get(row_idx).and_then(|rowg| rowg.get(col_idx)) {
                    if !matches!(cell, CellSpan::Plain) {
                        x_offset += col.width;
                        continue;
                    }
                }
            }
            // 检查是否正在编辑此单元格
            let is_editing = self.editing_row == Some(row_idx) && self.editing_col == Some(col_idx);

            if is_editing {
                // 渲染编辑框
                let edit_bg = Color::rgb(255, 255, 255);
                let edit_rect = Rectangle::new(x_offset as i32, y as i32, col.width as i32, self.row_height as i32);
                let edit_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(edit_bg)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(edit_rect, edit_draw_attr)));

                // 编辑框边框
                let border_color = theme.primary_color;
                let border_rect = Rectangle::new(x_offset as i32, y as i32, col.width as i32, 2);
                let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));

                // 编辑文本 + 光标
                let font_size = 13.0;
                let text_x = x_offset + 6.0;
                let text_y = y + (self.row_height - font_size) / 2.0;
                let text_color = Color::rgb(0, 0, 0);
                let text = Text::new(text_x as i32, text_y as i32, self.editing_text.clone())
                    .with_font(Font::new(theme.font_family.clone(), font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

                if col.options.is_empty() {
                    // 自由文本编辑：绘制光标
                    let cursor_x = text_x + self.editing_text.len() as f32 * font_size * 0.6;
                    let cursor_rect = Rectangle::new(cursor_x as i32, (y + 4.0) as i32, 1, (self.row_height - 8.0) as i32);
                    let cursor_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(cursor_rect, cursor_draw_attr)));
                } else {
                    // 下拉枚举列：右侧绘制 ▼ 箭头提示可选项
                    let arrow_x = x_offset + col.width - 20.0;
                    let arrow = Text::new(arrow_x as i32, text_y as i32, "▼".to_string())
                        .with_font(Font::new(theme.font_family.clone(), 10.0));
                    let arrow_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(arrow, arrow_attr)));
                }
            } else if !col.cell_template.is_empty() {
                // 列自定义模板：按模板横向排布渲染该格（图标 / 标签 / 按钮等），取代默认纯文本
                let key = row_data.key();
                let display = row_data.display_value();
                self.render_cell_template(
                    render,
                    &col.cell_template,
                    x_offset,
                    y,
                    col.width,
                    self.row_height,
                    row_idx,
                    &key,
                    &display,
                    is_hovered,
                    &**row_data,
                );
            } else {
                // 获取单元格值：优先编辑覆盖缓存，其次 get_value(field)，回退到 display_value
                let cell_text = self.cell_text(row_idx, &col.field, &**row_data);

                let font_size = 13.0;
                let left_pad = 10.0;
                let right_pad = 10.0;
                // 可用宽度 = 列宽 - 左右内边距；超出则截断加省略号，保证文本不越过本列分隔线。
                let avail_w = (col.width - left_pad - right_pad).max(0.0);
                let display_text = self.fit_text(&*render, &cell_text, font_size, avail_w);
                let text_w = self.measure_width(&*render, &display_text, font_size);

                // 文本对齐：以实测宽度定位（旧实现用 len()*字号*0.6 估算，CJK 按字节失真致居中/右对齐错位）。
                let text_x = match col.align {
                    Alignment::Start => x_offset + left_pad,
                    Alignment::Center => x_offset + (col.width - text_w) / 2.0,
                    Alignment::End => x_offset + col.width - right_pad - text_w,
                    Alignment::Stretch => x_offset + left_pad,
                };

                // 文本垂直居中
                let text_y = y + (self.row_height - font_size) / 2.0;

                let text_color = if is_selected {
                    theme.on_surface_color
                } else {
                    theme.list_item_text_color
                };

                let text = Text::new(text_x as i32, text_y as i32, display_text)
                    .with_font(Font::new(theme.font_family.clone(), font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }

            // 列分隔线（仅在显式配置边框时绘制）
            if self.has_custom_border() {
                let line_color = theme.border_color;
                let line_rect = Rectangle::new((x_offset + col.width - 1.0) as i32, y as i32, 1, self.row_height as i32);
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(line_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(line_rect, draw_attr)));
            }

            x_offset += col.width;
        }
    }

    /// 渲染下拉选项面板（枚举列编辑中，dropdown_open 为 true 时）
    fn render_dropdown(&self, render: &mut dyn Render) {
        let (x, y, w, h) = match self.dropdown_rect() {
            Some(r) => r,
            None => return,
        };
        let col_idx = match self.editing_col {
            Some(c) => c,
            None => return,
        };
        let opts = &self.columns[col_idx].options;
        let theme = crate::theme::get_theme();

        // 面板背景 + 边框
        let panel = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
        let panel_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))))
            .stroke_attr(StrokeAttr::new().line_width(1).color_style(ColorStyle::Color(theme.border_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(panel, panel_attr)));

        let item_h = self.row_height;
        let font_size = 13.0;
        for (i, opt) in opts.iter().enumerate() {
            let iy = y + 2.0 + (i as f32) * item_h;
            let selected = *opt == self.editing_text;
            if selected {
                let hl = Rectangle::new((x + 1.0) as i32, iy as i32, (w - 2.0) as i32, item_h as i32);
                let hl_color = Color::rgba(
                    theme.primary_color.red,
                    theme.primary_color.green,
                    theme.primary_color.blue,
                    40,
                );
                let hl_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(hl_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(hl, hl_attr)));
            }
            let text = Text::new((x + 10.0) as i32, (iy + (item_h - font_size) / 2.0) as i32, opt.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let tcolor = if selected { theme.primary_color } else { theme.list_item_text_color };
            let tattr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(tcolor)));
            render.draw_shape(Shape::Text(ShapeAttr(text, tattr)));
        }
    }

    /// 使用模板渲染数据行
    fn render_row_with_template(
        &self,
        render: &mut dyn Render,
        template: &Component,
        row_idx: usize,
        y: f32,
    ) {
        let is_hovered = self.hovered_row == Some(row_idx);
        let is_selected = self.selected_row == Some(row_idx);
        let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);

        // 行背景
        self.draw_row_background(render, y, item_height, is_hovered, is_selected);

        let row_data = &self.data[row_idx];
        let key = row_data.key();
        let display = row_data.display_value();

        let tag = template.tag.as_str();
        match tag {
            "HLayout" | "BoxLayout" => {
                self.render_hlayout_row(render, template, self.x - self.scroll_offset_x, y, self.width, item_height, row_idx, &key, &display, is_hovered, &**row_data);
            }
            _ => {
                // 单个组件作为模板
                match tag {
                    "Label" | "Text" => {
                        self.render_label_at(render, template, self.x - self.scroll_offset_x, y, self.width, item_height, row_idx, &key, &display, &**row_data);
                    }
                    "Button" => {
                        self.render_button_at(render, template, self.x - self.scroll_offset_x, y, self.width, item_height, row_idx, &key, &display, is_hovered, &**row_data);
                    }
                    _ => {}
                }
            }
        }
    }

    fn render_hlayout_row(
        &self,
        render: &mut dyn Render,
        layout: &Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
        index: usize,
        key: &str,
        display_value: &str,
        is_hovered: bool,
        row_data: &dyn TableItemData,
    ) {
        // HLayout 背景
        let bg_color = layout.attributes.get("background-color")
            .or(layout.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));

        if let Some(color) = bg_color {
            let rect = Rectangle::new(item_x as i32, item_y as i32, item_w as i32, item_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        let child_positions = self.calc_hlayout_child_positions(layout, item_x, item_y, item_w, item_h);
        for (child_x, _child_y, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            let tag = child.tag.as_str();
            match tag {
                "Label" | "Text" => {
                    self.render_label_at(render, child, child_x, item_y, child_width, child_height, index, key, display_value, row_data);
                }
                "Button" => {
                    self.render_button_at(render, child, child_x, item_y, child_width, child_height, index, key, display_value, is_hovered, row_data);
                }
                _ => {}
            }
        }
    }
}

// ======================== 6. Widget trait 实现 ========================

impl Widget for Table {
    fn render(&self, render: &mut dyn Render) {
        let has_data = !self.data.is_empty();
        let has_template = self.row_layout_template.is_some();

        // 先绘制背景，覆盖旧内容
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

        // 裁剪内容区域
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);

        // 渲染表头
        self.render_header(render);

        // 渲染数据行
        if has_data {
            // 裁剪到表头以下的数据区：滚动时行背景与合并锚点不会盖住表头
            render.push_clip(
                self.x as i32,
                (self.y + self.header_height) as i32,
                self.width as u32,
                (self.height - self.header_height).max(0.0) as u32,
            );

            // 无模板时才应用 span-method 合并；构建整张占位网格（None 表示不合并）
            let span_grid = if has_template {
                None
            } else {
                self.span_fn().map(|f| self.build_span_grid(f))
            };

            let start_row = (self.scroll_offset_y / self.row_height).floor() as usize;
            let available_height = self.height - self.header_height;
            let visible_rows = (available_height / self.row_height).ceil() as usize + 1;

            // pass 1：逐行画背景 + 普通单元格（合并锚点与覆盖格在此跳过）
            for i in start_row..(start_row + visible_rows).min(self.data.len()) {
                let row_y = self.y + self.header_height + (i as f32) * self.row_height - self.scroll_offset_y;
                if row_y + self.row_height < self.y + self.header_height {
                    continue;
                }
                if row_y > self.y + self.height {
                    break;
                }

                if has_template {
                    if let Some(ref template) = self.row_layout_template {
                        self.render_row_with_template(render, template, i, row_y);
                    }
                } else {
                    self.render_row_default(render, i, row_y, span_grid.as_ref());
                }
            }

            // pass 2：合并锚点统一置顶绘制（覆盖跨行/跨列区域，规避被后续行背景覆盖）
            if let Some(grid) = span_grid.as_ref() {
                for r in 0..self.data.len() {
                    for c in 0..self.columns.len().min(grid[r].len()) {
                        if let CellSpan::Anchor { rs, cs } = grid[r][c] {
                            self.render_merged_anchor(render, r, c, rs, cs);
                        }
                    }
                }
            }

            render.pop_clip();
        }

        self.draw_scrollbar_y(render);
        self.draw_scrollbar_x(render);

        // 下拉选项面板置顶绘制（受表格裁剪约束）
        self.render_dropdown(render);

        // 恢复裁剪区域
        render.pop_clip();
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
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

// ======================== 7. Clickable trait 实现 ========================

impl Clickable for Table {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

// ======================== 8. Hoverable trait 实现 ========================

impl Hoverable for Table {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_row = None;
            self.hovered_col = None;
            return;
        }

        // 如果在表头区域
        if my <= self.y + self.header_height {
            self.hovered_row = None;
            self.hovered_col = None;
            return;
        }

        // 计算悬停的行索引
        let relative_y = my - self.y - self.header_height + self.scroll_offset_y;
        let row_index = (relative_y / self.row_height).floor() as usize;

        if row_index < self.data.len() {
            self.hovered_row = Some(row_index);

            // 计算悬停的列索引
            let mut x_offset = self.first_col_x();
            let mut found_col = false;
            for (i, col) in self.columns.iter().enumerate() {
                if mx >= x_offset && mx <= x_offset + col.width {
                    self.hovered_col = Some(i);
                    found_col = true;
                    break;
                }
                x_offset += col.width;
            }
            if !found_col {
                self.hovered_col = None;
            }
        } else {
            self.hovered_row = None;
            self.hovered_col = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_row.is_some()
    }
}
