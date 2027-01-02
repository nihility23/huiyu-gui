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
/// `render_image_at` 的参数包，避免长参数列表。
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
    row_data: &'a dyn TableItemData,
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
    row_data: &'a dyn TableItemData,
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
    row_data: &'a dyn TableItemData,
}

pub struct RenderCellTemplateArgs<'a> {
    pub render: &'a mut dyn Render,
    pub children: &'a [Component],
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub index: usize,
    pub col_index: usize,
    pub key: &'a str,
    pub display_value: &'a str,
    pub is_hovered: bool,
    pub row_data: &'a dyn TableItemData,
}
pub struct RenderHlayoutRowArgs<'a> {
    pub render: &'a mut dyn Render,
    pub layout: &'a Component,
    pub item_x: f32,
    pub item_y: f32,
    pub item_w: f32,
    pub item_h: f32,
    pub index: usize,
    pub key: &'a str,
    pub display_value: &'a str,
    pub is_hovered: bool,
    pub row_data: &'a dyn TableItemData,
}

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
use huiyu_gui_ui::tree::style::sync_baked_styles;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};

use crate::component::widget::layout_util;
use crate::component::widget::widget_trait::{Widget, Clickable, DndAuto, dnd_mapped_index};
use crate::component::widget::list::FieldGettable;
use crate::component::widget::scrollview::{ScrollAnimator, ScrollJump};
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

    /// 将自身 clone 为 Box&lt;dyn Any&gt;，用于回调传参时 downcast 为具体类型
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync>;

    /// 将自身 clone 为 Box&lt;dyn TableItemData&gt;，用于缓存
    fn clone_box(&self) -> Box<dyn TableItemData>;

    /// 子行数据（树形表格，DSL `tree: true`）：返回非空时该行可展开/折叠。
    ///
    /// 默认 `None`（普通扁平表格）。树形模式下表格按「已展开 key 集合」把顶层行递归
    /// 展开为可见扁平行，行索引即展开后的可见序（与 Element UI 的 tree-table 一致）。
    ///
    /// 取值来源有两条：
    /// 1. `FieldGettable` 的 blanket 实现会读取 `children` 字段（需为 `Vec<Self>`），
    ///    故 `#[derive(FieldAccessor)]` 且含 `children: Vec<Self>` 的结构体开箱即可作树形行；
    /// 2. 结构不自洽（如 `children: Vec<u64>`）或需要拼装其它类型时，手写
    ///    `TableItemData` 实现并覆写本方法，再经 [`Table::set_data_from_items`] 绑定。
    fn children(&self) -> Option<Vec<Box<dyn TableItemData>>> {
        None
    }
}

use std::sync::RwLock;
use std::sync::Arc;
use std::cell::{Cell, RefCell};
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

/// 判断整串是否恰为**一个裸 `$字段` token**（形如 `^\$[A-Za-z_][A-Za-z0-9_]*$`）。
///
/// 只有这种「整串就是一个取值占位符」的写法才当作疑似写错的绑定来告警；散文里的
/// `$100`、`降价 $5` 这类混合文本不匹配，避免误报。
// 仅在 debug 构建的诊断分支与单测里使用；release 下调用点被 `cfg(debug_assertions)` 裁掉。
#[cfg(any(debug_assertions, test))]
fn is_bare_dollar_token(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some('$') => {}
        _ => return false,
    }
    match chars.next() {
        // 首字符须字母或下划线（排除 `$100`）
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    // 其余字符须全部为标识符字符，且不得有空白/标点等
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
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

/// 尝试将 Box<dyn Any + Send + Sync> 转为 Vec<Box&lt;dyn TableItemData&gt;>
/// 对于 Vec&lt;T&gt; 类型，将每个元素包装为 AnyTableItemData；对于单个 T 类型，包装为单元素 Vec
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

    /// 树形表格：`FieldAccessor` 派生会为每个字段生成 `get_field_any`（返回字段的
    /// 真实类型），据此把 `children: Vec<Self>` 识别为子行 —— 与 Tree 组件读取 children
    /// 的方式一致，使派生结构体开箱即可用于多级树形表格。
    ///
    /// 若类型没有 `children` 字段、或字段不是 `Vec<Self>`（downcast 失败），恒为叶子。
    fn children(&self) -> Option<Vec<Box<dyn TableItemData>>> {
        let any = self.get_field_any("children")?;
        let kids = any.downcast_ref::<Vec<T>>()?;
        if kids.is_empty() {
            return None;
        }
        Some(kids.iter().cloned().map(|c| Box::new(c) as Box<dyn TableItemData>).collect())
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
        Box::new(ArcAnyWrapper)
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
#[derive(Clone)]
struct ArcAnyWrapper;

// ======================== 2. 列定义 ========================

/// 列锁定方式（DSL `fixed` 属性）：锁定列不随表格横向滚动，滚动时叠在可滚列之上。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FixedColumn {
    /// 不锁定（参与横向滚动）
    None,
    /// 锁定在表格左侧（选择列 gutter 之后）
    Left,
    /// 锁定在表格右侧
    Right,
}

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
    /// 单元格自定义模板（来自 DSL 中 `Column { ... }` 的子节点，如 Label/Button/Image）。
    /// 非空时该列每格按模板横向布局渲染，取代默认的纯文本单元格。
    pub cell_template: Vec<Component>,
    /// 列锁定方式（默认不锁定）：横向滚动时该列固定在左/右缘不动。
    pub fixed: FixedColumn,
    /// 拖拽调整列宽时的最小宽度（像素，默认 40）。`min-width` DSL 可覆盖。
    pub min_width: f32,
    /// 拖拽调整列宽时的最大宽度（像素）；`None` = 不设上限。`max-width` DSL 可覆盖。
    pub max_width: Option<f32>,
    /// 是否允许通过拖拽表头列右缘调整本列宽度（默认 `true`）。
    pub resizable: bool,
    /// 多级表头标题链：自顶层分组到本列标题（末项恒等于 `title`）。
    ///
    /// 扁平表头为 `[title]`；`Column { Column { ... } }` 嵌套时由 DSL 解析器写入
    /// 完整链路，表头总高按最大链长分层绘制（相邻同前缀列横向合并）。
    pub header_chain: Vec<String>,
    /// 列级表头文本色（DSL `header-text-color`）：覆盖表级同名属性。
    /// **默认值＝跟随表级**——未声明 / `inherit` / `auto` / `default` / 空串 / 非法颜色串
    /// 一律回退表级 `header-text-color`（再退主题 on_surface），不会把表级配色打掉。
    pub header_text_color: Option<String>,
    /// 列级表头背景色（DSL `header-bg-color`）：仅叶子单列覆盖表级底色。
    /// **默认值＝跟随表级**——未声明 / 关键字 / 非法颜色串一律不铺，表级底色自然透出。
    /// 支持渐变串。
    pub header_bg_color: Option<String>,
}

/// 列级配色「跟随表级」关键字归一：`inherit` / `auto` / `default` / 空白串 ⇒ `None`。
///
/// 放在结构体之外而非 `with_header_colors` 内：DSL 解析与命令式 API 两条入口共用同一口径，
/// 避免「DSL 写了 inherit 生效、代码里写 inherit 不生效」这类静默不一致。
fn normalize_header_color_override(raw: Option<String>) -> Option<String> {
    raw.filter(|s| {
        let t = s.trim();
        !t.is_empty()
            && !t.eq_ignore_ascii_case("inherit")
            && !t.eq_ignore_ascii_case("auto")
            && !t.eq_ignore_ascii_case("default")
    })
}

impl TableColumn {
    pub fn new(field: &str, title: &str, width: f32) -> Self {
        Self {
            field: field.to_string(),
            title: title.to_string(),
            width,
            align: Alignment::Start,
            editable: false,
            cell_template: Vec::new(),
            fixed: FixedColumn::None,
            min_width: 40.0,
            max_width: None,
            resizable: true,
            header_chain: vec![title.to_string()],
            header_text_color: None,
            header_bg_color: None,
        }
    }

    /// 设置列级表头配色（`header-text-color` / `header-bg-color`，覆盖表级同名属性）。
    ///
    /// 默认值＝**跟随表级**：`inherit` / `auto` / `default` / 空串一律归一为 `None`，
    /// 渲染时回退表级配置。这样从别处复制来的列定义即使带着颜色串，也能显式交回表级，
    /// 不必逐条删属性。
    pub fn with_header_colors(mut self, text_color: Option<String>, bg_color: Option<String>) -> Self {
        self.header_text_color = normalize_header_color_override(text_color);
        self.header_bg_color = normalize_header_color_override(bg_color);
        self
    }

    /// 把宽度钳进本列的 `[min_width, max_width]` 区间（拖拽/自适应分摊共用）。
    pub fn clamp_width(&self, w: f32) -> f32 {
        let mut v = w.max(self.min_width.max(8.0));
        if let Some(max) = self.max_width
            && max > 0.0 {
                v = v.min(max.max(self.min_width.max(8.0)));
            }
        v
    }

    /// 设置列宽可调区间（`min-width` / `max-width`）。
    pub fn with_width_range(mut self, min_width: f32, max_width: Option<f32>) -> Self {
        self.min_width = min_width.max(8.0);
        self.max_width = max_width;
        self
    }

    /// 设置是否允许拖拽调整本列宽度（`resizable: false`）。
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// 设置多级表头标题链（末项应为 `title`）。
    pub fn with_header_chain(mut self, chain: Vec<String>) -> Self {
        if !chain.is_empty() {
            self.header_chain = chain;
        }
        self
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }

    pub fn with_editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// 设置单元格自定义模板（Column 子节点集合）
    pub fn with_template(mut self, template: Vec<Component>) -> Self {
        self.cell_template = template;
        self
    }

    /// 设置列锁定方式（fixed: left/right）
    pub fn with_fixed(mut self, fixed: FixedColumn) -> Self {
        self.fixed = fixed;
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

// ======================== 2.6 单行自定义样式（row-style） ========================

/// row-style 回调入参：当前行数据与下标，便于按内容/奇偶/业务规则取色。
pub struct RowStyleArgs<'a> {
    /// 当前行数据
    pub row: &'a dyn TableItemData,
    /// 当前行下标（展开后的可见序）
    pub row_index: usize,
    /// 当前行的 key（`TableItemData::key`）
    pub key: String,
    /// 全量行数据（按相邻行比较时使用）
    pub rows: &'a [Box<dyn TableItemData>],
}

/// 单行自定义样式结果：背景与文字色，均为 CSS 颜色串（支持渐变），`None` 表示沿用默认。
#[derive(Clone, Debug, Default)]
pub struct TableRowStyle {
    pub bg: Option<String>,
    pub text: Option<String>,
}

impl TableRowStyle {
    pub fn new(bg: Option<&str>, text: Option<&str>) -> Self {
        Self {
            bg: bg.map(|s| s.to_string()),
            text: text.map(|s| s.to_string()),
        }
    }
}

/// 行样式计算函数：返回 `None` 表示该行用默认样式。
pub type RowStyleFn = fn(&RowStyleArgs) -> Option<TableRowStyle>;

/// 全局 row-style 注册表（名字 → 纯函数）。DSL 里 `row-style: "名字"` 按名查找，
/// 与 `TABLE_SPAN_METHODS` 同构；用 [`register_table_row_style`] 登记。
static TABLE_ROW_STYLES: once_cell::sync::Lazy<RwLock<HashMap<String, RowStyleFn>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册一个命名行样式函数，供 DSL `row-style: "名字"` 引用。
///
/// 一般在应用 `configure` 或视图 `on_create` 里调用一次即可。
/// 优先级：选中态 > 悬停态 > 行样式 > 斑马纹 > 表级背景。
pub fn register_table_row_style(name: &str, f: RowStyleFn) {
    let mut map = TABLE_ROW_STYLES.write().unwrap();
    map.insert(name.to_string(), f);
}

/// 悬浮提示（tooltip）待绘状态：渲染数据行时若命中「被截断的悬停单元格」则记下文本与格位，
/// 表体绘制完成后在表格矩形内自绘一个浮层展示全文。
#[derive(Clone, Debug)]
struct CellTooltip {
    text: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// （用户需求「表格文本要能鼠标划选并复制」）单元格纯文本的绘制几何。
///
/// 由 [`cell_text_geometry_of`](Table::cell_text_geometry_of) 一处算出，**渲染分支与划选命中共用**：
/// 省略号截断、对齐落位、树形缩进任一口径改动都会同时作用于画面与选区，不存在第二套估算。
#[derive(Clone, Debug)]
struct CellTextGeo {
    /// 全文（未截断，来自 [`cell_text`](Table::cell_text)）
    cell_text: String,
    /// 实际绘制的**首行**（可能被省略号截断）——选区下标以此计，高亮才与画面逐像素对齐
    display: String,
    /// **逐行**要绘制的文本。单行格恒 1 元（= `display`），多行格按 `\n` 拆段
    /// 后每段各自截断。绘制循环以本字段为准，`display` 只是它的首行（划选几何沿用单行口径）。
    lines: Vec<String>,
    /// 与 `lines` 等长的逐行左缘 x：居中/右对齐按**该行**实测宽分别落位，否则各行左缘参差。
    line_xs: Vec<f32>,
    /// 首行文本左缘屏幕（或内容）x
    x: f32,
    /// 首行文本顶缘 y
    y: f32,
    /// 字号（单元格固定 13）
    font_size: f32,
    /// 行距（= `font_size × 1.2`）：多行格的逐行步进，单行格不参与几何
    line_step: f32,
    /// 绘制串实测宽度（多行取各行最大值）
    w: f32,
    /// 本格内容是否**真的**看不全（行数被 `max-lines` 砍掉，或某段被 `…` 截断）。
    /// 浮层触发判据从「绘制串 != 全文」改成它：否则未截断的多行格会被误弹、
    /// 而「行数被砍」的格又因首行没超宽而不弹。
    truncated: bool,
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
/// 回调参数为 (key: String, value: ItemValue&lt;Value&gt;)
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

/// 单元格几何查询结果：全部为**屏幕逻辑像素**，与
/// `Label::render` / `Button::render` 日志里的 x/y/w/h 同一坐标系，可直接互相对账
/// （自动化点击与排障不再需要「按 DSL 字面列宽估算 + 试点」）。
///
/// 值由渲染链同一批出口算出（`col_x` / `slot_y` / `row_pitch`），因此**必然**与画面一致：
/// DSL 里 `Column width` 只是比例，容器更宽时会被 `balance_column_widths` 等比拉伸，
/// 本结构返回的是**拉伸后的实际生效值**。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableCellRect {
    /// 单元格左缘屏幕 x（含横向滚动偏移与锁定列带定位）
    pub x: f32,
    /// 单元格顶缘屏幕 y（含表头带高与垂直滚动偏移）
    pub y: f32,
    /// 单元格实际生效宽度（合并区为整块宽）
    pub width: f32,
    /// 单元格高度（合并区为跨行总高）
    pub height: f32,
    /// 该列实际生效宽度（横向滚动后被裁时仍为本列全宽）
    pub column_width: f32,
    /// 行步进（`row-height` + `row-gap`）：相邻两行顶缘间距
    pub row_pitch: f32,
    /// 所属合并区锚点行（未合并时等于查询行）
    pub anchor_row: usize,
    /// 所属合并区锚点列（未合并时等于查询列）
    pub anchor_col: usize,
    /// 合并区纵向跨行数（未合并为 1）
    pub row_span: usize,
    /// 合并区横向跨列数（未合并为 1）
    pub col_span: usize,
    /// 本格是否被合并区覆盖：为真时它自己不被绘制，可见矩形即锚点格矩形
    pub covered: bool,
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

///  后半可见行槽位：数据行（指向 `data` 下标）或分组标题带行（指向 `groups` 下标）。
///
/// 未分组时槽位表退化为 `Data(0..n)`（槽位号=数据行号，一切几何语义与改动前逐字等价）；
/// 分组时每组前插一条 `Group` 带行，成员数据行跟随其后（折叠态成员不入槽）。
/// 行级几何（渲染/命中/滚动条/拖拽）的 y↔行换算一律经 `row_slots` 间接层。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowSlot {
    Data(usize),
    Group(usize),
}

///  后半分组带行元数据：分组键（分组列单元格文本）与成员数据行下标（分组序）。
#[derive(Clone, Debug)]
struct TableGroupBand {
    key: String,
    members: Vec<usize>,
}

/// 表格控件结构体
///
/// 仿照 Tree 实现，支持数据绑定、模板布局、滚动、选择、排序，
/// 点击回调返回 (key, ItemValue) 而非索引。
/// 缩放图标缓存键：`(图标名, 目标宽, 目标高, tint 颜色 bits)`。
type IconScaledCacheKey = (String, u32, u32, u32);
pub struct Table {
    /// 表格控件的 x 坐标位置
    pub x: f32,
    /// 表格控件的 y 坐标位置
    pub y: f32,
    /// 表格控件的宽度
    pub width: f32,
    /// 表格控件的高度
    pub height: f32,

    /// DSL `id`：供 View 侧以 `global_api::with_widget_by_id::<Table>(id, ..)` 命令式寻址
    /// （滚动定位等运行期调用）。构建期由工厂统一经 `set_dsl_id` 回填。
    pub id: String,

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
    /// 行间距（DSL `row-gap`，px）：相邻两行之间额外留出的垂直空白，默认 0。
    ///
    /// 只加宽行与行之间的**缝隙**，行本身高度不变：行背景、单元格、行分隔线、单元格垂直
    /// 居中仍按 `row_height` 计算，缝隙露出表格底色；末行之后不再补 gap。
    /// 行步进（pitch）= 行高 + gap，表体内容总高 = 槽位数 × pitch - gap，
    /// 渲染 / 命中 / 悬停 / 合并区 / 拖拽插入线 / 滚动条全部按这套口径。
    pub row_gap: f32,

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
    /// 当前悬停的表头列（真实列下标）：仅鼠标落在表头带时非空，与数据区 `hovered_row/hovered_col`
    /// 互斥，专供表头标题被省略号截断时的悬停 tooltip（见 `render_header_level`）。
    hovered_header_col: Option<usize>,

    /// C3：下一次增量渲染的一次性行区间裁剪（逻辑坐标 x/y/w/h）。
    /// 仅相邻数据行 hover 且无合并单元格时写入；其余变化保持 None = 整控件重绘。
    hover_damage: std::cell::Cell<Option<(f32, f32, f32, f32)>>,
    /// 是否处于注册表脏渲染入口；全量帧必须为 false。
    incremental_render: std::cell::Cell<bool>,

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

    /// 纵/横滚动动画状态机（渐进曲线 + 惯性）。两轴各持一份，由帧驱动
    /// `advance_scroll_anim` 逐帧推进，`Cell` 承载以兼容 `&self` 探测。
    y_anim: Cell<ScrollAnimator>,
    x_anim: Cell<ScrollAnimator>,
    /// 是否启用滚动渐进曲线（DSL `scroll-easing="off"` 可关）
    pub smooth_enabled: bool,
    /// 是否启用滚动惯性（DSL `scroll-inertia="off"` 可关）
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
    /// 表头背景色（CSS 颜色串，支持 `linear-gradient(...)`）；`None` 时回退主题 `surface_color`。
    /// 与数据行同色时表头只剩一条行线，层次偏弱，需要「浅灰表头」风格时由 DSL 指定。
    pub header_bg_color: Option<String>,
    /// 表头文字颜色（CSS 颜色串）；`None` 时回退主题 `on_surface_color`。
    pub header_text_color: Option<String>,
    /// 是否启用斑马纹（隔行底纹，`stripe: true`）。默认 `false`。
    pub stripe: bool,
    /// 斑马纹行（0-based 奇数下标行）背景色（CSS 颜色串，支持渐变）；
    /// `None` 时按主题 `surface_color` 自动取一暗/一亮档，保证浅/深色主题下都可见且不刺眼。
    pub stripe_bg_color: Option<String>,

    /// 外框显式开关（DSL `border: false` / `border: true`）；`None` 时沿用旧口径
    /// （配过 `border-color` / `border-width` 或处于聚焦态才画）。
    /// 只影响外框本身：关掉外框不会连带关掉行线/列线。
    pub show_border: Option<bool>,

    /// 是否绘制行分隔线（相邻数据行之间的横线）。`None`=未写 DSL，生效值按 `true`。
    /// 显式写过本开关（`row-line: true/false`）本身即构成「要画这族线」的意图，无需再配外框。
    pub show_row_line: Option<bool>,
    /// 行分隔线宽度（px）；`None` 时默认 1。
    pub row_line_width: Option<f32>,
    /// 行分隔线颜色（CSS 颜色串，支持渐变）；`None` 时回退主题 `border_color`。
    pub row_line_color: Option<String>,
    /// 是否绘制列分隔线（相邻列之间的竖线）。`None`=未写 DSL，生效值按 `false`。
    pub show_column_line: Option<bool>,
    /// 列分隔线宽度（px）；`None` 时默认 1。
    pub column_line_width: Option<f32>,
    /// 列分隔线颜色（CSS 颜色串，支持渐变）；`None` 时回退主题 `border_color`。
    pub column_line_color: Option<String>,

    /// 是否绘制锁定带边界线（DSL `fixed-column-line`）：在左锁带右缘与右锁带左缘各画一条竖线，
    /// 位置取固定几何（不含 `scroll_offset_x`），故不随横向滚动。`None`=未写 DSL，默认关闭。
    pub show_fixed_column_line: Option<bool>,
    /// 锁定带边界线宽度（px）；`None` 时继承 `column_line_width`，再继承 1。
    pub fixed_column_line_width: Option<f32>,
    /// 锁定带边界线颜色（CSS 颜色串，支持渐变）；`None` 时继承 `column_line_color` → `border_color` → 主题色。
    pub fixed_column_line_color: Option<String>,

    /// 表头行线（表头底线 + 多级表头层间线 + 表头合并格底缘线）开关；
    /// `None` 时继承 `show_row_line`。表头与表体分属两族，可各自独立显隐与配色。
    pub header_row_line: Option<bool>,
    /// 表头行线宽度；`None` 时继承 `row_line_width`，再继承 1。
    pub header_row_line_width: Option<f32>,
    /// 表头行线颜色；`None` 时继承 `row_line_color` → `border_color` → 主题色。
    pub header_row_line_color: Option<String>,
    /// 表头列线（多级表头合并格右缘线）开关；`None` 时继承 `show_column_line`。
    pub header_column_line: Option<bool>,
    /// 表头列线宽度；`None` 时继承 `column_line_width`，再继承 1。
    pub header_column_line_width: Option<f32>,
    /// 表头列线颜色；`None` 时继承 `column_line_color` → `border_color` → 主题色。
    pub header_column_line_color: Option<String>,

    /// 单行背景覆盖表（DSL `row-bg-color: "2=#FFF7E6, u4=#F0F9EB"`）：
    /// 键既可是可见行下标（`"2"`），也可是行 `key()`；同行两者都命中时以 key 为准。
    /// 与 `row-style` 回调并存：回调给出的字段优先，缺失的字段由本表补齐。
    row_bg_map: HashMap<String, String>,
    /// 单行文字色覆盖表（DSL `row-text-color`），键值语义同 `row_bg_map`。
    row_text_map: HashMap<String, String>,

    /// 行点击回调
    click_callback: Option<TableClickCallback>,

    /// 排序列索引
    sort_column: Option<usize>,
    /// 排序方向（升序/降序）
    sort_ascending: bool,
    row_proxy: crate::component::virtual_view::RowProxy,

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

    /// （用户需求「表格文本要能鼠标划选并复制」）单元格文本选区：
    /// `(行, 列, 起字符边界, 止字符边界, 已解析的选中文本)`。
    /// 边界下标按**实际绘制串**（可能被省略号截断）计数，高亮因此与画面逐像素对齐；
    /// 文本则映射回全文取出（见 [`text_for_span`](Table::text_for_span)）。
    text_selection: Option<(usize, usize, usize, usize, String)>,
    ///  划选按下锚点：`(行, 列, 按下 x)`。
    /// 按下链路上没有 `&dyn Render`，字符边界留到首次拖拽用同源测量解析；抬起即清
    /// （`handle_mouse_drag` 每次鼠标移动都会被调用，残留锚点会让松手后的悬停继续改选区）。
    text_press: Option<(usize, usize, f32)>,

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
    /// 单元格图标的**预缩放 + tint** 位图缓存：`(src, 物理宽, 物理高, tint RGBA)` → 预乘 RGBA。
    /// 与 [`icon_cache` 的原图] 分开存，同一张 256px 源图可按不同 DPI 尺寸 / 皮肤色各留一份。
    icon_scaled_cache: RefCell<HashMap<IconScaledCacheKey, Arc<Vec<u8>>>>,

    ///  表头列拖：本次拖拽的**起拖源列真实索引**（`Some` 时表示拖的是列头，进入改列序语义）。
    /// 由 [`hit_drag_item`](Table::hit_drag_item) 在按下评估时写入，落点解析据此在「列序/行序」间分流。
    drag_col_source: Cell<Option<usize>>,
    /// 是否允许从数据行起拖（`row-draggable: false` 关闭行拖，仅保留表头列拖换序 / 列宽拖拽）。
    /// 默认 `true` 保持既有 Table 拖拽行为零回归。
    pub row_draggable: bool,

    ///  后半分组列真实下标（`None`=未分组）。行拖到可滚组列表头 → 按该列分组；
    /// 再拖到同列表头 → 解除分组。列改序时该下标随排序列同步位移。
    group_column: Option<usize>,
    /// 分组带行元数据（按分组键升序），与 `row_slots` 中 `Group` 槽引用的组号一致。
    groups: Vec<TableGroupBand>,
    /// 已折叠的分组键集合：点击分组带行切换折叠/展开，折叠组只显带行。
    collapsed_groups: HashSet<String>,
    /// 可见行槽位表：行级几何唯一权威（见 [`RowSlot`]），一切数据变更后须 [`rebuild_row_slots`](Table::rebuild_row_slots)。
    row_slots: Vec<RowSlot>,
    /// 行拖悬停期间被点亮为「松手即分组」预览的表头列（拖拽总线经 dnd_set_preview 写入，render 只读）。
    group_preview_col: Cell<Option<usize>>,

    /// 单行样式回调注册名（DSL `row-style: "名字"`）；`None` 时不生效。
    pub row_style: Option<String>,
    /// 行样式查询的单行缓存（同一行连续绘制多格：背景/多列文本各查一次会重复跑回调）。
    row_style_cache: RefCell<Option<(usize, Option<TableRowStyle>)>>,

    /// 是否允许拖拽表头列右缘调整列宽（DSL `column-resizable: false` 关闭）。
    pub columns_resizable: bool,
    /// 运行期是否改过列集/列宽/列序（命令式 `set_columns` 或用户拖拽）。
    /// 用于整树重建快照认定：静态 DSL 列不交载荷，动态列与拖拽结果须跨重建保留。
    columns_modified: Cell<bool>,
    /// 正在拖拽列宽的列下标 / 起拖屏幕 x / 起拖时列宽。`Some` 即「列宽拖拽中」，
    /// 并入 [`is_scrollbar_dragging`](Table::is_scrollbar_dragging) 以复用宿主的拖拽转发与抬起复位。
    resize_col: Option<usize>,
    resize_start_x: f32,
    resize_start_width: f32,
    /// 最近一次鼠标位置（窗口坐标）：`cursor_shape` 无坐标入参，靠它判断是否落在列宽热区。
    mouse_pos: Cell<(f32, f32)>,

    /// 树形表格（DSL `tree: true`，或绑定数据存在 children 时自动开启）。
    pub tree_enabled: bool,
    /// 树形表格是否默认展开全部节点（DSL `expand-all: true`）。
    pub tree_default_expand_all: bool,
    /// 原始（顶层）行数据；树形模式下 `data` 是由它按展开态展开后的可见扁平行。
    source_data: Vec<Box<dyn TableItemData>>,
    /// 已展开的树节点 key 集合（按 key 而非下标存储，换绑/排序后仍稳定）。
    tree_expanded: HashSet<String>,
    /// 与 `data` 平行的层级深度（0 = 顶层）。
    tree_depth: Vec<usize>,
    /// 与 `data` 平行的「有子行」标记（决定是否画折叠箭头）。
    tree_has_children: Vec<bool>,

    /// 本轮渲染命中的悬浮提示（渲染行时写入，表体绘制完成后读取并自绘）。
    cell_tooltip: RefCell<Option<CellTooltip>>,

    /// 单元格文本省略号方向：`start`/`middle`/`end`；空串=沿用既有「尾部 … 逐字回退截断」
    /// （零回归）；声明后走 `text_overflow::wrap_and_elide`（与 Label 同口径，start/middle 为新增能力）。
    pub elide: String,
    /// 单元格最大行数：`0`（缺省）= 单行渲染 + 单行截断（存量口径）；
    /// `> 0` = 单元格按数据里的**硬换行** `\n` 分段、最多画这么多行（超出砍尾并给末行加 `…`），
    /// 同时把 `row_height` 抬到容得下的高度（见 [`Table::set_max_lines`]）。
    pub max_lines: usize,
}

impl Table {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            id: String::new(),
            columns: Vec::new(),
            data: Vec::new(),
            row_layout_template: None,
            header_height: 30.0,
            row_height: 30.0,
            row_gap: 0.0,
            scroll_offset_y: 0.0,
            scroll_offset_x: 0.0,
            selected_row: None,
            selected_col: None,
            hovered_row: None,
            hovered_col: None,
            hovered_header_col: None,
            hover_damage: std::cell::Cell::new(None),
            incremental_render: std::cell::Cell::new(false),
            is_focused: false,
            is_pressed: false,
            is_dragging_scrollbar_y: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset_y: 0.0,
            is_dragging_scrollbar_x: false,
            scrollbar_drag_start_x: 0.0,
            scrollbar_drag_start_offset_x: 0.0,
            y_anim: Cell::new(ScrollAnimator::new()),
            x_anim: Cell::new(ScrollAnimator::new()),
            smooth_enabled: true,
            inertia_enabled: true,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            clicked_bg_color: None,
            header_bg_color: None,
            header_text_color: None,
            stripe: false,
            stripe_bg_color: None,
            show_border: None,
            show_row_line: None,
            row_line_width: None,
            row_line_color: None,
            show_column_line: None,
            column_line_width: None,
            column_line_color: None,
            show_fixed_column_line: None,
            fixed_column_line_width: None,
            fixed_column_line_color: None,
            header_row_line: None,
            header_row_line_width: None,
            header_row_line_color: None,
            header_column_line: None,
            header_column_line_width: None,
            header_column_line_color: None,
            row_bg_map: HashMap::new(),
            row_text_map: HashMap::new(),
            click_callback: None,
            sort_column: None,
            sort_ascending: true,
            row_proxy: crate::component::virtual_view::RowProxy::default(),
            editing_row: None,
            editing_col: None,
            editing_text: String::new(),
            last_committed: None,
            edit_overrides: HashMap::new(),
            text_selection: None,
            text_press: None,
            selectable: false,
            checkbox_width: 40.0,
            checked_rows: HashSet::new(),
            span_method: None,
            icon_cache: RefCell::new(HashMap::new()),
            icon_scaled_cache: RefCell::new(HashMap::new()),
            drag_col_source: Cell::new(None),
            row_draggable: true,
            group_column: None,
            groups: Vec::new(),
            collapsed_groups: HashSet::new(),
            row_slots: Vec::new(),
            group_preview_col: Cell::new(None),
            row_style: None,
            row_style_cache: RefCell::new(None),
            columns_resizable: true,
            columns_modified: Cell::new(false),
            resize_col: None,
            resize_start_x: 0.0,
            resize_start_width: 0.0,
            mouse_pos: Cell::new((-1.0, -1.0)),
            tree_enabled: false,
            tree_default_expand_all: false,
            source_data: Vec::new(),
            tree_expanded: HashSet::new(),
            tree_depth: Vec::new(),
            tree_has_children: Vec::new(),
            cell_tooltip: RefCell::new(None),
            elide: String::new(),
            max_lines: 0,
        }
    }

    // ========== 数据设置 ==========

    /// 重新绑定数据时退出编辑态并清空编辑覆盖缓存（行索引与数据已对应新集合）
    fn reset_edit_state_on_rebind(&mut self) {
        self.row_proxy = crate::component::virtual_view::RowProxy::identity(self.data.len());
        self.hovered_row = None;
        self.edit_overrides.clear();
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text = String::new();
        // 行样式缓存按行下标记忆，换绑后必须失效
        *self.row_style_cache.borrow_mut() = None;
        // 勾选态按行下标存储，数据重新绑定后下标语义改变，需清空
        self.checked_rows.clear();
        // 选区同样按 (行, 列) 记忆，换绑后行号指向另一条数据，必须一并作废
        self.text_selection = None;
        self.text_press = None;
        // 后半：数据整体换绑后重建可见行槽位（未分组=恒等重建，分组=按新数据重新分桶）
        self.rebuild_row_slots();
        // 换绑后行数/总高可能变小（典型如翻页翻到不足一屏的末页）：残留的 scroll_offset_y 若
        // 仍按旧值算 start_row，会越过全部新行、使表体只剩背景一条不画。据新可滚范围钳回偏移，
        // 动画目标同钳——不足一屏时 max=0 使 offset/target 一并归零、从首行起渲染；仍超一屏则
        // 保留可见位置（纯字段更新不跳顶，零回归）。
        // ⚠ 不得取消在跑的 Follow 动画：任一点击派发收尾都会 sync_view_data 无条件重推绑定数据
        // 触发换绑，scroll_to_* 系列（渐进开时只设 target、由逐帧追及落位）正是在同一次点击里
        // 启动的——换绑若复位动画，刚设的目标当场被抹掉、offset 纹丝不动（按钮看似失灵）。
        // 目标在新范围内原样续跑，越界才钳到 max。
        let max = self.get_max_scroll_offset_y();
        self.scroll_offset_y = self.scroll_offset_y.min(max).max(0.0);
        let mut a = self.y_anim.get();
        if a.target > max {
            a.target = max;
        }
        self.y_anim.set(a);
    }

    /// 设置表格数据，从泛型列表构建
    pub fn set_data<T: TableItemData + 'static>(&mut self, items: Vec<T>) {
        let items: Vec<Box<dyn TableItemData>> = items
            .into_iter()
            .map(|item| Box::new(item) as Box<dyn TableItemData>)
            .collect();
        self.set_data_from_items(items);
    }

    /// 从 Box&lt;dyn TableItemData&gt; 列表设置表格数据。
    ///
    /// 树形模式（`tree: true`，或数据自带 children）下先存为顶层数据 `source_data`，
    /// 再按展开态展开为可见扁平行 `data`；普通表格直接搬入 `data`。
    pub fn set_data_from_items(&mut self, items: Vec<Box<dyn TableItemData>>) {
        self.source_data = items;
        if !self.tree_enabled && self.source_data.iter().any(|i| i.children().is_some_and(|c| !c.is_empty())) {
            self.tree_enabled = true;
        }
        if self.tree_enabled {
            self.rebuild_tree_view();
        } else {
            self.data = std::mem::take(&mut self.source_data);
            self.row_proxy = crate::component::virtual_view::RowProxy::identity(self.data.len());
            self.tree_depth.clear();
            self.tree_has_children.clear();
        }
        self.reset_edit_state_on_rebind();
        if self.sort_column.is_some() {
            self.apply_sort();
        }
    }

    /// 从 Box<dyn Any + Send + Sync> 列表设置表格数据
    /// 返回 true 表示设置成功
    pub fn set_data_any(&mut self, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        let items: Vec<Box<dyn TableItemData>> = items
            .into_iter()
            .map(|item| Box::new(AnyTableItemData::new(item)) as Box<dyn TableItemData>)
            .collect();
        self.set_data_from_items(items);
        true
    }

    // ========== 树形表格（多级树形数据） ==========

    /// 开启/关闭树形模式（`tree: true`）。切换后按当前顶层数据重新展开。
    pub fn set_tree(&mut self, enabled: bool) {
        if self.tree_enabled == enabled {
            return;
        }
        self.tree_enabled = enabled;
        if enabled {
            // 由当前可见数据回填顶层数据（首轮从未展开过时 data 即顶层数据）
            if self.source_data.is_empty() && !self.data.is_empty() {
                self.source_data = std::mem::take(&mut self.data);
            }
            self.rebuild_tree_view();
        } else {
            self.data = std::mem::take(&mut self.source_data);
            self.tree_depth.clear();
            self.tree_has_children.clear();
            self.tree_expanded.clear();
            self.rebuild_row_slots();
        }
        self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
    }

    /// 展开全部树节点（命令式；DSL 用 `expand-all: true` 在建构期生效）。
    pub fn expand_all_tree_rows(&mut self) {
        if !self.tree_enabled {
            return;
        }
        Self::collect_tree_keys(&self.source_data, &mut self.tree_expanded);
        self.rebuild_tree_view();
    }

    /// 折叠全部树节点。
    pub fn collapse_all_tree_rows(&mut self) {
        self.tree_expanded.clear();
        // 同时关掉「默认全展开」：否则重建时 expand_all 分支会把节点又全部展开
        self.tree_default_expand_all = false;
        if self.tree_enabled {
            self.rebuild_tree_view();
            self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
        }
    }

    /// 递归收集带子行的节点 key（供 `expand_all_tree_rows` 使用）。
    fn collect_tree_keys(nodes: &[Box<dyn TableItemData>], out: &mut HashSet<String>) {
        for n in nodes {
            if let Some(kids) = n.children()
                && !kids.is_empty() {
                    out.insert(n.key());
                    Self::collect_tree_keys(&kids, out);
                }
        }
    }

    /// 按展开态把 `source_data` 递归展开为可见扁平行（`data`），并记录层级深度/子行标记。
    fn rebuild_tree_view(&mut self) {
        self.data.clear();
        self.tree_depth.clear();
        self.tree_has_children.clear();
        let src = std::mem::take(&mut self.source_data);
        let expand_all = self.tree_default_expand_all;
        Self::flatten_tree(&src, 0, &self.tree_expanded, expand_all, &mut self.data, &mut self.tree_depth, &mut self.tree_has_children);
        self.source_data = src;
        self.row_proxy = crate::component::virtual_view::RowProxy::identity(self.data.len());
        if self.sort_column.is_some() { self.apply_sort(); } else { self.rebuild_row_slots(); }
    }

    #[allow(clippy::too_many_arguments)]
    fn flatten_tree(nodes: &[Box<dyn TableItemData>], depth: usize, expanded: &HashSet<String>, expand_all: bool, out: &mut Vec<Box<dyn TableItemData>>, depths: &mut Vec<usize>, has_children: &mut Vec<bool>) {
        for n in nodes {
            let kids = n.children().unwrap_or_default();
            let has = !kids.is_empty();
            let key = n.key();
            let open = has && (expand_all || expanded.contains(&key));
            out.push(n.clone_box());
            depths.push(depth);
            has_children.push(has);
            if open {
                Self::flatten_tree(&kids, depth + 1, expanded, expand_all, out, depths, has_children);
            }
        }
    }

    /// 某可见行是否处于展开态（树形表格）。
    fn tree_row_expanded(&self, row_idx: usize) -> bool {
        match self.data.get(row_idx) {
            Some(d) => self.tree_expanded.contains(&d.key()) || self.tree_default_expand_all,
            None => false,
        }
    }

    /// 切换某可见行（节点）的展开/折叠；返回是否真的发生了变化。
    pub fn toggle_tree_row(&mut self, row_idx: usize) -> bool {
        if !self.tree_enabled || !self.tree_has_children.get(row_idx).copied().unwrap_or(false) {
            return false;
        }
        let Some(row) = self.data.get(row_idx) else { return false };
        let key = row.key();
        // 「默认全展开」是隐式态：首次手动切换时先物化成显式集合，再切目标节点，
        // 否则 expand_all 会在重建时无条件展开，用户点了折叠也展不开。
        if self.tree_default_expand_all {
            Self::collect_tree_keys(&self.source_data, &mut self.tree_expanded);
            self.tree_default_expand_all = false;
        }
        if !self.tree_expanded.remove(&key) {
            self.tree_expanded.insert(key);
        }
        // 展开/折叠会改变行序：退出编辑态并重建可见行
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text.clear();
        *self.row_style_cache.borrow_mut() = None;
        self.rebuild_tree_view();
        self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
        true
    }

    /// 树形模式下某可见行的缩进深度。
    fn tree_indent_of(&self, row_idx: usize) -> usize {
        if self.tree_enabled {
            self.tree_depth.get(row_idx).copied().unwrap_or(0)
        } else {
            0
        }
    }


    /// 清空所有数据
    pub fn clear_data(&mut self) {
        self.data.clear();
        self.source_data.clear();
        self.tree_depth.clear();
        self.tree_has_children.clear();
        self.tree_expanded.clear();
        self.reset_edit_state_on_rebind();
        self.selected_row = None;
        self.selected_col = None;
    }

    ///  把第 `from` 行移到扁平插入位 `insert`（**移除前**语义，即「插在第几行之前」）之间，
    /// 返回移动后的新行索引。
    ///
    /// 按下标存储的状态（选中/悬停/编辑行、已勾选行集、编辑覆盖缓存、最近提交记录）均按同一
    /// 移动映射位移，保证高亮与勾选跟手。**排序激活时不接管**：那时行序由排序列决定，
    /// 拖拽换序与排序语义互相矛盾，放回给应用侧 `@drop` 回调。越界或位置未变返回 `None`。
    pub fn reorder_row(&mut self, from: usize, insert: usize) -> Option<usize> {
        if self.sort_column.is_some() {
            return None;
        }
        if from >= self.data.len() {
            return None;
        }
        let to = if insert > from { insert - 1 } else { insert };
        if to >= self.data.len() || to == from {
            return None;
        }
        let item = self.data.remove(from);
        self.data.insert(to, item);
        self.selected_row = self.selected_row.map(|i| dnd_mapped_index(i, from, to));
        self.hovered_row = self.hovered_row.map(|i| dnd_mapped_index(i, from, to));
        self.editing_row = self.editing_row.map(|i| dnd_mapped_index(i, from, to));
        self.checked_rows = self.checked_rows.iter().map(|i| dnd_mapped_index(*i, from, to)).collect();
        self.edit_overrides = std::mem::take(&mut self.edit_overrides)
            .into_iter()
            .map(|((row, field), value)| ((dnd_mapped_index(row, from, to), field), value))
            .collect();
        if let Some((row, field, value)) = self.last_committed.take() {
            self.last_committed = Some((dnd_mapped_index(row, from, to), field, value));
        }
        // 后半：数据行序变了，分组视图的成员归属需按新序重算（未分组为恒等重建，零成本）
        self.rebuild_row_slots();
        Some(to)
    }

    ///  列拖回写：把可滚组（[`FixedColumn::None`]）内源列 `from_real` 移到**组内插入位**
    /// `insert_local`（「移除前」语义）。锁定列（Left/Right）不参与重排，其槽位保持不动；
    /// 仅在可滚组的实下标之间重新摆放列定义（因列内容按 `field` 取值，行数据无需跟着动）。
    /// 排序/选中/编辑/悬停等以列下标存储的状态随被拖列同步位移。越界/同位/可滚组不足两列返回 false。
    pub fn reorder_column_group(&mut self, from_real: usize, insert_local: usize) -> bool {
        let group = self.cols_in_group(FixedColumn::None);
        if group.len() < 2 {
            return false;
        }
        let pos = match group.iter().position(|&i| i == from_real) {
            Some(p) => p,
            None => return false,
        };
        let to = if insert_local > pos { insert_local - 1 } else { insert_local };
        if to == pos || to >= group.len() {
            return false;
        }
        // 取可滚组列定义、按 pos→to 搬移、回写同槽（锁定列不受影响）。
        let mut items: Vec<TableColumn> = group.iter().map(|&i| self.columns[i].clone()).collect();
        let moved = items.remove(pos);
        items.insert(to, moved);
        for (slot, item) in group.iter().zip(items) {
            self.columns[*slot] = item;
        }
        self.columns_modified.set(true);
        // 以列下标携带的状态（排序列/选中列/编辑列/悬停列/分组列）映射到新下标，仅当它指向可滚组时。
        for idx in [
            &mut self.sort_column,
            &mut self.selected_col,
            &mut self.editing_col,
            &mut self.hovered_col,
            &mut self.group_column,
        ] {
            if let Some(r) = *idx
                && let Some(p) = group.iter().position(|&i| i == r) {
                    *idx = Some(group[dnd_mapped_index(p, pos, to)]);
                }
        }
        true
    }

    ///  表头列拖落点：屏幕 x 在可滚组内按各列中点求**组内插入位** `0..=组列数`。
    fn drop_col_index_at(&self, x: f32) -> Option<usize> {
        let group = self.cols_in_group(FixedColumn::None);
        if group.is_empty() {
            return None;
        }
        let mut gx = self.group_origin_x(FixedColumn::None);
        for (local, &i) in group.iter().enumerate() {
            let w = self.columns[i].width;
            if x < gx + w * 0.5 {
                return Some(local);
            }
            gx += w;
        }
        Some(group.len())
    }

    ///  可滚组第 `local` 插入位对应的**竖向插入线**矩形（屏幕坐标，跨表高）。
    fn col_insert_rect(&self, local: usize) -> Option<(f32, f32, f32, f32)> {
        let group = self.cols_in_group(FixedColumn::None);
        if group.is_empty() {
            return None;
        }
        let mut gx = self.group_origin_x(FixedColumn::None);
        for &i in group.iter().take(local) {
            gx += self.columns[i].width;
        }
        Some((gx - 1.0, self.y, 2.0, self.height))
    }

    ///  表头某列单元格的**屏幕矩形**（起拖幽灵影像与命中回填用）：
    /// 按该列所属锁定分组求起点，累加组内前序列宽得到本列左缘，高度取表头带。
    fn col_screen_rect(&self, real: usize) -> (f32, f32, f32, f32) {
        let side = self.columns.get(real).map(|c| c.fixed).unwrap_or(FixedColumn::None);
        let group = self.cols_in_group(side);
        let mut cx = self.group_origin_x(side);
        for &i in &group {
            if i == real {
                break;
            }
            cx += self.columns[i].width;
        }
        let w = self.columns.get(real).map(|c| c.width).unwrap_or(0.0);
        (cx, self.y, w, self.header_height)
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

    /// 换肤样式重放：把已按新分组烘好的组件树中的列模板样式属性同步到活表。
    ///
    /// 表格列模板在建表时由组件树克隆进 `TableColumn.cell_template`，单元格子件由表自绘、
    /// 不在主 widget 表内，故 `set_widget_attr` 触不到它们；这里按叶列/模板子件顺序同步
    /// 样式属性（含伪类），不重建 Table、不丢列宽拖拽 / 排序 / 滚动状态。
    pub fn reapply_template_styles(&mut self, styled: &Component) {
        fn collect_leaf_columns<'a>(comps: &'a [Component], out: &mut Vec<&'a Component>) {
            for c in comps {
                if c.tag != "Column" {
                    continue;
                }
                if c.children.iter().any(|x| x.tag == "Column") {
                    collect_leaf_columns(&c.children, out);
                } else {
                    out.push(c);
                }
            }
        }
        let mut leaf_cols = Vec::new();
        collect_leaf_columns(&styled.children, &mut leaf_cols);
        for (col, styled_col) in self.columns.iter_mut().zip(leaf_cols) {
            sync_baked_styles(&mut col.cell_template, &styled_col.children);
        }
        if let Some(row_tpl) = styled
            .children
            .iter()
            .find(|c| c.tag == "TableRowLayout")
            .and_then(|c| c.children.first())
            && let Some(live) = self.row_layout_template.as_mut() {
                let mut one = vec![live.clone()];
                sync_baked_styles(&mut one, std::slice::from_ref(row_tpl));
                *live = one.remove(0);
            }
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

    /// 添加列定义（含可编辑属性）
    pub fn add_column_full(&mut self, field: &str, title: &str, width: f32, editable: bool) {
        self.columns.push(
            TableColumn::new(field, title, width)
                .with_editable(editable),
        );
    }

    /// 添加列定义（附带单元格自定义模板）：template 为该列每格按横向布局渲染的子组件集合。
    pub fn add_column_with_template(
        &mut self,
        field: &str,
        title: &str,
        width: f32,
        editable: bool,
        template: Vec<Component>,
    ) {
        self.columns.push(
            TableColumn::new(field, title, width)
                .with_editable(editable)
                .with_template(template),
        );
    }

    /// 添加列定义（含锁定列属性与可选单元格模板）：DSL 解析统一走此入口，
    /// fixed 为 FixedColumn::None 时行为与旧 add_column_full/add_column_with_template 一致。
    pub fn add_column_fixed(&mut self, field: &str, title: &str, width: f32, editable: bool, fixed: FixedColumn, template: Vec<Component>) {
        self.columns.push(
            TableColumn::new(field, title, width)
                .with_editable(editable)
                .with_template(template)
                .with_fixed(fixed),
        );
    }

    /// 追加一个已配置好的列（DSL 多级表头解析走此入口，可携带 header_chain / 宽度约束）。
    pub fn push_column(&mut self, col: TableColumn) {
        self.columns.push(col);
    }

    /// 当前列定义（只读切片；供运行期按 `field` 反查列序与宽度）。
    pub fn columns(&self) -> &[TableColumn] {
        &self.columns
    }

    /// 运行期整体替换列集（适用于 SQL 结果集等列数/列名由数据决定的动态表格）。
    /// 列宽/列序的后续拖拽结果会随 [`TableRuntimeState`] 跨整树重建保留。
    pub fn set_columns(&mut self, columns: Vec<TableColumn>) {
        self.columns = columns;
        self.columns_modified.set(true);
        self.scroll_offset_x = self.scroll_offset_x.min(self.max_scroll_x());
    }

    /// 当前列数。
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// 读取第 `col` 列当前宽度（像素）。
    pub fn column_width(&self, col: usize) -> Option<f32> {
        self.columns.get(col).map(|c| c.width)
    }

    /// 命令式设置某列宽度（自动钳进该列 `min-width`/`max-width` 区间）。
    pub fn set_column_width(&mut self, col: usize, width: f32) -> bool {
        let Some(c) = self.columns.get_mut(col) else { return false };
        let w = c.clamp_width(width);
        let changed = (w - c.width).abs() >= 0.01;
        c.width = w;
        if changed {
            self.columns_modified.set(true);
            self.scroll_offset_x = self.scroll_offset_x.min(self.max_scroll_x());
        }
        changed
    }

    /// 开关全部列的拖拽调宽能力（DSL `column-resizable: false`）。
    pub fn set_columns_resizable(&mut self, resizable: bool) {
        self.columns_resizable = resizable;
        for c in &mut self.columns {
            c.resizable = resizable;
        }
    }

    /// 各列**实际生效宽度**（`balance_column_widths` 等比拉伸与
    /// 各列 `min-width`/`max-width` clamp 之后的值，**不是** DSL 里的字面比例）。
    /// 顺序与 DSL 声明顺序一致（含锁定列）。
    pub fn column_widths(&self) -> Vec<f32> {
        self.columns.iter().map(|c| c.width).collect()
    }

    /// 某数据行 × 某列的**单元格屏幕矩形**（逻辑像素）。
    ///
    /// 与渲染链同一批出口取值：x 走 `col_x``（含锁定列带与横向滚动偏移），
    /// y 走 `slot_y``（含表头带高与纵向滚动偏移），合并区尺寸与
    /// `render_merged_anchor`` 逐字一致。
    ///
    /// 返回 `None` 不是错误，而是「该格当前不可见」：
    /// - 行/列下标越界；
    /// - 分组态下该行属于折叠组（成员不入可见槽位表）。
    pub fn cell_rect(&self, row: usize, col: usize) -> Option<TableCellRect> {
        if row >= self.data.len() || col >= self.columns.len() {
            return None;
        }
        // span-method 与分组/树形互斥（与渲染链同一门控），门控不过时网格为 None、不合并
        let slot = self.data_to_slot(row)?;
        let grid = self.span_fn_active().map(|f| self.build_span_grid(f));
        let status = grid
            .as_ref()
            .and_then(|g| g.get(slot))
            .and_then(|r| r.get(col))
            .copied();
        let covered = matches!(status, Some(CellSpan::Covered { .. }));
        let (ar, ac) = match status {
            Some(CellSpan::Covered { owner }) => owner,
            _ => (slot, col),
        };
        if ar >= self.row_slots.len() || ac >= self.columns.len() {
            return None;
        }
        let (rs, cs) = match grid
            .as_ref()
            .and_then(|g| g.get(ar))
            .and_then(|r| r.get(ac))
        {
            Some(CellSpan::Anchor { rs, cs }) => (*rs, *cs),
            _ => (1, 1),
        };
        let y = self.slot_y(ar);
        let x = self.col_x(ac);
        let width = if cs > 1 {
            (self.col_x(ac + cs) - x).max(0.0)
        } else {
            self.columns[ac].width
        };
        // 合并区高度 = 跨过行步进之和 - 末尾那段行间距（与 render_merged_anchor 同式）
        let height = if rs > 1 {
            (rs as f32 * self.row_pitch() - self.row_gap.max(0.0)).max(self.row_height)
        } else {
            self.row_height
        };
        Some(TableCellRect {
            x,
            y,
            width,
            height,
            column_width: self.columns[ac].width,
            row_pitch: self.row_pitch(),
            anchor_row: self.slot_to_data(ar)?,
            anchor_col: ac,
            row_span: rs,
            col_span: cs,
            covered,
        })
    }

    /// 表体某数据行的顶缘屏幕 y（含纵向滚动偏移）。
    /// 行属折叠组/越界时返回 `None`（同 [`cell_rect`](Self::cell_rect) 的不可见语义）。
    pub fn row_y(&self, row: usize) -> Option<f32> {
        self.data_to_slot(row).map(|slot| self.slot_y(slot))
    }

    /// 当前可见行数（分组态含分组带行）。
    pub fn visible_row_count(&self) -> usize {
        self.slot_count()
    }

    // ========== 多级表头几何 ==========

    /// 表头层数（= 最长标题链长度；扁平表头为 1）。
    pub fn header_depth(&self) -> usize {
        self.columns.iter().map(|c| c.header_chain.len()).max().unwrap_or(1).max(1)
    }

    /// 单层表头高度（`header_height` 为表头总高，多级均分）。
    fn header_level_h(&self) -> f32 {
        self.header_height / self.header_depth() as f32
    }

    /// 某列在表头第 `level` 层对应的标题链节点下标。
    ///
    /// 链首恒对齐第 0 层，其后逐层推进一个节点，层数用完后停在叶子节点（由叶子向下贯通）。
    fn header_node_at(&self, col: usize, level: usize) -> usize {
        let len = self.columns[col].header_chain.len().max(1);
        level.min(len - 1)
    }

    /// 某列标题链第 `k` 个节点在表头中的起始层与跨越层数。
    ///
    /// 非叶节点恒占 1 层，叶子节点占 `[k, depth)`：链比表头短时缺的层一律由**叶子**补齐。
    /// 旧口径相反——让短链列的上层分组节点向下扩层、叶子仍钉在最后一层，于是同一分组标题
    /// 在不同列上要求的层数不一致（横向合并时只能取最小值），中间那层既没格子绘制文字，
    /// 也没人绘制它的右缘列线与底缘行线，表现为多级表头里一整片「边框消失」的空洞。
    fn header_node_span(&self, col: usize, k: usize, depth: usize) -> (usize, usize) {
        let len = self.columns[col].header_chain.len().max(1);
        let begin = k.min(depth.saturating_sub(1));
        let end = if k + 1 >= len { depth } else { (k + 1).min(depth) };
        (begin, end.saturating_sub(begin).max(1))
    }

    /// 某列**叶子格**的顶缘 y：链长 `len` 的列，其叶子格自第 `len - 1` 层起向下贯通到底，
    /// 故可排序带随链长而变（短链列整个表头带都可点），不能统一按最底层算。
    fn header_leaf_top(&self, col: usize) -> f32 {
        let len = self.columns.get(col).map(|c| c.header_chain.len().max(1)).unwrap_or(1);
        self.y + (len - 1).min(self.header_depth() - 1) as f32 * self.header_level_h()
    }

    // ========== 列宽拖拽（表头列右缘热区） ==========

    /// 表头带内命中「列右缘调宽热区」时返回该列下标。
    ///
    /// 热区宽 ±3px，仅可滚带与左锁定带参与（右锁定带贴右缘，向外拖会被容器裁掉）；
    /// 可滚带只认落在中部视口内的右缘，避免“看不见的列也能拖”。
    fn hit_resize_border(&self, mx: f32, my: f32) -> Option<usize> {
        if !self.columns_resizable || self.columns.is_empty() {
            return None;
        }
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.header_height {
            return None;
        }
        const HOT: f32 = 3.5;
        let mut best: Option<(usize, f32)> = None;
        for side in [FixedColumn::Left, FixedColumn::None] {
            let mut x = self.group_origin_x(side);
            for &i in &self.cols_in_group(side) {
                let right = x + self.columns[i].width;
                if side == FixedColumn::None {
                    let mid0 = self.mid_x0();
                    let mid1 = mid0 + self.mid_width();
                    if right < mid0 + 1.0 || right > mid1 - 1.0 {
                        x = right;
                        continue;
                    }
                }
                if self.columns[i].resizable {
                    let d = (mx - right).abs();
                    if d <= HOT && best.is_none_or(|(_, bd)| d < bd) {
                        best = Some((i, d));
                    }
                }
                x = right;
            }
        }
        best.map(|(i, _)| i)
    }

    // ========== 单行自定义样式（row-style） ==========

    /// 设置行样式回调注册名（`None` 关闭）。
    pub fn set_row_style(&mut self, name: Option<String>) {
        self.row_style = name;
        *self.row_style_cache.borrow_mut() = None;
    }

    /// 解析 DSL 单行配色串：`"2=#FFF7E6, 4=#F0F9EB"`（也接受 `:` 作分隔符、`,` `;` 空格作项分隔符）。
    /// 返回 `(行选择子, 颜色串)` 列表；无 `=` 也无 `:` 的整段（如只写一个颜色）视作无效并跳过。
    /// 选择子必带，因此渐变值里的逗号（`linear-gradient(90deg,#fff,#000)`）会被当作项分隔拆碎后
    /// 回拼到上一条的颜色段上；若嫌绕，这种需求更适合走 `row-style` 回调。
    /// 公开给 DSL 侧（`widget_trait`）与命令式调用复用，避免两处各写一份解析。
    pub fn parse_row_color_spec(spec: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for item in spec.split([',', ';', ' ']) {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            match item.find(['=', ':']) {
                Some(pos) => {
                    let (sel, color) = (item[..pos].trim(), item[pos + 1..].trim());
                    if !sel.is_empty() && !color.is_empty() {
                        out.push((sel.to_string(), color.to_string()));
                    }
                }
                // 不含选择子的残段：上一个条目本身未闭合（典型为渐变值里的逗号），拼回去
                None => {
                    if let Some(last) = out.last_mut() {
                        last.1.push(',');
                        last.1.push_str(item);
                    }
                }
            }
        }
        out
    }

    /// 命令式设置单行背景覆盖：`selector` 为可见行下标（`"2"`）或行 `key()`；`color` 为 `None` 则撤销。
    pub fn set_row_bg_color(&mut self, selector: &str, color: Option<&str>) {
        Self::apply_row_color(&mut self.row_bg_map, selector, color);
    }

    /// 命令式设置单行文字色覆盖（语义同 [`set_row_bg_color`](Table::set_row_bg_color)）。
    pub fn set_row_text_color(&mut self, selector: &str, color: Option<&str>) {
        Self::apply_row_color(&mut self.row_text_map, selector, color);
    }

    /// 批量导入 DSL 解析结果（后写覆盖先写）。
    pub fn set_row_color_map(&mut self, bg: Vec<(String, String)>, text: Vec<(String, String)>) {
        self.row_bg_map = bg.into_iter().collect();
        self.row_text_map = text.into_iter().collect();
    }

    /// 清空全部单行颜色覆盖（换绑整套数据等场合可用）。
    pub fn clear_row_colors(&mut self) {
        self.row_bg_map.clear();
        self.row_text_map.clear();
    }

    fn apply_row_color(map: &mut HashMap<String, String>, selector: &str, color: Option<&str>) {
        match color {
            Some(c) => {
                map.insert(selector.to_string(), c.to_string());
            }
            None => {
                map.remove(selector);
            }
        }
    }

    /// 某行在 DSL 直写表里的覆盖样式（下标与 key 双通道，key 优先）；无命中返回 `None`。
    fn row_color_at(&self, row_idx: usize) -> Option<TableRowStyle> {
        if self.row_bg_map.is_empty() && self.row_text_map.is_empty() {
            return None;
        }
        let row = self.data.get(row_idx)?;
        let key = row.key();
        let idx = row_idx.to_string();
        let bg = self.row_bg_map.get(key.as_str()).or_else(|| self.row_bg_map.get(&idx)).cloned();
        let text = self.row_text_map.get(key.as_str()).or_else(|| self.row_text_map.get(&idx)).cloned();
        if bg.is_none() && text.is_none() {
            return None;
        }
        Some(TableRowStyle { bg, text })
    }

    /// 取某行的生效样式 = `row-style` 回调结果（按行下标缓存）叠加 DSL 直写覆盖。
    /// 同一字段上回调优先（它能看完整表数据再决定），回调没给出的字段由直写表补齐。
    fn row_style_at(&self, row_idx: usize) -> Option<TableRowStyle> {
        let mut out = self.row_style_callback_at(row_idx);
        let dsl = self.row_color_at(row_idx);
        match (&mut out, dsl) {
            (Some(s), Some(d)) => {
                if s.bg.is_none() {
                    s.bg = d.bg;
                }
                if s.text.is_none() {
                    s.text = d.text;
                }
                out
            }
            (Some(_), None) => out,
            (None, Some(d)) => Some(d),
            (None, None) => None,
        }
    }

    /// 取 `row-style` 回调对该行的结果（带单行缓存：同一行背景 + 多列文本连续查询不重复跑回调）。
    fn row_style_callback_at(&self, row_idx: usize) -> Option<TableRowStyle> {
        let name = self.row_style.as_ref()?;
        if let Some((ri, cached)) = &*self.row_style_cache.borrow()
            && *ri == row_idx {
                return cached.clone();
            }
        let f = {
            let map = TABLE_ROW_STYLES.read().unwrap();
            map.get(name).copied()
        };
        let f = f?;
        let row = self.data.get(row_idx)?;
        let args = RowStyleArgs {
            row: &**row,
            row_index: row_idx,
            key: row.key(),
            rows: &self.data,
        };
        let out = f(&args);
        *self.row_style_cache.borrow_mut() = Some((row_idx, out.clone()));
        out
    }

    /// 设置行布局模板（从 UI 文件的 TableRowLayout 解析而来）
    pub fn set_row_layout_template(&mut self, template: Component) {
        self.row_layout_template = Some(template);
    }

    /// 设置表级可编辑属性：为 true 时让所有列变为可编辑（等价于 DSL 中 Table 的 editable: true）
    pub fn set_editable(&mut self, editable: bool) {
        if editable {
            for col in &mut self.columns {
                col.editable = true;
            }
        }
    }

    // ========== 回调设置 ==========

    /// 设置行点击回调
    ///
    /// 回调签名为 FnMut(String, ItemValue&lt;Value&gt;)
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

    /// 获取选中行数据的 clone（作为 Box&lt;dyn Any&gt;）
    pub fn get_selected_cloned_any(&self) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.selected_row.and_then(|row| {
            self.data.get(row).map(|item| item.clone_any())
        })
    }

    // ========== 列宽自适应 ==========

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
            for col in &mut self.columns {
                // 分摊后仍需满足各列 min/max 约束（否则 max-width 会被自适应拉伸突破）
                col.width = col.clamp_width(col.width * scale);
            }
            // 把拉伸后的实际生效几何一次性打到 debug。
            // DSL `Column width` 是比例而非像素，不留这条日志就只能靠截图反推列起点
            // （本项目实测：按字面值得到 x=823 点不中，按比例位移后的 x=1235 才命中）。
            tracing::debug!(
                "Table[{}] 列宽自适应: {} table_width={:.1} avail={:.1} declared_total={:.1} scale={:.4} widths={:?} row_height={:.1} row_pitch={:.1} header_height={:.1}",
                self.id, crate::ui::widget_factory::render_scope_tag(),
                table_width, avail, total, scale, self.column_widths(),
                self.row_height, self.row_pitch(), self.header_height
            );
        }
    }

    /// 行步进（pitch）= 行高 + 行间距：相邻两槽位顶缘之间的距离。
    /// 行间距只落在这段缝隙里，行本身仍占 `row_height`；行槽位定位、命中反算、
    /// 合并区高度、拖拽插入线都必须用它，否则配了 `row-gap` 后会整体错行。
    pub fn row_pitch(&self) -> f32 {
        self.row_height + self.row_gap.max(0.0)
    }

    /// 表体内容总高 = 槽位数 × 行步进 - 行间距（末行之后不留 gap）。
    /// 滚动上限、滚动条比例、末行以下列线补齐、贴内容高度全部以它为准。
    fn content_height(&self) -> f32 {
        let count = self.slot_count();
        if count == 0 {
            return 0.0;
        }
        count as f32 * self.row_pitch() - self.row_gap.max(0.0)
    }

    /// 最大垂直滚动偏移量（总高按**可见行槽位**计，分组带行同样占一行高）
    fn get_max_scroll_offset_y(&self) -> f32 {
        let total_height = self.content_height();
        let available_height = self.height - self.header_height;
        if total_height > available_height {
            total_height - available_height
        } else {
            0.0
        }
    }

    /// 滚动指定像素量（垂直，正值=向上，scroll_offset_y 减小）。默认汇入渐进/惯性动画追及，
    /// 两开关均关时回到旧的即时落位语义（零回归）。
    pub fn scroll_by(&mut self, delta_y: f32) {
        let _ = self.scroll_y_by(delta_y);
    }

    /// 纵向滚动的「可消费」版本：无纵向溢出（内容未超过可视高）时恒返回 false，
    /// 不改动任何偏移——供宿主 ScrollView 在滚轮转发时判定「内层没得滚 ⇒ 让事件
    /// 继续外抛滚动整页」。与 [`scroll_x_by`](Table::scroll_x_by) 同一语义与口径。
    /// `scroll_by`（返回 `()`）保留作历史调用点兼容，内部即委托本方法。
    pub fn scroll_y_by(&mut self, delta_y: f32) -> bool {
        let max_offset = self.get_max_scroll_offset_y();
        if max_offset <= 0.0 || delta_y.abs() < 0.5 {
            return false;
        }
        if !self.smooth_enabled && !self.inertia_enabled {
            let old = self.scroll_offset_y;
            self.scroll_offset_y = (self.scroll_offset_y - delta_y).max(0.0).min(max_offset);
            return (self.scroll_offset_y - old).abs() >= 0.5;
        }
        let old = self.scroll_offset_y;
        let mut a = self.y_anim.get();
        let snap = a.feed(self.scroll_offset_y, max_offset, -delta_y, self.smooth_enabled, self.inertia_enabled);
        self.y_anim.set(a);
        if snap {
            self.scroll_offset_y = a.target;
        }
        // 真落位或「动画目标已偏离当前位 ≥ 0.5」都视为需重绘/需消费
        (self.scroll_offset_y - old).abs() >= 0.5 || (a.target - self.scroll_offset_y).abs() >= 0.5
    }

    /// 横向滚动指定像素量（触控板横向手势 / Shift+滚轮 / 外部宿主驱动）。
    /// 正值向右推进内容。返回 true 表示本帧需重绘（立即落位或动画待追及）。
    /// 无横向溢出（未出现滚动条）时恒返回 false，滚动容器可让事件继续外抛。
    pub fn scroll_x_by(&mut self, delta_x: f32) -> bool {
        let max_offset = self.max_scroll_x();
        if max_offset <= 0.0 || delta_x.abs() < 0.5 {
            return false;
        }
        if !self.smooth_enabled && !self.inertia_enabled {
            let old = self.scroll_offset_x;
            self.scroll_offset_x = (self.scroll_offset_x + delta_x).max(0.0).min(max_offset);
            return (self.scroll_offset_x - old).abs() >= 0.5;
        }
        let old = self.scroll_offset_x;
        let mut a = self.x_anim.get();
        let snap = a.feed(self.scroll_offset_x, max_offset, delta_x, self.smooth_enabled, self.inertia_enabled);
        self.x_anim.set(a);
        if snap {
            self.scroll_offset_x = a.target;
        }
        // 真落位变化或「目标已偏离当前位 ≥ 0.5（动画待追及）」都视为需重绘
        (self.scroll_offset_x - old).abs() >= 0.5 || (a.target - self.scroll_offset_x).abs() >= 0.5
    }

    /// 每帧推进双轴滚动动画（由 registry 顶层驱动 / 宿主 ScrollView 递归调用）。
    /// 返回 true 表示任一轴本帧有推进（需重绘），false 表示空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        let mut advanced = false;
        let mut a = self.y_anim.get();
        if let Some(val) = a.step(self.scroll_offset_y, self.get_max_scroll_offset_y(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_offset_y = val;
            self.y_anim.set(a);
            advanced = true;
        }
        let mut a = self.x_anim.get();
        if let Some(val) = a.step(self.scroll_offset_x, self.max_scroll_x(), self.smooth_enabled, self.inertia_enabled) {
            self.scroll_offset_x = val;
            self.x_anim.set(a);
            advanced = true;
        }
        advanced
    }

    /// 是否有任一轴滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().is_active() || self.x_anim.get().is_active()
    }

    /// 取消指定轴滚动动画（拖拽/跳轨为 1:1 落位语义，避免动画与拖拽互相拉扯）。
    fn cancel_scroll_anim(&mut self, is_x: bool) {
        if is_x {
            self.x_anim.get_mut().cancel();
        } else {
            self.y_anim.get_mut().cancel();
        }
    }

    /// 重建（resize/reload）后恢复垂直滚动位置：按新行高/行数与高度下的可滚范围钳制。
    /// 属瞬时定位语义：同步复位动画，避免旧 target 在新 offset 基础上被继续追及。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset_y = offset.clamp(0.0, self.get_max_scroll_offset_y());
        self.y_anim.set(ScrollAnimator::new());
    }

    /// 重建（resize/reload）后恢复横向滚动位置：按新表宽下的可滚范围钳制。
    ///
    /// 与纵向同理必须在新实例数据回填、列宽重算之后调用：`max_scroll_x` 由
    /// 「可滚列总宽 - 中部视口宽」得出，窗口拉宽后溢出量变小，越界部分自动截掉。
    /// 缺了这一步则最大化/还原一次窗口，刚滚到的第 N 列会弹回第 1 列。
    pub fn restore_scroll_offset_x(&mut self, offset: f32) {
        self.x_anim.set(ScrollAnimator::new());
        if offset <= 0.0 {
            return;
        }
        self.scroll_offset_x = offset.clamp(0.0, self.max_scroll_x());
    }

    // ========== 程序化滚动定位（scroll_to_* 系列，供 View 回调按 id 调用） ==========

    /// 纵向可视区高度（表体带高，= 表高 - 表头高）。
    fn viewport_height(&self) -> f32 {
        (self.height - self.header_height).max(0.0)
    }

    /// 数据行下标 → 可见行槽位号（后半：分组带行占独立槽位、折叠组成员不入槽，
    /// 故分组态下二者不可互用）。不在可见槽位表内（越界/折叠组成员）返回 `None`。
    fn data_to_slot(&self, row: usize) -> Option<usize> {
        self.row_slots
            .iter()
            .position(|s| matches!(s, RowSlot::Data(di) if *di == row))
    }

    /// 可滚列组内第 `real` 列的**局部坐标**（相对可滚内容左缘：前列宽累加）与该列宽；
    /// 锁定列（左/右）与越界下标返回 `None`——它们恒可见，无需也不应参与横向定位。
    fn scrollable_col_local(&self, real: usize) -> Option<(f32, f32)> {
        let col = self.columns.get(real)?;
        if col.fixed != FixedColumn::None {
            return None;
        }
        let group = self.cols_in_group(FixedColumn::None);
        let mut local = 0.0;
        for &i in &group {
            if i == real {
                return Some((local, self.columns[i].width));
            }
            local += self.columns[i].width;
        }
        None
    }

    /// 内部：纵向绝对偏移跳转。返回 true 表示有位移或动画已启动（宿主应重绘）。
    /// 三态含义见 [`ScrollJump`]：尤其 `Noop`（连发同一目标、追及未完）不得把未落位的
    /// offset 贴到动画目标上，否则一帧硬跳、与渐进曲线语义相左。
    fn do_scroll_to_y(&mut self, target: f32) -> bool {
        let max = self.get_max_scroll_offset_y();
        let mut a = self.y_anim.get();
        let jumped = a.jump_to(self.scroll_offset_y, max, target, self.smooth_enabled);
        self.y_anim.set(a);
        match jumped {
            ScrollJump::Settle => {
                let new = a.target;
                let changed = (new - self.scroll_offset_y).abs() > 0.01;
                self.scroll_offset_y = new;
                changed
            }
            ScrollJump::Follow => true,
            ScrollJump::Noop => false,
        }
    }

    /// 内部：横向绝对偏移跳转。语义与[`do_scroll_to_y`](Table::do_scroll_to_y) 一致。
    fn do_scroll_to_x(&mut self, target: f32) -> bool {
        let max = self.max_scroll_x();
        let mut a = self.x_anim.get();
        let jumped = a.jump_to(self.scroll_offset_x, max, target, self.smooth_enabled);
        self.x_anim.set(a);
        match jumped {
            ScrollJump::Settle => {
                let new = a.target;
                let changed = (new - self.scroll_offset_x).abs() > 0.01;
                self.scroll_offset_x = new;
                changed
            }
            ScrollJump::Follow => true,
            ScrollJump::Noop => false,
        }
    }

    /// 垂直滚动到指定绝对偏移（像素，正值向下、内容上移；自动钳进 `[0, 最大可滚量]`）。
    /// 返回 true 表示位置有变化或动画已启动。未开渐进曲线（DSL `scroll-easing="off"`）时
    /// 与鼠标滚轮语义保持一致——立即贴位；开着则汇入既有渐进追及动画逐帧落位。
    pub fn scroll_to_offset(&mut self, offset_y: f32) -> bool {
        self.do_scroll_to_y(offset_y)
    }

    /// 垂直滚动使数据行 `row` 的**顶缘与表头下缘对齐**（分组态自动换算数据行→可见槽位）。
    /// 末尾几行不足一屏时自动钳到底部（该行贴视口下缘而非强拉到顶部）。
    /// 行越界、或属于已折叠组的成员（不可见）时返回 false。
    pub fn scroll_to_row(&mut self, row: usize) -> bool {
        let Some(slot) = self.data_to_slot(row) else {
            return false;
        };
        let target = slot as f32 * self.row_pitch();
        self.do_scroll_to_y(target)
    }

    /// 滚动使数据行 `row` **完整可见**：已完全可见时不动（返回 false，不产生空转重绘）；
    /// 在下方被裁则最小滚动量上推至贴下缘、在上方被裁则下推至贴表头下缘；
    /// 行高超过可视区时优先贴下缘（保证行尾可读）。
    pub fn scroll_row_into_view(&mut self, row: usize) -> bool {
        let Some(slot) = self.data_to_slot(row) else {
            return false;
        };
        // 行顶按 pitch 递进；行高本身（不含行间距）决定下缘，行间距不需要滚进视口。
        let top = slot as f32 * self.row_pitch();
        let vp = self.viewport_height();
        let bottom = top + self.row_height;
        let cur = self.scroll_offset_y;
        // 完整可见口径：顶缘已进入视口且下缘未超出（含 1px 容差）→ 不动、不产生空转重绘
        if top >= cur && bottom <= cur + vp + 0.01 {
            return false;
        }
        if top >= cur && bottom > cur + vp {
            // 下方溢出：行高≤视口时贴下缘；行高>视口（贴下缘会把行头推出可视区）时贴顶部
            let target = if self.row_height <= vp { bottom - vp } else { top };
            return self.do_scroll_to_y(target);
        }
        if top < cur {
            return self.do_scroll_to_y(top);
        }
        false
    }

    /// 垂直滚动到顶部（瞬时语义下即回首行；开渐进曲线时平滑回滚）。
    pub fn scroll_to_top(&mut self) -> bool {
        self.do_scroll_to_y(0.0)
    }

    /// 垂直滚动到底部（末行/末组带贴视口下缘）。传 `f32::MAX` 由内部按当前可滚范围钳位，
    /// 因此数据行数与表高变动后无需调用方关心总高。
    pub fn scroll_to_bottom(&mut self) -> bool {
        self.do_scroll_to_y(f32::MAX)
    }

    /// 水平滚动到指定绝对偏移（像素，正值向右）。无横向溢出（未出现横滚动条）返回 false。
    /// 锁定列不参与：本偏移只作于中部可滚视口（与鼠标/滚轮的 `scroll_x_by` 同一坐标系）。
    pub fn scroll_to_offset_x(&mut self, offset_x: f32) -> bool {
        if self.max_scroll_x() <= 0.0 {
            return false;
        }
        self.do_scroll_to_x(offset_x)
    }

    /// 水平滚动使第 `col` 列（真实列下标）**完整可见**：已完整可见不动；溢出右缘则推到
    /// 该列右缘贴视口右缘（列宽>视口时改为左缘对齐，避免右侧留白）；溢出左缘则左缘对齐。
    /// 锁定列（`fixed: "left"/"right"`）恒可见 → 恒返回 false；越界下标同样返回 false。
    pub fn scroll_column_into_view(&mut self, col: usize) -> bool {
        let Some((local_x, width)) = self.scrollable_col_local(col) else {
            return false;
        };
        let mid = self.mid_width();
        if mid <= 0.0 {
            return false;
        }
        let local_right = local_x + width;
        let cur = self.scroll_offset_x;
        if local_x >= cur && local_right <= cur + mid + 0.01 {
            return false;
        }
        if local_x >= cur {
            // 右缘溢出：列宽≤视口时右缘贴右；列宽>视口时左缘对齐（否则左边被裁且尾部留白）
            let target = if width <= mid { local_right - mid } else { local_x };
            return self.do_scroll_to_x(target.min(local_x));
        }
        self.do_scroll_to_x(local_x)
    }

    // ==========  后半按列分组（行拖到表头 = 分组） ==========

    /// 可见行槽位数（含分组带行）：行级几何总高的唯一来源。
    fn slot_count(&self) -> usize {
        self.row_slots.len()
    }

    /// 槽位 `slot` 对应的数据行下标（分组带行/越界为 `None`）。
    fn slot_to_data(&self, slot: usize) -> Option<usize> {
        match self.row_slots.get(slot) {
            Some(RowSlot::Data(di)) => Some(*di),
            _ => None,
        }
    }

    /// 屏幕 y 折算可见行槽位（表头带/表格带外/越界为 `None`）。
    fn y_to_slot(&self, my: f32) -> Option<usize> {
        if self.row_height <= 0.0
            || my < self.y + self.header_height
            || my > self.y + self.height
        {
            return None;
        }
        // 按 pitch 向下取整：落在行间距内视为上一行的延伸（与 List 同口径）。
        let rel = (my - self.y - self.header_height + self.scroll_offset_y) / self.row_pitch();
        if rel < 0.0 {
            return None;
        }
        let slot = rel.floor() as usize;
        if slot < self.slot_count() {
            Some(slot)
        } else {
            None
        }
    }

    /// 槽位 `slot` 顶缘屏幕 y。
    fn slot_y(&self, slot: usize) -> f32 {
        self.y + self.header_height + slot as f32 * self.row_pitch() - self.scroll_offset_y
    }

    /// 某数据行在分组列上的分组键（与排序同口径：`get_value(field)`，无值回退空串）。
    fn group_key_at(&self, di: usize, field: &str) -> String {
        self.data
            .get(di)
            .and_then(|item| item.get_value(field))
            .unwrap_or_default()
    }

    /// 按 `group_column` 重建可见行槽位：未分组=恒等（槽位号=数据行号），
    /// 分组=按分组键稳定排序后连续分桶，每桶前插一条带行（折叠态成员不入槽）。
    /// 分组列越界（列被删/改序后失效）自动回落未分组。一切数据/列/排序变更后调用。
    fn rebuild_row_slots(&mut self) {
        self.groups.clear();
        self.row_slots.clear();
        // 槽位表重建 = 行集/行序变了（排序、分组、折叠、换序、树展开），
        // 选区里的行号已不对应当前画面，高亮必须跟着作废（拖拽中的锚点同理）。
        self.text_selection = None;
        self.text_press = None;
        // 行序/行集变了（排序、分组、拖拽换序、树展开）：按行下标记忆的样式缓存当场作废，
        // 否则排序后首个绘制行可能复用上一帧「同下标不同数据」的旧背景色（改了数据不改背景）。
        *self.row_style_cache.borrow_mut() = None;
        if self.group_column.is_some() && !self.group_column.is_some_and(|c| c < self.columns.len()) {
            self.group_column = None;
        }
        let Some(col) = self.group_column else {
            self.row_slots.extend((0..self.data.len()).filter_map(|i| self.row_proxy.view_to_source(i)).map(RowSlot::Data));
            return;
        };
        let field = self.columns[col].field.clone();
        let mut order: Vec<usize> = (0..self.data.len()).filter_map(|i| self.row_proxy.view_to_source(i)).collect();
        // 稳定排序：键相等保持原（排序/插入）序，组内成员不被打乱。
        order.sort_by_key(|&a| self.group_key_at(a, &field));
        let mut i = 0usize;
        while i < order.len() {
            let key = self.group_key_at(order[i], &field);
            let mut j = i + 1;
            while j < order.len() && self.group_key_at(order[j], &field) == key {
                j += 1;
            }
            self.groups.push(TableGroupBand { key: key.clone(), members: order[i..j].to_vec() });
            let gi = self.groups.len() - 1;
            self.row_slots.push(RowSlot::Group(gi));
            if !self.collapsed_groups.contains(&key) {
                self.row_slots.extend(order[i..j].iter().copied().map(RowSlot::Data));
            }
            i = j;
        }
    }

    /// 设置/清除分组列（`None`=解除分组），返回结构是否变化。越界列视同未分组。
    pub fn set_group_column(&mut self, col: Option<usize>) -> bool {
        let normalized = col.filter(|&c| c < self.columns.len());
        if self.group_column == normalized {
            return false;
        }
        self.group_column = normalized;
        self.rebuild_row_slots();
        // 分组/解除后总行数变了（带行入槽、折叠减行），滚动位钳到新范围。
        self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
        true
    }

    /// 当前分组列下标（`None`=未分组）。
    pub fn group_column(&self) -> Option<usize> {
        self.group_column
    }

    /// 切换某分组带行的折叠态（实机点击带行）：折叠组只显带行。
    fn toggle_group_collapsed(&mut self, gi: usize) {
        let Some(g) = self.groups.get(gi) else { return };
        let key = g.key.clone();
        if !self.collapsed_groups.remove(&key) {
            self.collapsed_groups.insert(key);
        }
        self.rebuild_row_slots();
        self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
    }

    /// span-method 与分组互斥：分组激活时不合并单元格（合并锚点几何假定槽位=数据序，
    /// 与分组带行插入冲突），命中链与渲染链统一走本门控。
    fn span_fn_active(&self) -> Option<SpanMethodFn> {
        if self.group_column.is_some() || self.tree_enabled {
            None
        } else {
            self.span_fn()
        }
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
            let mut order: Vec<usize> = (0..self.data.len()).collect();
            order.sort_by(|&a, &b| {
                let va = self.data[a].get_value(&field).unwrap_or_default();
                let vb = self.data[b].get_value(&field).unwrap_or_default();
                if ascending { va.cmp(&vb) } else { vb.cmp(&va) }
            });
            self.row_proxy = crate::component::virtual_view::RowProxy::from_order(order, self.data.len());
            self.hovered_row = None;
            // 后半：数据行序变了，分组视图需按新序重分桶（未分组为恒等重建）。
            self.rebuild_row_slots();
        }
    }

    /// 可见排序行号到源行号；选中、编辑、勾选与事件继续使用源行号。
    pub fn row_proxy(&self) -> &crate::component::virtual_view::RowProxy { &self.row_proxy }

    // ========== 模板辅助方法 ==========

    fn get_attr_px(&self, component: &Component, key: &str) -> Option<f32> {
        layout_util::attr_px(component, key)
    }

    fn is_match_parent(&self, component: &Component, key: &str) -> bool {
        layout_util::is_match_parent(component, key)
    }

    /// 解析模板文本中的变量插值（支持数据项字段值）
    fn resolve_template_with_data(&self, text: &str, index: usize, key: &str, display_value: &str, row_data: &dyn TableItemData) -> String {
        // 行模板里写 `{{...}}` 时告警一次（不改写文本，保持兼容），引导改用 `$field`/`$row.field`。
        super::list::warn_braces_in_row_template(&self.id, text);
        let mut result = text.to_string();
        let view_index = self.data_to_slot(index).unwrap_or(index);
        result = result.replace("$index", &view_index.to_string());
        result = result.replace("{{index}}", &view_index.to_string());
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

        // 单元格也支持 `$field` 取值（与 List/Tree 的 resolve_dollar_fields 同一语法），
        // 消除「按组件类型猜语法」的坑。内置 `$index/$key/$name` 已在上面整体替换，此处只处理剩余 `$ident`。
        result = self.resolve_dollar_fields(&result, index, row_data);

        // 能被用户读出来的字符串一定是错的。若整串恰为裸 `$字段` 且仍未能解析
        // （即该 `$字段` 不是本行的真实字段），说明写错了取值语法/字段名——以前静默原样画上屏。
        // 本求值每帧都跑，故仅在 **debug 构建**里 warn! 并渲染成 `[bad: $字段]`（开发期肉眼可见、
        // 可被自动化断言）；release 只保留 的 `$field` 正常解析，不逐帧刷日志、不改可见结果。
        #[cfg(debug_assertions)]
        if is_bare_dollar_token(&result) {
            tracing::warn!(
                ": Table 单元格 `$` 取值未解析（字段不存在或非取值语法），原样上屏: raw={:?} -> {:?}",
                text, result
            );
            result = format!("[bad: {}]", result);
        }

        result
    }

    /// 行数据替换后展开 `var(--token)`：让单元格图标 tint / 文字色随换肤 token 表即时联动，
    /// 不必重拉列表或重建行模型。无 `var(` 时零开销直通。
    fn resolve_cell_color_tokens(&self, raw: &str) -> String {
        if !raw.contains("var(") {
            return raw.to_string();
        }
        let tokens = crate::ui::style_sheet::style_tokens();
        huiyu_gui_ui::tree::style::attr_value_repr(
            &huiyu_gui_ui::tree::style::resolve_style_value(&AttrValue::String(raw.to_string()), &tokens),
        )
    }

    /// 把 `字段`-token（`$ident` / 等价的 `$row.ident`）逐字节扫描替换为行数据字段值；
    /// 非字段字面文本（如 `$100`、未命中的 `$price`）原样保留，扫描器本体与 List 共用
    /// [`super::list::resolve_dollar_fields_with`]。
    fn resolve_dollar_fields(&self, text: &str, index: usize, row_data: &dyn TableItemData) -> String {
        super::list::resolve_dollar_fields_with(text, |name| {
            self.edit_overrides
                .get(&(index, name.to_string()))
                .cloned()
                .or_else(|| row_data.get_value(name))
        })
    }


    /// 计算 HLayout 行模板（`TableRowLayout`）中每个子组件的水平位置和宽度。
    ///
    /// 与 List/Tree 行模板、Tab 页面模板同口径：`padding-left/right` 收缩可用宽，
    /// `space` 只在相邻可见子件之间插入（共 n-1 个 gap），`weight` 吃扣完固定宽与
    /// 间距后的余宽，hidden 子件不占位。此前只认像素宽与 `match_parent`，行模板里
    /// 声明的 `space` / `padding-*` / `weight` 全部静默失效。
    fn calc_hlayout_child_positions<'a>(
        &self,
        layout: &'a Component,
        item_x: f32,
        item_y: f32,
        item_w: f32,
        item_h: f32,
    ) -> Vec<(f32, f32, f32, &'a Component)> {
        let children = layout_util::visible_children(layout);
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let (padding_left, _padding_top, padding_right, _padding_bottom) =
            layout_util::padding(layout);
        let gap_total = layout_util::gap_total(space, children.len());

        let mut fixed_total = 0.0f32;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;
        for child in &children {
            if layout_util::is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(weight) = layout_util::attr_weight(child, "weight") {
                total_weight += weight;
            } else {
                fixed_total += layout_util::size_or(child, "width", 80.0);
            }
        }

        let remaining_width =
            (item_w - padding_left - padding_right - fixed_total - gap_total).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // `justify-content`：与 List/Tree 行模板同口径——剩余宽度没人分时才算余量，
        // 有 match_parent 子件时它已被上面平分掉；`start`／未声明 ⇒ `(0, 0)` 逐位不变。
        let main_slack = if match_parent_count > 0 { 0.0 } else { remaining_width };
        let (lead, extra_gap) =
            layout_util::justify(layout, main_slack, children.len(), total_weight > 0.0);

        let mut positions = Vec::with_capacity(children.len());
        let mut x_offset = padding_left + lead;
        for (placed, child) in children.into_iter().enumerate() {
            let w = if layout_util::is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = layout_util::attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(child, "width", 80.0)
            };
            // 子件占位高必须与两处消费方（`render_row_template` 绘制、`get_clicked_child` 命中）
            // 的口径**逐字一致**，否则「画在下面、点在上面」。此处刻意沿用 `attr_px` 而非
            // `size_or`：后者会接管 `wrap_content`，那属于另一档改造，不在 G1b 面内。
            let h = if layout_util::is_match_parent(child, "height") {
                item_h
            } else {
                layout_util::attr_px(child, "height").unwrap_or(item_h)
            };
            // 交叉轴（垂直）落位：子件比行高矮时按五级回落摆位，缺省 `"top"`
            // ⇒ 未声明任何对齐属性时恒等于 `item_y`，绘制与命中都逐位不变。
            let child_y = item_y + layout_util::v_shift(child, layout, "top", item_h, h);

            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的那段余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                x_offset += space + extra_gap;
            }
            positions.push((item_x + x_offset, child_y, w, child));
            x_offset += w;
        }
        positions
    }

    // ========== 模板渲染方法 ==========

    /// 渲染 Label 组件
    fn render_label_at(&self, args: RenderLabelAtArgs<'_>) {
    let RenderLabelAtArgs { render, component, x, y, width, height, index, key, display_value, row_data } = args;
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

        // 颜色支持行级插值（`color: {{field}}` / `color: "{{field}}"`，按行数据解析，同列内
        // `src`/`text` 的口径）：只认 `AttrValue::Color` 时插值写法会被静默丢进缺省色，
        // 「暂无报告置灰」这类按行区分的链接色就没法表达。解析失败（缺字段/非法色值）回退缺省色。
        let color = self.cell_label_color(component, index, key, display_value, row_data, theme.list_item_text_color);

        // 文字对齐走主引擎同一出口（[`layout_util::self_h_align`]）：此前裸读
        // `h-align` 字面量，单元格模板里写 `gravity` 简写属「写了不响」。缺省 `"left"`
        // 与下面 `_ =>` 档等值 ⇒ 未声明时逐像素不变。
        let h_align = layout_util::self_h_align(component, "left");

        // 以真实测量宽度定位（旧实现按 len()*字号*0.6 估算，CJK 失真致居中/右对齐错位）
        let text_width = self.measure_width(&*render, &text, font_size);
        let text_x = match h_align.to_lowercase().as_str() {
            "center" => x + (width - text_width) / 2.0,
            "right" => x + width - text_width - 8.0,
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
            let (pad_l, pad_r) = Self::cell_tag_hpad(component);
            let radius = self.get_attr_px(component, "border-radius")
                .or_else(|| self.get_attr_px(component, "radius"))
                .unwrap_or(4.0);
            let tag_w = text_width + pad_l + pad_r;
            let tag_h = (font_size + 12.0).min(height);
            let tag_x = text_x - pad_l;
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

    /// 单元格 Label 的 `color` 属性求值（供 [`Self::render_label_at`] 与测试共用）。
    ///
    /// 三种声明形态都认：
    /// - `color: #409EFF`（`AttrValue::Color`）——字面色直通；
    /// - `color: "{{field}}"`（`AttrValue::String`）——引号串保留 `{{}}` 原文，resolve 按行解析；
    /// - `color: {{field}}`（`AttrValue::Interpolation`）——裸写被词法器折成**裸字段名**
    ///   （花括号不进存储），resolve 只认带花括号的原文，这里补回花括号再走同一出口。
    ///
    /// 求值失败（字段缺失/非法色值）回退 `fallback`，不 panic。
    fn cell_label_color(
        &self,
        component: &Component,
        index: usize,
        key: &str,
        display_value: &str,
        row_data: &dyn TableItemData,
        fallback: Color,
    ) -> Color {
        let raw = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(format!("{{{{{s}}}}}")),
                _ => None,
            });
        raw.and_then(|c| crate::component::widget::widget_trait::parse_color(
            &self.resolve_cell_color_tokens(
                &self.resolve_template_with_data(&c, index, key, display_value, row_data),
            ),
        ))
        .unwrap_or(fallback)
    }

    /// 单元格 Tag 胶囊的左右内边距 `(left, right)`（ 同类收口）。
    ///
    /// 旧实现读 `get_attr_px(component, "padding")`：`padding` 只认**单个** `AttrValue::Number`，
    /// tokenizer 把 `padding: 4px 10px` 折成 `AttrValue::Values` 后这条读法直接返回 `None`，
    /// 于是简写与 `padding-*` 单边声明全部静默落回缺省 10。现改读统一出口
    /// [`layout_util::padding`]（→ `locate::get_padding`）的四值，与顶层容器同一口径。
    ///
    /// 两档护栏：
    /// - **完全未声明** ⇒ 仍取历史缺省 `(10, 10)`，既有页面逐像素不变（零回归）；
    /// - **显式声明（含 `padding: 0px`）** ⇒ 按声明值走。后者若按「四值全 0」判定会被误判成
    ///   未声明，让胶囊凭空加宽 20px，故这里以「属性键是否存在」而非「值是否为 0」分档。
    fn cell_tag_hpad(component: &Component) -> (f32, f32) {
        let declared = [
            "padding", "padding-left", "padding-right", "padding-top", "padding-bottom",
            "padding_left", "padding_right", "padding_top", "padding_bottom",
        ]
        .iter()
        .any(|k| component.attributes.contains_key(*k));
        let (pl, _pt, pr, _pb) = layout_util::padding(component);
        if declared {
            (pl.max(0.0), pr.max(0.0))
        } else {
            (10.0, 10.0)
        }
    }

    /// 渲染 Button 组件
    fn render_button_at(&self, args: RenderButtonAtArgs<'_>) {
    let RenderButtonAtArgs { render, component, x, y, width, height, index, key, display_value, is_hovered, row_data } = args;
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
        if border_width > 0.0
            && let Some(bc) = border_color {
                draw_attr = draw_attr.stroke_attr(StrokeAttr::new().line_width(border_width as u32).color_style(ColorStyle::Color(bc)));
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
    /// 返回 `(子件 x, 子件宽, 子件)`。固定宽度按 `width` 取值，`match_parent` 均分
    /// 剩余宽，`weight` 吃余宽；子件之间留 `space`（默认 6px）间隙，内容区左右各留 8px。
    ///
    /// 列模板本身没有容器节点可读 `space`/`padding`，故间距沿用历史约定：由首个可见
    /// 子件的 `space` 声明（默认 6px）给出，单元格内边距固定 8px。
    fn cell_child_positions<'a>(
        &self,
        children: &'a [Component],
        cell_x: f32,
        cell_w: f32,
    ) -> Vec<(f32, f32, &'a Component)> {
        let pad = 8.0f32;
        let visible: Vec<&'a Component> = children
            .iter()
            .filter(|c| !layout_util::is_hidden(c))
            .collect();
        let gap = visible
            .first()
            .and_then(|c| layout_util::attr_px(c, "space"))
            .unwrap_or(6.0);
        let avail = (cell_w - pad * 2.0).max(0.0);

        let mut fixed = 0.0f32;
        let mut mp_count = 0usize;
        let mut total_weight = 0.0f32;
        for c in &visible {
            if layout_util::is_match_parent(c, "width") {
                mp_count += 1;
            } else if let Some(w) = layout_util::attr_weight(c, "weight") {
                total_weight += w;
            } else {
                fixed += layout_util::size_or(c, "width", 80.0);
            }
        }
        let gaps = layout_util::gap_total(gap, visible.len());
        let remaining = (avail - fixed - gaps).max(0.0);
        let mp_w = if mp_count > 0 {
            remaining / mp_count as f32
        } else {
            0.0
        };

        let mut x = cell_x + pad;
        let mut out = Vec::with_capacity(visible.len());
        for c in visible {
            let w = if layout_util::is_match_parent(c, "width") {
                mp_w
            } else if let Some(weight) = layout_util::attr_weight(c, "weight") {
                if total_weight > 0.0 { remaining * weight / total_weight } else { 0.0 }
            } else {
                layout_util::size_or(c, "width", 80.0)
            };
            out.push((x, w, c));
            x += w + gap;
        }
        out
    }

    /// 用列模板渲染一个单元格：横向排布子件（Label/Button/Image），各自垂直居中于单元格。
    fn render_cell_template(&self, args: RenderCellTemplateArgs<'_>) {
    let RenderCellTemplateArgs { render, children, x, y, width, height, index, col_index, key, display_value, is_hovered, row_data } = args;
        if children.iter().any(super::row_template::has_stack) {
            let mut host = Component::new("HLayout".into());
            host.children = children.to_vec();
            super::row_template::render(render, &host, (x, y, width, height), &|raw| self.resolve_template_with_data(raw, index, key, display_value, row_data));
            return;
        }
        let positions = self.cell_child_positions(children, x, width);
        for (cx, cw, child) in positions {
            let ch = self
                .get_attr_px(child, "height")
                .filter(|h| *h > 0.0)
                .unwrap_or((height - 12.0).max(16.0))
                .min(height);
            let cy = y + (height - ch) / 2.0;
            // 单元格内的子件由表自绘，不经 `Label::render` /
            // `Button::render`，故以前在渲染日志里 **0 命中**（连必然存在的「在线/离线/故障」
            // 也搜不到），排障与自动化只能靠截图。补上同一格式的一行：坐标为屏幕逻辑像素，
            // 与 [`cell_rect`](Self::cell_rect) / 命中测试同一坐标系，可直接拿去点。
            // `text` 取模板里的**原始声明串**（含 `{{}}`/`$` 占位），解析后的值由行数据反推。
            // 同时输出求值后的文本（仅在与原文不同时附上），使日志可用于判断
            // 绑定是否真的生效——此前只打模板原文，既不能证明解析成功也不能证明失败。
            let raw_decl = Self::template_child_text(child);
            let resolved_decl = match child.tag.as_str() {
                "Label" | "Text" | "Button" =>
                    self.resolve_template_with_data(&raw_decl, index, key, display_value, row_data),
                _ => raw_decl.clone(),
            };
            let resolved_suffix = if raw_decl != resolved_decl {
                format!(" resolved='{}'", resolved_decl)
            } else {
                String::new()
            };
            tracing::debug!(
                "Table::render_cell_child called: {} id='{}' row={} col={} tag='{}' child_id='{}' x={:.1} y={:.1} w={:.1} h={:.1} text='{}'{}",
                crate::ui::widget_factory::render_scope_tag(),
                self.id, index, col_index, child.tag,
                Self::template_child_id(child),
                cx, cy, cw, ch,
                raw_decl,
                resolved_suffix
            );
            match child.tag.as_str() {
                "Label" | "Text" => {
                    self.render_label_at(RenderLabelAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index, key, display_value, row_data });
                }
                "Button" => {
                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index, key, display_value, is_hovered, row_data });
                }
                "Image" => {
                    self.render_image_at(RenderImageAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index, key, display_value, row_data });
                }
                _ => {}
            }
        }
    }

    /// 日志辅助：取模板子件的 DSL `id`（未写则空串）——自动化按 id 定位子件时用来对齐日志行。
    fn template_child_id(component: &Component) -> &str {
        match component.attributes.get("id") {
            Some(AttrValue::String(s)) => s.as_str(),
            _ => "",
        }
    }

    /// 日志辅助：取模板子件的文本（`text`）或图源（`src`）原始声明串，未声明则空串。
    fn template_child_text(component: &Component) -> String {
        ["text", "label", "src"]
            .iter()
            .find_map(|k| match component.attributes.get(*k) {
                Some(AttrValue::String(s)) => Some(s.clone()),
                Some(AttrValue::Interpolation(s)) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// 渲染列模板内的 `Image` 子件（图标）。`src` 支持 `{{field}}` 插值；位图经 `icon_cache`
    /// 缓存，避免每帧每格重复解码。按 Contain 等比缩放并在槽内居中。
    fn render_image_at(&self, args: RenderImageAtArgs<'_>) {
    let RenderImageAtArgs { render, component, x, y, width, height, index, key, display_value, row_data } = args;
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
        // 先按物理尺寸做面积平均(box)预缩放，再 1:1 落到像素——不能把 256px 原图直接交给
        // 后端缩到 14px：那是对原图做点采样，256px 里只有几像素宽的线条落在采样点之间就
        // 整段丢失（打印机图标的出纸口两侧、底部横线会缺，表现为「图标显示不全」）。
        // 与 `Image` 控件走同一个重采样函数（含细线保底），两张路的图标观感一致。
        let sf = render.get_scale_factor().max(1.0);
        let tw = (dw * sf).round().max(1.0) as u32;
        let th = (dh * sf).round().max(1.0) as u32;
        // 单元格 Image 的 tint（与 `Image` 控件同语义：保留 alpha、替换 RGB），
        // 支持静态色、`var(--token)` 与行字段 `{{row_tint}}`（换肤时行数据下发 token 名即可联动）。
        let raw_tint = component.attributes.get("tint")
            .and_then(|v| match v {
                AttrValue::String(s) | AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let tint_str = self.resolve_cell_color_tokens(
            &self.resolve_template_with_data(&raw_tint, index, key, display_value, row_data),
        );
        let tint = {
            let t = tint_str.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("none") {
                None
            } else {
                crate::ui::builder::parse_color(t)
            }
        };
        let tint_bits = tint.map_or(0, |t| {
            ((t.red as u32) << 24) | ((t.green as u32) << 16) | ((t.blue as u32) << 8) | (t.alpha as u32)
        });
        let cache_key = (path.clone(), tw, th, tint_bits);
        let scaled = {
            let mut cache = self.icon_scaled_cache.borrow_mut();
            if let Some(d) = cache.get(&cache_key) {
                Arc::clone(d)
            } else {
                let (sw, sh) = (decoded.width as usize, decoded.height as usize);
                let mut data = super::image::prefilter_icon(decoded.data.as_ref(), sw, sh, tw, th);
                if let Some(t) = tint {
                    for px in data.as_chunks_mut::<4>().0 {
                        let a = px[3];
                        px[0] = ((t.red as u32 * a as u32 + 127) / 255) as u8;
                        px[1] = ((t.green as u32 * a as u32 + 127) / 255) as u8;
                        px[2] = ((t.blue as u32 * a as u32 + 127) / 255) as u8;
                    }
                }
                let data = Arc::new(data);
                cache.insert(cache_key, Arc::clone(&data));
                data
            }
        };
        let img = ImageData::new_premultiplied(scaled, tw, th, dx, dy, dw, dh);
        render.draw_shape(Shape::Image(img));
    }

    // ========== 鼠标交互 ==========

    /// 处理鼠标按下事件
    ///
    /// 返回被点击行的 Some(TableClickInfo)，
    /// 如果使用了模板且点击了子组件（如 Button），额外返回 handler 名
    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) -> Option<TableClickInfo> {
        // 若正在编辑（双击自由文本编辑态），点击其它区域先提交编辑。
        // 注：点击滚动条时不提交，避免提交后退出编辑态导致紧随其后的拖拽失效。
        if self.editing_row.is_some()
            && !self.is_point_on_scrollbar_y(mx, my)
            && !self.is_point_on_scrollbar_x(mx, my)
        {
            self.commit_edit();
        }

        // （用户需求「表格文本要能鼠标划选并复制」）：按下先按纯几何重算划选锚点——
        // 命中文本格则起锚，落在其它区域（表头/滚动条/gutter/分组带/模板格/界外）则顺带清旧选区。
        // 放在所有早退分支之前，使后续各 return 路径都不需重复处理选区。
        self.begin_text_press(mx, my);

        // 检查是否点击了垂直滚动条（命中带为整条轨道，见 is_point_on_scrollbar_y）
        if self.is_point_on_scrollbar_y(mx, my) {
            // 点在滑块之外的空轨道：滑块中心先跳到光标处，再以此为起点接力拖拽
            if !self.thumb_y_hit(mx, my) {
                self.jump_scroll_y_to(my);
            }
            // 跳轨/拖拽均为瞬时落位语义：取消本轴动画避免互相拉扯
            self.cancel_scroll_anim(false);
            self.is_dragging_scrollbar_y = true;
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset_y = self.scroll_offset_y;
            return None;
        }

        // 检查是否点击了水平滚动条（命中带为整条轨道，见 is_point_on_scrollbar_x）
        if self.is_point_on_scrollbar_x(mx, my) {
            // 同上：点空轨道即跳页，点滑块则保持抓取偏移（拖拽按增量计算，不会跳手）
            if !self.thumb_x_hit(mx, my) {
                self.jump_scroll_x_to(mx);
            }
            self.cancel_scroll_anim(true);
            self.is_dragging_scrollbar_x = true;
            self.scrollbar_drag_start_x = mx;
            self.scrollbar_drag_start_offset_x = self.scroll_offset_x;
            return None;
        }

        // 检查是否在表格范围内
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        // 选择列 gutter 命中：表头切换全选，行切换该行勾选；不触发排序/选中/编辑，也不派发 @click。
        // 后半：命中分组带行的 gutter 区切换该组折叠（带行不画复选框）。
        if self.gutter_hit(mx) {
            if my <= self.y + self.header_height {
                self.toggle_all();
            } else if let Some(slot) = self.y_to_slot(my) {
                match self.row_slots[slot] {
                    RowSlot::Group(gi) => self.toggle_group_collapsed(gi),
                    RowSlot::Data(di) => self.toggle_row_checked(di),
                }
            }
            return None;
        }

        // 列宽拖拽热区优先：表头带内列右缘 ±3px 直接进入调宽拖拽，不触发排序/列序拖拽。
        if my >= self.y && my <= self.y + self.header_height
            && let Some(ci) = self.hit_resize_border(mx, my) {
                self.cancel_scroll_anim(true);
                self.resize_col = Some(ci);
                self.resize_start_x = mx;
                self.resize_start_width = self.columns[ci].width;
                return None;
            }

        // 检查是否点击了表头（hit_col 同时覆盖锁定列带与可滚带）
        if my >= self.y && my <= self.y + self.header_height {
            // 多级表头：仅叶子格所在层带参与排序，上层分组标题点击不排序；
            // 叶子格顶缘按列取（短链列的叶子自上面几层就开始贯通）。
            if let Some(i) = self.hit_col(mx)
                && my >= self.header_leaf_top(i) {
                    self.sort_by_column(i);
                    return Some(TableClickInfo {
                        row_index: 0,
                        col_index: i,
                        key: String::new(),
                        child_handler: None,
                    });
                }
            return None;
        }

        // 计算点击的行槽位并映射到数据行（后半：命中分组带行切换折叠、不选中不派发）
        let slot = self.y_to_slot(my)?;
        let row_index = match self.row_slots[slot] {
            RowSlot::Group(gi) => {
                self.toggle_group_collapsed(gi);
                return None;
            }
            RowSlot::Data(di) => di,
        };

        // 计算点击的列索引（锁定列优先，可滚列按视口内可见部分命中）
        let mut col_index = self.hit_col(mx).unwrap_or(0);

        // span-method：命中被覆盖格时，归并到覆盖它的锚点列（分组态下互斥门控不生效）
        if let Some(f) = self.span_fn_active() {
            let grid = self.build_span_grid(f);
            if let Some(CellSpan::Covered { owner }) = grid.get(slot).and_then(|r| r.get(col_index)) {
                col_index = owner.1;
            }
        }

        self.selected_row = Some(row_index);
        self.selected_col = Some(col_index);

        // 树形表格：点击首列折叠箭头切换展开/折叠（节点行仍照常选中与派发）
        if self.tree_enabled && col_index == 0 && self.tree_has_children.get(row_index).copied().unwrap_or(false) {
            let indent = self.tree_indent_of(row_index) as f32 * 14.0;
            let ax = self.col_x(0) + 4.0 + indent;
            if mx >= ax - 2.0 && mx <= ax + 14.0 {
                self.toggle_tree_row(row_index);
            }
        }

        let key = self.data[row_index].key();

        // 检查是否点击了模板中的子组件（几何按**槽位**定位，未分组时槽位=数据行号等价）
        let child_handler = self.get_clicked_child(mx, my, slot, col_index);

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

        // 计算行槽位并映射到数据行（后半：分组带行不进入编辑）
        let Some(slot) = self.y_to_slot(my) else {
            return;
        };
        let row_index = match self.row_slots[slot] {
            RowSlot::Data(di) => di,
            RowSlot::Group(_) => return,
        };

        // 计算列索引（锁定列优先）
        let col_index = self.hit_col(mx).unwrap_or(0);

        // 检查该列是否可编辑
        // span-method：命中被覆盖格 → 归并到其锚点；锚点/普通格 → 直接编辑该格（分组态互斥门控）
        let mut edit_row = row_index;
        let mut edit_col = col_index;
        if let Some(f) = self.span_fn_active() {
            let grid = self.build_span_grid(f);
            if let Some(cell) = grid.get(slot).and_then(|r| r.get(col_index))
                && let CellSpan::Covered { owner } = *cell {
                    edit_row = self.slot_to_data(owner.0).unwrap_or(row_index);
                    edit_col = owner.1;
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
        if let (Some(row), Some(col)) = (self.editing_row, self.editing_col)
            && row < self.data.len() && col < self.columns.len() {
                let field = self.columns[col].field.clone();
                let value = self.editing_text.clone();
                self.data[row].set_value(&field, &value);
                // 绑定数据多为不可变 Arc / 仅提供 getter 的 FieldGettable，set_value 常为空操作，
                // 故在表格内缓存已提交值，渲染与再次编辑时优先读取，确保编辑后单元格立即显示新值。
                self.edit_overrides.insert((row, field.clone()), value.clone());
                self.last_committed = Some((row, field, value));
            }
        self.editing_row = None;
        self.editing_col = None;
        self.editing_text = String::new();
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
            "Backspace" => {
                self.editing_text.pop();
                true
            }
            "Delete" => {
                self.editing_text.clear();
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

    /// 计算某列的屏幕起点 x（锁定列按其固定带定位，可滚列考虑水平滚动偏移）。
    fn col_x(&self, col_idx: usize) -> f32 {
        if col_idx >= self.columns.len() {
            // 越界语义：col_x(c+cs) 用于合并区宽度计算——按可滚组尾缘计算
            let mut x = self.group_origin_x(FixedColumn::None);
            for c in &self.columns {
                if c.fixed == FixedColumn::None {
                    x += c.width;
                }
            }
            return x;
        }
        let side = self.columns[col_idx].fixed;
        let mut x = self.group_origin_x(side);
        for i in self.cols_in_group(side) {
            if i == col_idx {
                break;
            }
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
        let source = self.slot_to_data(r).unwrap_or(r);
        let row: &dyn TableItemData = &*self.data[source];
        let col = &self.columns[c];
        let value_of = |ri: usize, field: &str| -> String {
            self.slot_to_data(ri).and_then(|source| self.data.get(source).map(|d| self.cell_text(source, field, &**d)))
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
                    for (rr, row) in grid.iter_mut().enumerate().skip(r).take(rs) {
                        for (cc, cell) in row.iter_mut().enumerate().skip(c).take(cs) {
                            if rr == r && cc == c {
                                continue;
                            }
                            if rr < nr && cc < nc {
                                *cell = CellSpan::Covered { owner: (r, c) };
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
        let source = self.slot_to_data(r).unwrap_or(r);
        let theme = crate::theme::get_theme();
        let x = self.col_x(c);
        let w = self.col_x(c + cs) - x;
        let y = self.y + self.header_height + (r as f32) * self.row_pitch() - self.scroll_offset_y;
        // 合并区高度 = 跨过的行步进之和 - 末尾那段行间距（末行之后不留 gap），
        // 内部行间距被合并区底色覆盖，视觉上是一整块。
        let h = (rs as f32 * self.row_pitch() - self.row_gap.max(0.0)).max(self.row_height);

        // 编辑态：合并锚点同样可编辑，铺满合并区绘制编辑框（白底 + 顶边主色 + 文本/光标）
        if self.editing_row == Some(source) && self.editing_col == Some(c) {
            // 编辑框宽度自适应：按实测文本宽度撑开（至少占满合并区），长文本 / 中文及其光标
            // 不溢出压盖相邻列；测量与绘制同源（measure_width 走主题字体族）。
            let font_size = 13.0;
            let edit_text_w = self.measure_width(&*render, &self.editing_text, font_size);
            let edit_w = w.max(edit_text_w + 12.0);

            let edit_bg = Color::rgb(255, 255, 255);
            let bg_rect = Rectangle::new(x as i32, y as i32, edit_w as i32, h as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(edit_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));
            let border_rect = Rectangle::new(x as i32, y as i32, edit_w as i32, 2);
            let border_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_attr)));

            let text_x = x + 6.0;
            let text_y = y + (h - font_size) / 2.0;
            let text_color = Color::rgb(0, 0, 0);
            let text = Text::new(text_x as i32, text_y as i32, self.editing_text.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_attr)));

            let cursor_x = text_x + edit_text_w;
            let cursor = Rectangle::new(cursor_x as i32, (y + 4.0) as i32, 1, (h - 8.0) as i32);
            let cursor_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(cursor, cursor_attr)));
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
        let cell_text = self.cell_text(source, &col.field, &*self.data[source]);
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

        // 合并区分隔线：右缘走**表体列线**这一族、底缘走**表体行线**这一族，
        // 开关与取色都在 draw_* 内部解析（跨越合并宽高，不能借外框开关一刀切）。
        self.draw_column_line_at(render, x + w, y, h);
        self.draw_row_line_span(render, x, w, y + h);
    }

    // ========== 首列复选框（选择列）辅助 ==========

    /// 选择列占用的左侧留白宽度（gutter）：未启用复选框时为 0。
    fn gutter(&self) -> f32 {
        if self.selectable { self.checkbox_width } else { 0.0 }
    }

    // ========== 锁定列（fixed column）几何 ==========

    /// 左侧锁定列总宽（不含选择列 gutter）。
    fn fixed_left_width(&self) -> f32 {
        self.columns.iter().filter(|c| c.fixed == FixedColumn::Left).map(|c| c.width).sum()
    }

    /// 右侧锁定列总宽。
    fn fixed_right_width(&self) -> f32 {
        self.columns.iter().filter(|c| c.fixed == FixedColumn::Right).map(|c| c.width).sum()
    }

    /// 可横向滚动列的内容总宽（不含 gutter 与锁定列）。
    fn scrollable_content_width(&self) -> f32 {
        self.columns.iter().filter(|c| c.fixed == FixedColumn::None).map(|c| c.width).sum()
    }

    /// 中部滚动区视口左缘（gutter + 左锁定列之后）。
    fn mid_x0(&self) -> f32 {
        self.x + self.gutter() + self.fixed_left_width()
    }

    /// 中部滚动区视口宽度。
    fn mid_width(&self) -> f32 {
        (self.width - self.gutter() - self.fixed_left_width() - self.fixed_right_width()).max(0.0)
    }

    /// 横向滚动的最小可见溢出阈值（px）。`balance_column_widths` 在构建期按表宽把 DSL
    /// 列宽等比拉伸到恰好铺满（实测总和 1509.9999 vs 视口 1510），运行期视口因 DPI
    /// 缩放 / 取整会差 1~2px。裸判定 `content > track_w` 一旦被这点残差翻转，就会画出
    /// 一条滑块宽度≈轨道宽度、实际拖不动的假横向滚动条。所有横滚判定统一走
    /// [`has_horizontal_overflow`](Table::has_horizontal_overflow)，小于阈值的溢出视为 0。
    const HSCROLL_MIN_OVERFLOW: f32 = 1.0;

    /// 可滚列总宽超出中部视口的裸差值（未过阈值）。
    fn horizontal_overflow(&self) -> f32 {
        self.scrollable_content_width() - self.mid_width()
    }

    /// 是否真正存在可见的横向溢出。绘制、命中、点击跳转、拖拽、scroll_to/滚轮
    /// 全部以此为准，杜绝「画了条却滚不动」或「浮点残差画出满宽假条」。
    fn has_horizontal_overflow(&self) -> bool {
        self.horizontal_overflow() > Self::HSCROLL_MIN_OVERFLOW
    }

    /// 最大横向滚动偏移：仅在真正溢出时返回超出量，否则为 0。
    fn max_scroll_x(&self) -> f32 {
        let over = self.horizontal_overflow();
        if over > Self::HSCROLL_MIN_OVERFLOW { over } else { 0.0 }
    }

    /// 某锁定分组的列下标（保持 DSL 声明顺序）：side=None 即可滚组。
    fn cols_in_group(&self, side: FixedColumn) -> Vec<usize> {
        self.columns.iter().enumerate()
            .filter(|(_, c)| c.fixed == side)
            .map(|(i, _)| i)
            .collect()
    }

    /// 某分组首列的屏幕起点 x：左锁组紧接 gutter，右锁组贴右缘，
    /// 可滚组从中部视口左缘出发并随 scroll_offset_x 左移。
    fn group_origin_x(&self, side: FixedColumn) -> f32 {
        match side {
            FixedColumn::Left => self.x + self.gutter(),
            FixedColumn::Right => self.x + self.width - self.fixed_right_width(),
            FixedColumn::None => self.mid_x0() - self.scroll_offset_x,
        }
    }

    /// 命中测试屏幕坐标落在哪个单元格：`(数据行下标, 真实列下标)`；
    /// 表头带返回 `(None, 列下标)`，框外返回 `None`。供宿主派发 `@doubleclick` 等通用回调。
    pub fn hit_cell_at(&self, mx: f32, my: f32) -> Option<(Option<usize>, usize)> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }
        let col = self.hit_col(mx)?;
        if my <= self.y + self.header_height {
            return Some((None, col));
        }
        let row = self.y_to_slot(my).and_then(|slot| self.slot_to_data(slot))?;
        Some((Some(row), col))
    }

    /// 命中测试屏幕 x 落在哪一列：左锁带 → 右锁带 → 可滚带（仅取中部视口内
    /// 可见部分）。无锁定列时可滚带即整内容区，与旧的逐列累加循环等价。
    fn hit_col(&self, mx: f32) -> Option<usize> {
        for side in [FixedColumn::Left, FixedColumn::Right] {
            let mut x = self.group_origin_x(side);
            for &i in &self.cols_in_group(side) {
                let w = self.columns[i].width;
                if mx >= x && mx <= x + w {
                    return Some(i);
                }
                x += w;
            }
        }
        let mid0 = self.mid_x0();
        let mid_end = mid0 + self.mid_width();
        let mut x = self.group_origin_x(FixedColumn::None);
        for &i in &self.cols_in_group(FixedColumn::None) {
            let w = self.columns[i].width;
            if mx >= x.max(mid0) && mx <= (x + w).min(mid_end) {
                return Some(i);
            }
            x += w;
        }
        None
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

    /// 已勾选行的数据 clone（作为 Box&lt;dyn Any&gt;）。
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

    // ========== （+3）当前行的对外入口 ==========

    /// 命令式设定当前选中行，命名与语义对齐
    /// [`List::set_selected_index`](crate::component::widget::list::List::set_selected_index)：
    /// 越界忽略（不夹取、不清空既有选中）、不自动滚动。
    ///
    /// 走的就是点击那条渲染分支（`selected_row == Some(row_idx)`），故首屏程序化选中的行
    /// 天然带选中底色，业务无需另铺一张图。
    pub fn set_selected_row(&mut self, index: usize) {
        if index < self.data.len() {
            self.selected_row = Some(index);
        }
    }

    /// 清除当前选中行（DSL `selected-row: none` 与 [`set_selected_row`](Table::set_selected_row) 的反操作）。
    pub fn clear_selected_row(&mut self) {
        self.selected_row = None;
    }

    /// 解析 `selected-row` 的字面量。三档返回，务必区分「没写」与「写了但表示无选中」：
    /// * `None` —— 认不出（空串以外的乱码、负数、纯文本），调用方保持原状；
    /// * `Some(None)` —— 显式清空（`none` / `off` / `false` / `no` / `clear`，以及绑定解析出的空串）；
    /// * `Some(Some(n))` —— 选中第 `n` 行；带单位（`2px`）取前导数字，与 `row-bg-color` 选择子同宽容度。
    pub fn parse_selected_row(raw: &str) -> Option<Option<usize>> {
        let v = raw.trim();
        if v.is_empty() {
            // 绑定表达式算出空串＝模型此刻没有当前行，语义上是「不选中」而不是「别动」。
            return Some(None);
        }
        if matches!(
            v.to_ascii_lowercase().as_str(),
            "none" | "off" | "false" | "no" | "clear"
        ) {
            return Some(None);
        }
        let head: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
        head.parse::<usize>().ok().map(Some)
    }

    /// `selected-row` 的统一写入口（DSL 初值与 `{{expr}}` 绑定重放共用）。返回是否发生变化，
    /// 供调用方决定要不要标脏重绘。
    ///
    /// 与 [`set_selected_row`](Table::set_selected_row) 的差别只在越界：本入口**照写下标**而不丢弃，
    /// 因为绑定常抢在数据推下之前到达（`set_data_from_items` 不清 `selected_row`），
    /// 此刻的越界只是「尚未命中」，等行集到位即自动亮起；夹取或忽略都会把这个意图弄丢。
    pub fn apply_selected_row(&mut self, raw: &str) -> bool {
        match Self::parse_selected_row(raw) {
            Some(next) => {
                let changed = self.selected_row != next;
                self.selected_row = next;
                changed
            }
            None => false,
        }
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
        // 声明了 `elide` 方向（start/middle）时走与 Label 同源的统一省略；
        // `end`/未声明沿用既有「逐字回退 + …」（measure_width 同源，零回归）。
        let mode = crate::component::widget::text_overflow::Elide::from_dsl(&self.elide);
        if mode == crate::component::widget::text_overflow::Elide::Start
            || mode == crate::component::widget::text_overflow::Elide::Middle
        {
            return crate::component::widget::text_overflow::wrap_and_elide(
                render, text, font_size, avail_w, Some(1), mode,
            )
            .into_iter()
            .next()
            .unwrap_or_else(|| text.to_string());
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

    /// 设置单元格最大行数（DSL `max-lines` / `set_attr("max-lines"…)`）。
    ///
    /// `0`（缺省）= 不启用多行：单元格逐字沿用旧单行渲染 + 单行截断（存量零回归）。
    /// `> 0` 时单元格按**硬换行**分段，最多画这么多行；同时把 `row_height` 抬到
    /// `max(现值, n × 行距 + 上下留白)`——不抬行高的话，从第 2 行起会被行带裁掉，
    /// 等于白开了开关。只向上抬、不回落：调用方改小 `max-lines` 时行高保持现状（与 `row-height` 手改同义）。
    pub fn set_max_lines(&mut self, max_lines: usize) {
        let changed = self.max_lines != max_lines;
        self.max_lines = max_lines;
        if max_lines > 0 {
            let need = max_lines as f32 * 13.0 * 1.2 + 4.0;
            if self.row_height < need {
                self.row_height = need;
            }
        }
        // 行高变化会改行步进 ⇒ 已划选的单行选区可能错位，直接作废（与新行集同口径）。
        // ⚠ 仅在**值真变了**时作废：`set_attr` 会被绑定表每帧重放，无条件清就会让选区一帧就被抹掉。
        if changed {
            self.text_selection = None;
            self.text_press = None;
        }
    }

    // ==========  单元格文本划选与复制 ==========

    /// 单元格文本的左缩进（树形首列按层级缩进并为折叠箭头留位）：渲染与划选几何共用。
    fn tree_indent_for_cell(&self, row_idx: usize, col_idx: usize) -> f32 {
        if self.tree_enabled && col_idx == 0 {
            self.tree_indent_of(row_idx) as f32 * 14.0 + 14.0
        } else {
            0.0
        }
    }

    /// 计算单元格纯文本的绘制几何（字号 / 内边距 / 省略号截断 / 对齐落位 / 垂直居中）。
    ///
    /// 本函数是 `render_row_cell` 文本分支的**唯一实现**：划选要复算同一串像素，若另写一份
    /// 迟早与画面分叉（旧实现的对齐就因估算宽度而错位）。
    ///
    /// `max-lines` 声明后认**硬换行**（数据里的 `\n`），而不是软折行：
    /// 软折行会让行数随列宽跳动，行高与「到底看不全」也跟着跳。每段各自截断到列宽，
    /// 段数超出上限时砍尾并把末行收成 `…`；未声明时逐字走旧单行路径。
    fn cell_text_geometry_of(
        &self,
        render: &dyn Render,
        cell_text: &str,
        col: &TableColumn,
        tree_indent: f32,
        x_offset: f32,
        y: f32,
    ) -> CellTextGeo {
        let font_size = 13.0;
        let line_step = font_size * 1.2;
        let left_pad = 10.0 + tree_indent;
        let right_pad = 10.0;
        // 可用宽度 = 列宽 - 左右内边距；超出则截断加省略号，保证文本不越过本列分隔线。
        let avail_w = (col.width - left_pad - right_pad).max(0.0);

        let mut lines: Vec<String> = Vec::new();
        let mut truncated;
        // 进 `CellTextGeo::cell_text` 的串（划选副本的取值面）：单行档只放首段，
        // 多行档放整串（多行档本就不参与划选，留全文便于将来扩展）。
        let mut geo_text = cell_text.to_string();
        if self.max_lines > 0 {
            let segments: Vec<&str> = cell_text.split('\n').collect();
            let cap_cut = segments.len() > self.max_lines;
            truncated = cap_cut;
            for seg in segments.iter().take(self.max_lines) {
                let fitted = self.fit_text(render, seg, font_size, avail_w);
                if fitted != *seg {
                    truncated = true;
                }
                lines.push(fitted);
            }
            if lines.is_empty() {
                lines.push(String::new());
            }
            // 行数被砍 ⇒ 末行必须让用户看出「下面还有」：补 `…`（已带则不动，不叠两个）。
            if cap_cut
                && let Some(last) = lines.last_mut()
                    && !last.ends_with('\u{2026}') {
                        let cand = format!("{}\u{2026}", last);
                        *last = if self.measure_width(render, &cand, font_size) <= avail_w {
                            cand
                        } else {
                            self.fit_text(render, &cand, font_size, avail_w)
                        };
                    }
        } else {
            // 存量口径（未声明 `max-lines`）：一格只画一行。
            // 必须**先切掉首个硬换行之后的部分**再截断：渲染层位图高度现已按实际行数算
            // 把含 `\n` 的整串交给一次 `Shape::Text` 会把后几段真的画出来、
            // 越过行带压到下一行上。切段后画面与改造前一致（只露首行），被藏起来的部分
            // 靠 `truncated` 交给悬停浮层——浮层按 `\n` 逐段排版，全文照旧看得到。
            let single = cell_text.split('\n').next().unwrap_or(cell_text);
            let mut fitted = self.fit_text(render, single, font_size, avail_w);
            let cut_by_width = fitted != single;
            let hidden_tail = single.len() != cell_text.len();
            if hidden_tail && !fitted.ends_with('\u{2026}') {
                // 有被 `\n` 藏起来的后段 ⇒ 也让用户看出「下面还有」。
                let cand = format!("{}\u{2026}", fitted);
                fitted = if self.measure_width(render, &cand, font_size) <= avail_w {
                    cand
                } else {
                    self.fit_text(render, &cand, font_size, avail_w)
                };
            }
            truncated = cut_by_width || hidden_tail;
            lines.push(fitted);
            geo_text = single.to_string();
        }

        // 逐行实测宽：居中/右对齐按各行自身宽度落位（多行时取各行最大宽作选区/日志用宽）。
        let line_ws: Vec<f32> = lines.iter().map(|l| self.measure_width(render, l, font_size)).collect();
        let line_xs: Vec<f32> = line_ws
            .iter()
            .map(|&w| match col.align {
                Alignment::Start => x_offset + left_pad,
                Alignment::Center => x_offset + (col.width - w) / 2.0,
                Alignment::End => x_offset + col.width - right_pad - w,
                Alignment::Stretch => x_offset + left_pad,
            })
            .collect();
        let w = line_ws.iter().fold(0.0f32, |acc, &v| acc.max(v));
        let x = line_xs.first().copied().unwrap_or(x_offset + left_pad);
        // 垂直落位：单行取旧式（零回归）；多行按整块居中，块高超出行高则贴行顶（底部交裁剪）。
        let y = if lines.len() == 1 {
            y + (self.row_height - font_size) / 2.0
        } else {
            let block_h = lines.len() as f32 * line_step;
            if block_h > self.row_height {
                y + 2.0
            } else {
                y + (self.row_height - block_h) / 2.0 + (line_step - font_size) / 2.0
            }
        };
        let display = lines.first().cloned().unwrap_or_default();
        CellTextGeo {
            cell_text: geo_text,
            display,
            lines,
            line_xs,
            x,
            y,
            font_size,
            line_step,
            w,
            truncated,
        }
    }

    /// 划选/复制侧的几何入口：由 (行, 列) 反查屏幕落位。
    /// x 走 [`col_x`](Table::col_x)、y 走 [`slot_y`](Table::slot_y)——与渲染链同一真源，无需任何缓存。
    fn cell_text_geometry(&self, render: &dyn Render, row_idx: usize, col_idx: usize) -> Option<CellTextGeo> {
        let col = self.columns.get(col_idx)?;
        if row_idx >= self.data.len() {
            return None;
        }
        let slot = self
            .row_slots
            .iter()
            .position(|s| matches!(s, RowSlot::Data(d) if *d == row_idx))?;
        let row_data = &self.data[row_idx];
        let cell_text = self.cell_text(row_idx, &col.field, &**row_data);
        let tree_indent = self.tree_indent_for_cell(row_idx, col_idx);
        Some(self.cell_text_geometry_of(
            render,
            &cell_text,
            col,
            tree_indent,
            self.col_x(col_idx),
            self.slot_y(slot),
        ))
    }

    /// 绘制串各字符边界的相对像素位置（长度 = 字符数 + 1，首元 0.0）。
    /// 逐字实测后按整串实测宽 `geo.w` 等比校正：既兼顾字距/连字，又保证末边界恰为文本右缘。
    fn display_bounds(&self, render: &dyn Render, geo: &CellTextGeo) -> Vec<f32> {
        let chars: Vec<char> = geo.display.chars().collect();
        if chars.is_empty() {
            return vec![0.0];
        }
        let mut widths: Vec<f32> = chars
            .iter()
            .map(|c| self.measure_width(render, &c.to_string(), geo.font_size))
            .collect();
        let sum: f32 = widths.iter().sum();
        if sum > 0.0 {
            let k = geo.w / sum;
            for w in &mut widths {
                *w *= k;
            }
        }
        let mut bounds = Vec::with_capacity(chars.len() + 1);
        bounds.push(0.0);
        let mut acc = 0.0f32;
        for w in widths {
            acc += w;
            bounds.push(acc);
        }
        bounds
    }

    /// 按下/拖拽的 x → 绘制串上最近的字符边界（0..=字符数）。
    /// 与 Input/TextArea 的「遍历边界取最近」同法：点在一半也算选中该字的一侧，
    /// 且两个锚点用同一张边界表，选区不会因左右拖拽顺序不同而抖动。
    fn display_index_at(&self, render: &dyn Render, geo: &CellTextGeo, mx: f32) -> usize {
        let bounds = self.display_bounds(render, geo);
        let mut best = f32::INFINITY;
        let mut idx = 0usize;
        for (i, rel) in bounds.iter().enumerate() {
            let d = (mx - (geo.x + rel)).abs();
            if d < best {
                best = d;
                idx = i;
            }
        }
        idx
    }

    /// 选区边界 → 待复制的文本。
    ///
    /// 下标空间是**绘制串**（高亮才能与画面逐像素对齐），取出时映射回全文：
    /// 默认/`end` 省略的绘制串 = 全文前缀 + `…`，故拖过省略号可把被它盖住的真实尾串一并取回；
    /// 声明 `elide: start|middle` 时绘制串并非全文前缀（中间也插了省略号），只能如实取可见片段。
    fn text_for_span(geo: &CellTextGeo, a: usize, b: usize) -> String {
        let full: Vec<char> = geo.cell_text.chars().collect();
        let disp: Vec<char> = geo.display.chars().collect();
        let (dlen, flen) = (disp.len(), full.len());
        if a >= b || dlen == 0 {
            return String::new();
        }
        let visible_prefix = geo.cell_text.starts_with(&geo.display)
            || (geo.display.ends_with('…')
                && geo.cell_text.starts_with(geo.display.trim_end_matches('…')));
        let (a, b) = (a.min(dlen), b.min(dlen));
        if !visible_prefix {
            return disp[a..b].iter().collect();
        }
        // 越过省略号右缘 → 视为吃到全文末尾（被省略号盖住的尾串一并复制）
        let map = |i: usize| -> usize { if i >= dlen { flen } else { i.min(flen) } };
        let (fa, fb) = (map(a), map(b));
        if fa >= fb {
            String::new()
        } else {
            full[fa..fb].iter().collect()
        }
    }

    /// 按下点命中的「可划选纯文本格」`(数据行, 列)`。
    ///
    /// 门控全部复用既有几何真源，与命中/绘制一致：表头带、选择列 gutter、滚动条命中带、
    /// 分组带行、模板格、合并格（span-method）一律不起锚——它们各有自己的拖拽语义。
    fn text_cell_at(&self, mx: f32, my: f32) -> Option<(usize, usize)> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }
        if my <= self.y + self.header_height {
            return None;
        }
        if self.gutter_hit(mx) || self.is_point_on_scrollbar_y(mx, my) || self.is_point_on_scrollbar_x(mx, my) {
            return None;
        }
        // 合并格的文本归锚点格，按本列几何划选必然错位 → 合并表整体不参与划选
        if self.span_fn_active().is_some() {
            return None;
        }
        let slot = self.y_to_slot(my)?;
        let row = match self.row_slots.get(slot)? {
            RowSlot::Data(di) => *di,
            RowSlot::Group(_) => return None,
        };
        let col = self.hit_col(mx)?;
        if row >= self.data.len() || col >= self.columns.len() || !self.columns[col].cell_template.is_empty() {
            return None;
        }
        // 多行文本格暂不参与划选——选区几何（`display_bounds` / `text_for_span`）
        // 仍按「单行 + 首行锚点」建模，多行格的每行起点与宽度都不同，硬划会与画面错位。
        // 宁可给不了 I-beam，也不给一个高亮错行、复制粘错的选区。
        if self.max_lines > 0 {
            let cell_text = self.cell_text(row, &self.columns[col].field, &*self.data[row]);
            if cell_text.contains('\n') {
                return None;
            }
        }
        Some((row, col))
    }

    /// 按下起锚：落在可划选文本格则记锚点，否则清掉旧选区（与「点别处取消选区」同义）。
    ///
    /// 由 [`handle_mouse_pressed`](Table::handle_mouse_pressed) 开头统一调用：一次判定覆盖
    /// 表头/滚动条/gutter/分组带/模板格/界外各早退分支，也让「点了别的表/别的控件」
    /// 自然清掉本表残留高亮，宿主无需额外接线。
    pub fn begin_text_press(&mut self, mx: f32, my: f32) {
        self.text_selection = None;
        self.text_press = self.text_cell_at(mx, my).map(|(r, c)| (r, c, mx));
    }

    /// 拖拽扩展选区：`mx` 与按下同一坐标基准（顶层=屏幕 x，ScrollView 内=内容 x）。
    /// 返回视觉是否变化（调用方据此标脏重绘）。
    ///
    /// 本次范围为「单格内划选」：行列始终取锚点、x 钳制到该格文本边界表的两端，
    /// 故跨行/跨格拖动都被夹在起始格内，不影响既有行选中、列宽拖拽与双击编辑语义。
    pub fn handle_text_drag(&mut self, mx: f32, render: &dyn Render) -> bool {
        let Some((row, col, anchor_x)) = self.text_press else {
            return false;
        };
        let Some(geo) = self.cell_text_geometry(render, row, col) else {
            return false;
        };
        let start = self.display_index_at(render, &geo, anchor_x);
        let end = self.display_index_at(render, &geo, mx);
        let (a, b) = if start <= end { (start, end) } else { (end, start) };
        let changed = match &self.text_selection {
            Some((r, c, s, e, _)) => *r != row || *c != col || *s != a || *e != b,
            None => true,
        };
        if changed {
            let text = Self::text_for_span(&geo, a, b);
            self.text_selection = Some((row, col, a, b, text));
        }
        changed
    }

    /// 画出选区高亮带：边界表与命中用同一张（[`display_bounds`](Table::display_bounds)），
    /// 故高亮左右缘与光标落位逐像素一致；纵向取文本行高上下各扩少许，观感与 Input 选区对齐。
    fn draw_text_selection(&self, render: &mut dyn Render, geo: &CellTextGeo, a: usize, b: usize) {
        let bounds = self.display_bounds(&*render, geo);
        let last = bounds.len() - 1;
        let x0 = geo.x + bounds[a.min(last)];
        let x1 = geo.x + bounds[b.min(last)];
        if (x1 - x0) < 0.5 {
            return;
        }
        let sel_color = crate::theme::get_theme().input_selection_color;
        let rect = Rectangle::new(x0 as i32, (geo.y - 2.0) as i32, (x1 - x0).ceil() as i32, (geo.font_size + 5.0) as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(sel_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    /// 是否正处于划选拖拽中（按下已在某文本格起锚）。
    ///
    /// 宿主（顶层 registry / 外层 ScrollView）据此在按下时登记拖拽目标、抬起时复位：
    /// 表格不公开内部字段，宿主需要一个只读判定来保持拖拽目标（与滚动条拖拽同一惯例）。
    pub fn is_text_pressing(&self) -> bool {
        self.text_press.is_some()
    }

    /// 当前选中的单元格文本（无选区或选区为空时 `None`）。
    pub fn get_selected_text(&self) -> Option<String> {
        self.text_selection
            .as_ref()
            .map(|s| s.4.clone())
            .filter(|t| !t.is_empty())
    }

    /// 是否已有可复制的选区（供 Ctrl+C 门控与门禁断言）。
    pub fn has_text_selection(&self) -> bool {
        self.get_selected_text().is_some()
    }

    /// 只清选区、保留按下锚点：换绑数据、排序、行序重算后调用，避免残留旧行号的高亮。
    pub fn clear_text_selection(&mut self) {
        self.text_selection = None;
    }

    /// Ctrl+C：把选中文本写入系统剪贴板。返回是否消费本次按键（有非空选区才算消费）。
    pub fn copy_selected_text(&self) -> bool {
        match self.get_selected_text() {
            Some(text) => {
                crate::platform::clipboard_put(&text);
                true
            }
            None => false,
        }
    }

    /// 检测是否点击了模板中的子组件（如带 @click 的 Button）。
    /// 优先行级模板（TableRowLayout）；无行模板时按被点击列的单元格自定义模板做命中测试。
    pub fn get_clicked_child(&self, mx: f32, my: f32, row: usize, col: usize) -> Option<String> {
        // 行级模板路径
        if let Some(template) = self.row_layout_template.as_ref() {
            let item_height = self.get_attr_px(template, "height").unwrap_or(self.row_height);
            // 行高决定行内子件占位，行的落位步进是 pitch（含行间距）。
            let item_y = self.y + self.header_height - self.scroll_offset_y + row as f32 * self.row_pitch();
            if super::row_template::has_stack(template) {
                let data = self.data.get(self.slot_to_data(row)?)?;
                let key = data.key();
                let display = data.display_value();
                return super::row_template::hit(template, (self.x - self.scroll_offset_x, item_y, self.width, item_height), &|raw| self.resolve_template_with_data(raw, self.slot_to_data(row).unwrap_or(row), &key, &display, &**data), mx, my).map(|h| h.0);
            }
            let child_positions = self.calc_hlayout_child_positions(template, self.x - self.scroll_offset_x, item_y, self.width, item_height);
            for (child_x, child_y, child_width, child) in child_positions {
                let child_height = if self.is_match_parent(child, "height") {
                    item_height
                } else {
                    self.get_attr_px(child, "height").unwrap_or(item_height)
                };
                // 命中区与绘制同口径（`calc_hlayout_child_positions` 已按交叉轴算好 y），
                // 否则子件按 `gravity` 下移后半截点不动。未声明时 child_y == item_y，逐位不变。
                if mx >= child_x && mx <= child_x + child_width
                    && my >= child_y && my <= child_y + child_height
                    && let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                        return Some(handler.clone());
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
        let cell_y = self.y + self.header_height - self.scroll_offset_y + row as f32 * self.row_pitch();
        if col_def.cell_template.iter().any(super::row_template::has_stack) {
            let source = self.slot_to_data(row)?;
            let data = self.data.get(source)?;
            let key = data.key();
            let display = data.display_value();
            let mut host = Component::new("HLayout".into());
            host.children = col_def.cell_template.clone();
            return super::row_template::hit(&host, (cell_x, cell_y, col_def.width, self.row_height), &|raw| self.resolve_template_with_data(raw, source, &key, &display, &**data), mx, my).map(|h| h.0);
        }
        let positions = self.cell_child_positions(&col_def.cell_template, cell_x, col_def.width);
        for (cx, cw, child) in positions {
            let ch = self
                .get_attr_px(child, "height")
                .filter(|h| *h > 0.0)
                .unwrap_or((self.row_height - 12.0).max(16.0))
                .min(self.row_height);
            let cy = cell_y + (self.row_height - ch) / 2.0;
            if mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch
                && let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                    return Some(handler.clone());
                }
        }
        None
    }

    /// 处理鼠标释放
    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar_y = false;
        self.is_dragging_scrollbar_x = false;
        // 划选锚点抬起即清（选区本身保留，供 Ctrl+C）。
        // 拖拽派发不分按键状态都会进 `handle_mouse_drag`，残留锚点会让松手后的悬停移动继续改选区。
        self.text_press = None;
        // 列宽拖拽收尾：列宽变后横向可滚范围可能变小，残留偏移钳回
        if self.resize_col.take().is_some() {
            let max = self.max_scroll_x();
            self.scroll_offset_x = self.scroll_offset_x.min(max);
        }
    }

    /// 是否正在拖拽自身的滚动条或列宽。
    ///
    /// 宿主（顶层 registry / 外层 ScrollView）据此判定「本次鼠标移动该不该喂给表格」：
    /// 表格不是自述拖拽态的公开字段，宿主需要这个只读判定来保持拖拽目标、驱动增量重绘。
    /// 列宽拖拽与滚动条拖拽共用同一条拖拽转发/抬起复位通道，故一并归入。
    pub fn is_scrollbar_dragging(&self) -> bool {
        self.is_dragging_scrollbar_y || self.is_dragging_scrollbar_x || self.resize_col.is_some()
    }

    /// 供外层滚动容器转发的悬停处理：更新悬停行/列，
    /// 返回视觉是否发生变化（true 时调用方需登记该子件为脏并重绘）。
    pub fn handle_mouse_move_changed(&mut self, mx: f32, my: f32) -> bool {
        let old_row = self.hovered_row;
        let old_col = self.hovered_col;
        let old_header = self.hovered_header_col;
        self.handle_mouse_move(mx, my);
        let changed = old_row != self.hovered_row
            || old_col != self.hovered_col
            || old_header != self.hovered_header_col;
        self.hover_damage.set(None);
        if changed && self.can_clip_hover(old_header) {
            self.hover_damage.set(self.hover_damage_rect(old_row));
        }
        changed
    }

    /// C3 限定准入：表头 hover、合并单元格、滚动/拖拽状态都不做行裁剪。
    fn can_clip_hover(&self, old_header: Option<usize>) -> bool {
        crate::component::widget::widget_trait::c3_hover_clip_enabled()
            && old_header.is_none()
            && self.hovered_header_col.is_none()
            && self.span_method.is_none()
            && !self.is_scrollbar_dragging()
            && !self.scroll_anim_active()
    }

    /// 计算旧/新 hover 行的并集。只接受相邻两个槽位；远距离跳行或并集过大时回退整控件。
    fn hover_damage_rect(&self, old_row: Option<usize>) -> Option<(f32, f32, f32, f32)> {
        let slot_of = |row: usize| self.row_slots.iter().position(|s| matches!(s, RowSlot::Data(di) if *di == row));
        let old_slot = old_row.and_then(slot_of);
        let new_slot = self.hovered_row.and_then(slot_of);
        let (lo, hi) = match (old_slot, new_slot) {
            (Some(a), Some(b)) => (a.min(b), a.max(b)),
            (Some(a), None) | (None, Some(a)) => (a, a),
            (None, None) => return None,
        };
        if hi - lo > 1 {
            return None;
        }
        // 滚动后 `slot_y(0) = y + header_height - scroll_offset_y` 会落进表头带；
        // 裁剪顶缘必须钳到表头下缘，否则 C3 增量帧用行底色铺满该带时会涂掉表头下半截、
        // 再画上首行数据，表现为「有时候表头被盖住半截」。与全量 render() 的数据区
        // push_clip(self.y + self.header_height) 同口径。
        let header_bottom = self.y + self.header_height;
        let y0 = (self.slot_y(lo) - 1.0).max(header_bottom);
        let y1 = self.slot_y(hi) + self.row_height + 1.0;
        if y1 <= y0 {
            return None;
        }
        let rect = (self.x, y0, self.width, y1 - y0);
        // 并集超过表格 30% 时，局部裁剪省不下多少像素，直接走整控件更简单。
        if rect.3 > (self.height * 0.30).max(self.row_pitch() * 2.0)
            || rect.1 <= self.y + 2.0
            || rect.1 + rect.3 >= self.y + self.height - 2.0
        {
            return None;
        }
        Some(rect)
    }

    /// 处理滚动条拖拽 / 列宽拖拽；返回视觉是否真的变了（调用方据此标脏重绘）
    pub fn handle_mouse_drag(&mut self, mx: f32, my: f32) -> bool {
        // 列宽拖拽：按「起拖列宽 + 位移」重算，并按列 min/max 约束钳位
        if let Some(ci) = self.resize_col {
            if ci >= self.columns.len() {
                self.resize_col = None;
                return false;
            }
            let target = self.columns[ci].clamp_width(self.resize_start_width + (mx - self.resize_start_x));
            if (target - self.columns[ci].width).abs() >= 0.5 {
                self.columns[ci].width = target;
                self.columns_modified.set(true);
                let max = self.max_scroll_x();
                self.scroll_offset_x = self.scroll_offset_x.min(max);
                return true;
            }
            return false;
        }
        let old_offset_x = self.scroll_offset_x;
        let old_offset_y = self.scroll_offset_y;
        // 垂直滚动条拖拽
        if self.is_dragging_scrollbar_y {
            // 拖拽为 1:1 直接落位：幂等取消动画，防安卓触屏合成滚轮喂入的动画与拖拽叠加
            self.cancel_scroll_anim(false);
            let total_height = self.content_height();
            let available_height = self.height - self.header_height;
            if total_height > available_height && total_height > 0.0 {
                let scrollbar_height = self.vertical_thumb_height();
                let scrollable_range = available_height - scrollbar_height;
                if scrollable_range > 0.0 {
                    let max_offset = total_height - available_height;
                    let delta_pixels = my - self.scrollbar_drag_start_y;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset_y = (self.scrollbar_drag_start_offset_y + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }

        // 水平滚动条拖拽：轨道为中部可滚视口（锁定列/选择列 gutter 不参与），
        // 内容宽度为可滚列总宽
        if self.is_dragging_scrollbar_x {
            self.cancel_scroll_anim(true);
            let content = self.scrollable_content_width();
            let track_w = self.mid_width().max(1.0);
            let max_offset = self.max_scroll_x();
            if self.has_horizontal_overflow() && content > 0.0 && max_offset > 0.0 {
                let scrollbar_width = (track_w * (track_w / content)).max(10.0);
                let scrollable_range = track_w - scrollbar_width;
                if scrollable_range > 0.0 {
                    let delta_pixels = mx - self.scrollbar_drag_start_x;
                    let delta_scroll = (delta_pixels / scrollable_range) * max_offset;
                    self.scroll_offset_x = (self.scrollbar_drag_start_offset_x + delta_scroll).max(0.0).min(max_offset);
                }
            }
        }
        (self.scroll_offset_x - old_offset_x).abs() >= 0.5 || (self.scroll_offset_y - old_offset_y).abs() >= 0.5
    }

    /// 垂直滚动条命中带：整条轨道（表头以下的右侧竖带）而非仅滑块。
    /// 滑块只有 6px 宽，按滑块几何判定命中会让用户「明明看见条却点不动」，
    /// 故放宽到 10px 竖带（与叠加条带同宽）；轨道纵向覆盖整个数据区，点空处跳转、点滑块拖动。
    /// 代价：右侧 10px 内的单元格不再响应选中——那条带本来就被滚动条盖住。
    fn is_point_on_scrollbar_y(&self, mx: f32, my: f32) -> bool {
        if self.scrollbar_y_rect().is_none() {
            return false;
        }
        mx >= self.x + self.width - 10.0 && mx <= self.x + self.width
            && my >= self.y + self.header_height && my <= self.y + self.height
    }

    /// 横向滚动条命中带：整条轨道（中部可滚视口宽、锁定列与选择列不参与）。
    /// 同理不按 6px 滑块几何判定，纵向取叠加条带自身的 8px 高度。
    fn is_point_on_scrollbar_x(&self, mx: f32, my: f32) -> bool {
        if self.scrollbar_x_rect().is_none() {
            return false;
        }
        mx >= self.mid_x0() && mx <= self.mid_x0() + self.mid_width()
            && my >= self.y + self.height - 8.0 && my <= self.y + self.height
    }

    /// 按下点是否落在横向滑块本体上（落在其上则保持抓取偏移、不做跳页）
    fn thumb_x_hit(&self, mx: f32, my: f32) -> bool {
        self.scrollbar_x_rect()
            .map(|(tx, ty, tw)| mx >= tx && mx <= tx + tw && my >= ty && my <= ty + 6.0)
            .unwrap_or(false)
    }

    /// 按下点是否落在纵向滑块本体上
    fn thumb_y_hit(&self, mx: f32, my: f32) -> bool {
        self.scrollbar_y_rect()
            .map(|(tx, ty, th)| mx >= tx && mx <= tx + 6.0 && my >= ty && my <= ty + th)
            .unwrap_or(false)
    }

    /// 点击横向空轨道：滑块中心跳到光标处（轨道比例反算为滚动偏移）
    fn jump_scroll_x_to(&mut self, mx: f32) {
        let content = self.scrollable_content_width();
        let track_w = self.mid_width();
        let max_offset = self.max_scroll_x();
        if !self.has_horizontal_overflow() || max_offset <= 0.0 {
            return;
        }
        let thumb_w = (track_w * (track_w / content)).max(10.0);
        let usable = (track_w - thumb_w).max(1.0);
        let ratio = ((mx - self.mid_x0() - thumb_w / 2.0) / usable).clamp(0.0, 1.0);
        self.scroll_offset_x = ratio * max_offset;
    }

    /// 点击纵向空轨道：滑块中心跳到光标处
    fn jump_scroll_y_to(&mut self, my: f32) {
        let total_height = self.content_height();
        let available_height = self.height - self.header_height;
        if total_height <= available_height || total_height <= 0.0 {
            return;
        }
        let max_offset = total_height - available_height;
        let thumb_h = self.vertical_thumb_height();
        let usable = (available_height - thumb_h).max(1.0);
        let ratio = ((my - self.y - self.header_height - thumb_h / 2.0) / usable).clamp(0.0, 1.0);
        self.scroll_offset_y = ratio * max_offset;
    }

    /// 垂直滑块相对轨道（可视数据区）高度的最大占比。
    ///
    /// 标准比例公式 `available² / total` 在「内容刚过一屏」时会退化成几乎占满轨道的
    /// 大长条：23 行数据、可视 9 行 ⇒ 滑块占轨道 39%，既不好看也让可拖动余量局促。
    /// 给比例结果封顶到轨道的 1/4，内容远超一屏时比例本就低于上限、行为不变，
    /// 仅压缩「刚过一屏」这一段；最小 10px 保留以供点按/拖动。
    const VERTICAL_THUMB_MAX_RATIO: f32 = 0.25;

    /// 垂直滑块高度的唯一真源：绘制 [`Self::scrollbar_y_rect`]、点击跳页
    /// [`Self::jump_scroll_y_to`]、拖拽映射 [`Self::handle_mouse_drag`] 三处共用，
    /// 避免各自套公式造成「画在新位置、拖在旧位置」分叉。
    fn vertical_thumb_height(&self) -> f32 {
        let total = self.content_height();
        let available = self.height - self.header_height;
        if total <= available || total <= 0.0 || available <= 0.0 {
            return 0.0;
        }
        let proportional = available * (available / total);
        proportional.min(available * Self::VERTICAL_THUMB_MAX_RATIO).max(10.0)
    }

    fn scrollbar_y_rect(&self) -> Option<(f32, f32, f32)> {
        let total_height = self.content_height();
        let available_height = self.height - self.header_height;
        if total_height > available_height && total_height > 0.0 {
            let max_scroll = total_height - available_height;
            let scrollbar_height = self.vertical_thumb_height();
            let scrollbar_y = self.y + self.header_height + (self.scroll_offset_y / max_scroll) * (available_height - scrollbar_height);
            Some((self.x + self.width - 8.0, scrollbar_y, scrollbar_height))
        } else {
            None
        }
    }

    fn scrollbar_x_rect(&self) -> Option<(f32, f32, f32)> {
        let content = self.scrollable_content_width();
        let track_w = self.mid_width();
        if self.has_horizontal_overflow() && content > 0.0 {
            let max_scroll = self.max_scroll_x();
            let scrollbar_width = (track_w * (track_w / content)).max(10.0);
            let scrollbar_x = self.mid_x0() + if max_scroll > 0.0 {
                (self.scroll_offset_x / max_scroll) * (track_w - scrollbar_width)
            } else {
                0.0
            };
            Some((scrollbar_x, self.y + self.height - 8.0, scrollbar_width))
        } else {
            None
        }
    }

    // ========== 渲染辅助方法 ==========

    /// 是否显式配置过外框（`border-color` 或 `border-width`）。
    ///
    /// 未配置时，表格默认不画外框（避免主题默认深灰色 `border_color` 在浅色页面上
    /// 表现为一条不请自来的"灰色框线"），仅在获得焦点时保留焦点描边。
    fn has_custom_border(&self) -> bool {
        self.border_color.is_some() || self.border_width.is_some()
    }

    /// 表级「要画线」意图：显式配过外框、或写了 `border: true`，或处于聚焦态。
    ///
    /// 五组线（外框 / 表体行线 / 表体列线 / 表头行线 / 表头列线）默认都跟着这个意图走
    /// ——旧行为「要么整圈框 + 网格，要么一条线都没有」原样保留，零回归。
    fn border_intent(&self) -> bool {
        self.show_border == Some(true) || self.has_custom_border() || self.is_focused
    }

    /// 某族线是否被用户点名要过：显式写过该族开关、或配过该族颜色/宽度即算
    /// （不必再借表级边框意图）。典型用法：只要内线不要外框 → `border: false` + `column-line: true`。
    fn line_intent(explicit: bool, color: Option<&String>, width: Option<f32>) -> bool {
        explicit || color.is_some() || width.is_some()
    }

    /// 表体行线开关生效值：未写 DSL 时默认开（旧行为）。
    fn row_line_on(&self) -> bool {
        self.show_row_line.unwrap_or(true)
    }

    /// 表体列线开关生效值：未写 DSL 时默认关（旧行为）。
    fn column_line_on(&self) -> bool {
        self.show_column_line.unwrap_or(false)
    }

    /// 表体行线这一族是否被点名过。
    fn row_line_intent(&self) -> bool {
        Self::line_intent(self.show_row_line.is_some(), self.row_line_color.as_ref(), self.row_line_width)
    }

    /// 表体列线这一族是否被点名过。
    fn column_line_intent(&self) -> bool {
        Self::line_intent(self.show_column_line.is_some(), self.column_line_color.as_ref(), self.column_line_width)
    }

    /// 外框这一圈是否绘制（`border: false` 可单独关掉外框，不影响任何内线）。
    pub fn border_visible(&self) -> bool {
        self.show_border.unwrap_or(true) && self.border_intent()
    }

    /// 表体行线（相邻数据行之间、末行底缘）是否绘制。
    pub fn row_line_visible(&self) -> bool {
        self.row_line_on() && (self.border_intent() || self.row_line_intent())
    }

    /// 表体列线（数据区竖线、末行以下补齐段）是否绘制。
    pub fn column_line_visible(&self) -> bool {
        self.column_line_on() && (self.border_intent() || self.column_line_intent())
    }

    /// 表头行线（表头底线 + 多级表头层间线）是否绘制。
    ///
    /// 表头族被点名单独配置（开关 / 色 / 宽任一）时按自己的开关判定；完全没碰过表头族时
    /// 开关与意图都跟随表体行线——否则 `column-line: true` 这类只写表体的配置会让竖线
    /// 在表头与表体之间断开。
    pub fn header_row_line_visible(&self) -> bool {
        let own = Self::line_intent(
            self.header_row_line.is_some(),
            self.header_row_line_color.as_ref(),
            self.header_row_line_width,
        );
        let show = self.header_row_line.unwrap_or_else(|| self.row_line_on());
        show && (self.border_intent() || own || self.row_line_intent())
    }

    /// 表头列线（表头各层格的右缘竖线）是否绘制；继承口径同 [`header_row_line_visible`](Table::header_row_line_visible)。
    pub fn header_column_line_visible(&self) -> bool {
        let own = Self::line_intent(
            self.header_column_line.is_some(),
            self.header_column_line_color.as_ref(),
            self.header_column_line_width,
        );
        let show = self.header_column_line.unwrap_or_else(|| self.column_line_on());
        show && (self.border_intent() || own || self.column_line_intent())
    }

    /// 行线 / 列线的画笔：专属色（`row-line-color` / `column-line-color` 等）优先，
    /// 其次沿用表级 `border-color`，两者都没有才回退主题色。
    /// 表头两族先把自己的专属色拼到继承链头部，再走本方法（见 `header_*_line_attrs`）。
    fn line_paint(&self, specific: Option<&String>) -> ColorStyle {
        crate::ui::gradient_util::resolve_paint(
            specific.or(self.border_color.as_ref()),
            crate::theme::get_theme().border_color,
        )
    }

    /// 表体行线的（宽度, 画笔）。
    fn body_row_line_attrs(&self) -> (f32, ColorStyle) {
        (
            self.row_line_width.unwrap_or(1.0).max(1.0),
            self.line_paint(self.row_line_color.as_ref()),
        )
    }

    /// 表头行线的（宽度, 画笔）：未单独配置时逐级继承表体行线 → `border-color` → 主题色。
    fn header_row_line_attrs(&self) -> (f32, ColorStyle) {
        (
            self.header_row_line_width.or(self.row_line_width).unwrap_or(1.0).max(1.0),
            self.line_paint(self.header_row_line_color.as_ref().or(self.row_line_color.as_ref())),
        )
    }

    /// 表体列线的（宽度, 画笔）。
    fn body_column_line_attrs(&self) -> (f32, ColorStyle) {
        (
            self.column_line_width.unwrap_or(1.0).max(1.0),
            self.line_paint(self.column_line_color.as_ref()),
        )
    }

    /// 表头列线的（宽度, 画笔）：未单独配置时逐级继承表体列线 → `border-color` → 主题色。
    fn header_column_line_attrs(&self) -> (f32, ColorStyle) {
        (
            self.header_column_line_width.or(self.column_line_width).unwrap_or(1.0).max(1.0),
            self.line_paint(self.header_column_line_color.as_ref().or(self.column_line_color.as_ref())),
        )
    }

    /// 锁定带边界线开关生效值：未写 DSL 时默认关闭（旧行为零回归）。
    fn fixed_column_line_on(&self) -> bool {
        self.show_fixed_column_line.unwrap_or(false)
    }

    /// 锁定带边界线的（宽度, 画笔）：专属 `fixed-column-line-*` 优先，
    /// 未配则逐级继承表体列线 → `border-color` → 主题色，与普通列线观感一致。
    fn fixed_column_line_attrs(&self) -> (f32, ColorStyle) {
        (
            self.fixed_column_line_width.or(self.column_line_width).unwrap_or(1.0).max(1.0),
            self.line_paint(
                self.fixed_column_line_color.as_ref().or(self.column_line_color.as_ref()),
            ),
        )
    }

    /// 表格矩形按像素对齐后的整数边界 `(x, y, w, h)`：背景、裁剪区与外框共用同一套。
    ///
    /// 布局给的坐标/尺寸常是小数（比例分配、125%/150% DPI 缩放），若各处自行
    /// `as i32` 截断：裁剪区到 `x + 1123` 为止，而右边框按 `x + width - 1 = x + 1124`
    /// 算出来 —— 整条右边就被裁掉，表现为「四边不齐、有的边没了」。统一 round 后
    /// 三者严丝合缝：四边矩形必然落在裁剪区之内。
    fn pixel_rect(&self) -> (i32, i32, i32, i32) {
        (
            self.x.round() as i32,
            self.y.round() as i32,
            (self.width.round() as i32).max(1),
            (self.height.round() as i32).max(1),
        )
    }

    /// 绘制边框
    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        if !self.border_visible() {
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
        // 与背景/裁剪区同一套像素对齐边界（见 pixel_rect）
        let (bx, by, bw, bh) = self.pixel_rect();
        let t = actual_border_width.round().max(1.0) as i32;

        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let border_rect = Rectangle::new_with_radius(bx, by, bw, bh, rounded_radius);
            let border_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
        } else {
            match border_style {
                // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                // 四条边用同一套整数边界首尾相接：上/下铺满整宽，左/右铺满整高，
                // 不会因取整差异在角上缺 1px。
                ColorStyle::Color(border_color) => {
                    for (x, y, w, h) in [
                        (bx, by, bw, t),                      // 上
                        (bx, by + bh - t, bw, t),             // 下
                        (bx, by, t, bh),                      // 左
                        (bx + bw - t, by, t, bh),             // 右
                    ] {
                        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x, y, w, h), draw_attr)));
                    }
                }
                // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                ColorStyle::Gradient(_) => {
                    let rect = Rectangle::new(bx, by, bw, bh);
                    let draw_attr = DrawAttr::new()
                        .stroke_attr(StrokeAttr::new().line_width(actual_border_width as u32).color_style(border_style));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                }
                ColorStyle::None => {}
            }
        }
    }

    /// 绘制行背景（悬停/选中/自定义行样式/斑马纹/普通）。`row_idx` 用于样式与斑马纹判定。
    /// 优先级：选中 > 悬停 > 行样式（row-style） > 斑马纹 > 表级背景。
    fn draw_row_background(&self, render: &mut dyn Render, y: f32, row_h: f32, row_idx: usize, is_hovered: bool, is_selected: bool) {
        let theme = crate::theme::get_theme();

        let custom_bg = if is_selected || is_hovered {
            None
        } else {
            self.row_style_at(row_idx).and_then(|s| s.bg)
        };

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
        } else if let Some(ref bg) = custom_bg {
            // 单行自定义背景（row-style 回调）：优先于斑马纹，低于悬停/选中
            crate::ui::gradient_util::resolve_paint(Some(bg), theme.surface_color)
        } else if self.stripe && row_idx % 2 == 1 {
            // 斑马纹：0-based 奇数下标（视觉第 2/4/… 行）铺条纹底；悬停/选中优先级更高已短路。
            if let Some(ref stripe_bg) = self.stripe_bg_color {
                crate::ui::gradient_util::resolve_paint(Some(stripe_bg), theme.surface_color)
            } else {
                ColorStyle::Color(Self::stripe_fallback_color(theme.surface_color))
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

    /// 未显式指定 `stripe-bg-color` 时的条纹底色：按 `surface_color` 亮度自动微调——
    /// 亮底向暗走、暗底向亮走，深浅主题皆能辨出隔行层次又不刺眼（约 ±6%）。
    fn stripe_fallback_color(surface: huiyu_gui_ui::style::color::Color) -> huiyu_gui_ui::style::color::Color {
        let lum = (surface.red as u32 * 299
            + surface.green as u32 * 587
            + surface.blue as u32 * 114)
            / 1000;
        let adjust = |c: u8| -> u8 {
            if lum > 128 {
                (c as i32 - 14).max(0) as u8
            } else {
                (c as i32 + 14).min(255) as u8
            }
        };
        huiyu_gui_ui::style::color::Color::rgb(adjust(surface.red), adjust(surface.green), adjust(surface.blue))
    }

    /// 在 `[x, x + span_w]` 区间内画一条横线：下缘对齐 `bottom_y`。
    /// 线宽与画笔由调用方按族解析后传入，本方法不再自行判开关（保证「同一条几何、不同族样式」可复用）。
    fn fill_hline(render: &mut dyn Render, x: f32, span_w: f32, bottom_y: f32, w: f32, style: ColorStyle) {
        let rect = Rectangle::new(x as i32, (bottom_y - w) as i32, span_w as i32, w as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 画一条竖线：右缘对齐 `right_x`，纵向覆盖 `[top_y, top_y + height]`。样式同 [`fill_hline`](Table::fill_hline)。
    fn fill_vline(render: &mut dyn Render, right_x: f32, top_y: f32, height: f32, w: f32, style: ColorStyle) {
        let rect = Rectangle::new((right_x - w) as i32, top_y as i32, w as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 表体行线：在 `[x, x + span_w]` 区间内画一条横线，下缘对齐 `bottom_y`。
    /// 开关（`row-line` / 边框意图）与样式（`row-line-color` / `row-line-width`）均在内部解析，
    /// 调用处只保留结构条件（该不该画在这一行），不必各自重复一套取色。
    fn draw_row_line_span(&self, render: &mut dyn Render, x: f32, span_w: f32, bottom_y: f32) {
        if !self.row_line_visible() {
            return;
        }
        let (w, style) = self.body_row_line_attrs();
        Self::fill_hline(render, x, span_w, bottom_y, w, style);
    }

    /// 表体行线（整宽版）：下缘对齐 `bottom_y`，横向铺满表格宽度。
    fn draw_row_line_at(&self, render: &mut dyn Render, bottom_y: f32) {
        self.draw_row_line_span(render, self.x, self.width, bottom_y);
    }

    /// 表头行线（表头底线 / 多级表头层间线）：`header-row-line*` 一族自己的开关与样式。
    fn draw_header_row_line_span(&self, render: &mut dyn Render, x: f32, span_w: f32, bottom_y: f32) {
        if !self.header_row_line_visible() {
            return;
        }
        let (w, style) = self.header_row_line_attrs();
        Self::fill_hline(render, x, span_w, bottom_y, w, style);
    }

    /// 表头行线（整宽版）：下缘对齐 `bottom_y`，横向铺满表格宽度。
    fn draw_header_row_line_at(&self, render: &mut dyn Render, bottom_y: f32) {
        self.draw_header_row_line_span(render, self.x, self.width, bottom_y);
    }

    /// 表体列线：右缘对齐 `right_x`，纵向覆盖 `[top_y, top_y + height]`。
    /// 开关与样式（`column-line*`）同样在内部解析。
    fn draw_column_line_at(&self, render: &mut dyn Render, right_x: f32, top_y: f32, height: f32) {
        if !self.column_line_visible() {
            return;
        }
        let (w, style) = self.body_column_line_attrs();
        Self::fill_vline(render, right_x, top_y, height, w, style);
    }

    /// 表头列线（表头各层格右缘竖线）：`header-column-line*` 一族自己的开关与样式。
    fn draw_header_column_line_at(&self, render: &mut dyn Render, right_x: f32, top_y: f32, height: f32) {
        if !self.header_column_line_visible() {
            return;
        }
        let (w, style) = self.header_column_line_attrs();
        Self::fill_vline(render, right_x, top_y, height, w, style);
    }

    /// 锁定带边界线：左锁带右缘（`mid_x0`，即 gutter + 左锁列总宽）与右锁带左缘
    /// （`x + width - 右锁列总宽`）各一条，纵向贯穿表头 + 表体整高。
    ///
    /// 关键：`right_x` 取的是**固定几何**，不含 `scroll_offset_x`——这正是与「某列右缘列线」
    /// 的本质区别：普通列线跟随所属列（可滚列会随横滚移动），本线钉在锁定带边界不动。
    /// 只在对应锁带非空时画，且放在所有列线/背景之后绘制，避免被后画的锁带底色盖住。
    fn draw_fixed_column_lines(&self, render: &mut dyn Render) {
        if !self.fixed_column_line_on() {
            return;
        }
        let (w, style) = self.fixed_column_line_attrs();
        if self.fixed_left_width() > 0.0 {
            Self::fill_vline(render, self.mid_x0(), self.y, self.height, w, style.clone());
        }
        if self.fixed_right_width() > 0.0 {
            Self::fill_vline(render, self.x + self.width - self.fixed_right_width(), self.y, self.height, w, style);
        }
    }

    /// 绘制垂直滚动条
    ///
    /// 几何一律取 [`scrollbar_y_rect`](Table::scrollbar_y_rect)：那里按 `slot_count()`（含分组
    /// 带行）算总高，与 `get_max_scroll_offset_y` / `jump_scroll_y_to` / 命中测试同源。
    /// 此前本处另按 `data.len()` 重算一遍，分组带行存在时滑块与可滚范围/点击热区错位。
    /// 无溢出（数据不够一页）时 `scrollbar_y_rect` 返回 `None`，自然不画条。
    fn draw_scrollbar_y(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        if let Some((sx, sy, sh)) = self.scrollbar_y_rect() {
            // 滑块坐标/尺寸 round 而非截断：与内容滚动的取整节奏一致，快滑时不出现错峰跳格。
            let rect = Rectangle::new(sx as i32, sy.round() as i32, 6, sh.round() as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 绘制水平滚动条
    fn draw_scrollbar_x(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        if let Some((scrollbar_x, sy, scrollbar_width)) = self.scrollbar_x_rect() {
            // 轨道底：整条中部视口宽叠一层浅底，明示「可点可拖的范围」——只有孤零零一根
            // 6px 滑块时，用户既看不出这里能拖、也点不准（命中带比滑块宽，需视觉对齐）。
            let track_w = self.mid_width().max(0.0);
            if track_w > 0.0 {
                let track = Rectangle::new(self.mid_x0() as i32, sy as i32, track_w as i32, 6);
                let track_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(80, 80, 90, 30))));
                render.draw_shape(Shape::Rectangle(ShapeAttr(track, track_attr)));
            }
            let rect = Rectangle::new(scrollbar_x as i32, sy as i32, scrollbar_width as i32, 6);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.list_scrollbar_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    // ========== 表头渲染 ==========

    /// 渲染表头带（多级表头：按最长标题链分层，相邻同前缀列横向合并成组标题）。
    fn render_header(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let depth = self.header_depth();
        let level_h = self.header_level_h();

        // 表头背景（可被 DSL `header-bg-color` 覆盖；支持渐变，缺省回退主题表面色）。
        // 宽度取与背景/外框同源的像素对齐宽，避免右侧差 1px 露出底色缝。
        let header_bg = crate::ui::gradient_util::resolve_paint(self.header_bg_color.as_ref(), theme.surface_color);
        let (px, py, pw, _) = self.pixel_rect();
        let header_rect = Rectangle::new(px, py, pw, self.header_height.round() as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(header_bg.clone()));
        render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, draw_attr)));

        // 选择列表头复选框（点击可全选/取消全选）
        if self.selectable {
            let (bx, by, size) = self.checkbox_geom(self.y, self.header_height);
            self.draw_checkbox(render, bx, by, size, self.header_check_state());
        }

        // 三分带渲染（锁定列感知）：先画可滚列（裁剪到中部视口），再叠画左/右
        // 锁定带并以不透明表头底色铺底，遮挡滚到其下方的可滚列。无锁定列时可滚带
        // 覆盖全部列、锁定带为空，与旧的逐列累加循环等价。
        render.push_clip(self.mid_x0() as i32, self.y as i32, self.mid_width().max(0.0) as u32, self.header_height as u32);
        let origin = self.group_origin_x(FixedColumn::None);
        for level in 0..depth {
            self.render_header_level(render, FixedColumn::None, origin, level, depth, level_h);
        }
        render.pop_clip();

        let flw = self.fixed_left_width();
        if flw > 0.0 {
            let x0 = self.x + self.gutter();
            render.push_clip(x0 as i32, self.y as i32, flw as u32, self.header_height as u32);
            let bg = Rectangle::new(x0 as i32, self.y as i32, flw as i32, self.header_height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(header_bg.clone()));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));
            for level in 0..depth {
                self.render_header_level(render, FixedColumn::Left, x0, level, depth, level_h);
            }
            render.pop_clip();
        }
        let frw = self.fixed_right_width();
        if frw > 0.0 {
            let x0 = self.x + self.width - frw;
            render.push_clip(x0 as i32, self.y as i32, frw as u32, self.header_height as u32);
            let bg = Rectangle::new(x0 as i32, self.y as i32, frw as i32, self.header_height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(header_bg.clone()));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));
            for level in 0..depth {
                self.render_header_level(render, FixedColumn::Right, x0, level, depth, level_h);
            }
            render.pop_clip();
        }

        // 表头底线：表头与首行之间的那条横线，属**表头行线**一族（`header-row-line*`，
        // 未单独配置时继承 `row-line*`），故不再跟着表体行线的开关走。
        self.draw_header_row_line_at(render, self.y + self.header_height);
    }

    /// 渲染某一层表头：把相邻「标题链同前缀、且占同样层数」的列合并成一组，标题绘制于合并区内。
    /// 叶子层额外绘制排序高亮 / 分组预览高亮 / 排序箭头 / 分组标记；上层分组列不参与排序。
    fn render_header_level(
        &self,
        render: &mut dyn Render,
        side: FixedColumn,
        origin_x: f32,
        level: usize,
        depth: usize,
        level_h: f32,
    ) {
        let theme = crate::theme::get_theme();
        let cols = self.cols_in_group(side);
        if cols.is_empty() || level_h <= 0.0 {
            return;
        }
        let text_color = crate::ui::gradient_util::resolve_paint(self.header_text_color.as_ref(), theme.on_surface_color)
            .unwrap_or_color(theme.on_surface_color);
        let font_size = 13.0;
        let mut x = origin_x;
        let mut i = 0usize;
        while i < cols.len() {
            let c0 = cols[i];
            let k0 = self.header_node_at(c0, level);
            let (begin0, span0) = self.header_node_span(c0, k0, depth);
            if begin0 != level {
                // 该列当前节点自上层起绘（纵向贯通），本层不重复画
                x += self.columns[c0].width;
                i += 1;
                continue;
            }
            let prefix = self.columns[c0].header_chain[..=k0].to_vec();
            let mut width = self.columns[c0].width;
            let row_span = span0;
            let mut j = i + 1;
            while j < cols.len() {
                let cj = cols[j];
                let kj = self.header_node_at(cj, level);
                let (bj, sj) = self.header_node_span(cj, kj, depth);
                // 层位不同（已被上层格贯通占用）或跨层数不等 → 不能并到同一合并格，
                // 否则取小层数会在合并格下方留出一条无人绘线的空洞带（边框消失）。
                if bj != level || sj != span0 {
                    break;
                }
                let chain_j = &self.columns[cj].header_chain;
                if chain_j.len() <= kj || chain_j[..=kj] != prefix[..] {
                    break;
                }
                width += self.columns[cj].width;
                j += 1;
            }
            let cell_y = self.y + level as f32 * level_h;
            let cell_h = level_h * row_span as f32;
            let is_leaf = level + 1 == depth;

            // 列级表头背景（`Column` 的 `header-bg-color`）：仅叶子单列覆盖表级底色；
            // 合并分组格（j > i+1 或非叶子）语义上属整组，不取单列色。
            //
            // 默认值＝跟随表级：**只有能解析的列级色才铺**。写坏的串不铺，表级底色自然透出——
            // 若走 `resolve_paint`，非法值会被回退成主题 surface 实心块，反而把表级配色盖掉。
            if is_leaf && j == i + 1
                && let Some(col_bg) = self.columns[c0]
                    .header_bg_color
                    .as_ref()
                    .and_then(|c| crate::ui::gradient_util::parse_color_style(c))
                {
                    let r = Rectangle::new(x as i32, cell_y as i32, width as i32, cell_h.round() as i32);
                    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(col_bg));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(r, attr)));
                }

            // 排序高亮 / 分组预览高亮：仅叶子单列（多级下不铺满整条表头，避免误读）
            if is_leaf && j == i + 1
                && (Some(c0) == self.sort_column || self.group_preview_col.get() == Some(c0)) {
                    let alpha: u8 = if Some(c0) == self.group_preview_col.get() { 88 } else { 40 };
                    let hl = Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, alpha);
                    let r = Rectangle::new(x as i32, self.y as i32, width as i32, self.header_height as i32);
                    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(hl)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(r, attr)));
                }

            // 表头两族线：竖线画在合并格右缘（覆盖本格实际跨的层高），
            // 横线仅在单元格未贯通到底时补一条底缘（开关 `header-column-line` / `header-row-line`）。
            self.draw_header_column_line_at(render, x + width, cell_y, cell_h);
            if level + row_span < depth {
                self.draw_header_row_line_span(render, x, width, cell_y + cell_h);
            }

            // 标题（叶子列额外携带排序箭头与分组标记）
            let header_name = self.columns[c0].header_chain[k0].clone();
            let mut title = header_name.clone();
            if is_leaf {
                if Some(c0) == self.sort_column {
                    title = format!("{} {}", title, if self.sort_ascending { "↑" } else { "↓" });
                }
                if Some(c0) == self.group_column {
                    title.push('⊞');
                }
            }
            let avail_w = (width - 20.0).max(0.0);
            let display_title = self.fit_text(&*render, &title, font_size, avail_w);

            // 表头标题被省略号截断（`display_title != title`）且本合并格正被悬停时，记下**纯列名**
            // （不含排序箭头/分组标记）作全文，复用数据格那条 `cell_tooltip` → `draw_cell_tooltip`
            // 链路：表头格锚点 `y=cell_y`、`h=cell_h`，`natural_by = tip.y + tip.h + 2` 让浮层正好
            // 落在表头下缘（自 body_top 起），补上「数据格有 tooltip、表头没有」的缺口。
            // 命中判据「悬停表头列落在本格覆盖列区间 `cols[i..j]`」，兼容多级/合并表头。
            if display_title != title
                && self.hovered_header_col.is_some_and(|hc| cols[i..j].contains(&hc))
            {
                *self.cell_tooltip.borrow_mut() = Some(CellTooltip {
                    text: header_name,
                    x,
                    y: cell_y,
                    w: width,
                    h: cell_h,
                });
            }

            let text_x = x + 10.0;
            let text_y = cell_y + (cell_h - font_size) / 2.0;
            let text = Text::new(text_x as i32, text_y as i32, display_title)
                .with_font(Font::new(theme.font_family.clone(), font_size));
            // 文本色：列级 `header-text-color` 覆盖 → 表级 → 主题 on_surface
            // （合并分组格取首列的列级色；组内各列配色不同时以首列为准）
            //
            // 默认值＝跟随表级：**只有解析成功才覆盖**。未声明 / `inherit` / 写坏的串
            // 一律回退表级 `text_color`（而不是主题 on_surface，免得单列非法值打掉表级配色）。
            // 文本不吃渐变 ⇒ 取代表纯色（渐进取首色标）。
            let cell_text_color = self.columns[c0]
                .header_text_color
                .as_ref()
                .and_then(|c| crate::ui::gradient_util::parse_color_style(c))
                .and_then(|cs| cs.solid_color())
                .unwrap_or(text_color);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(cell_text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

            x += width;
            i = j;
        }
    }

    // ========== 数据行渲染 ==========

    /// 渲染分组带行（后半）：整宽淡主色底 + 折叠箭头 + 分组键 + 成员数。
    /// 带行不参与选中/悬停/勾选/编辑；点击切换折叠态在命中链处理。
    fn render_group_band(&self, render: &mut dyn Render, gi: usize, y: f32) {
        let theme = crate::theme::get_theme();
        let Some(g) = self.groups.get(gi) else { return };
        let collapsed = self.collapsed_groups.contains(&g.key);

        let bg = Color::rgba(
            theme.primary_color.red,
            theme.primary_color.green,
            theme.primary_color.blue,
            28,
        );
        let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, self.row_height as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));

        // 分组展开箭头几何绘制（▸/▾ 在 web 字体下缺字）；文本去掉箭头前缀并右移让位。
        let font_size = 13.0;
        let cy = y + self.row_height / 2.0;
        crate::common::icon_draw::draw_chevron(crate::common::icon_draw::DrawChevronArgs { render, cx: self.x + 12.0, cy, half_w: 3.0, half_h: 3.0, w: 1.6, color: theme.on_surface_color, dir: if collapsed { b'r' } else { b'd' } });
        let label = format!("{}（{}）", g.key, g.members.len());
        let avail_w = (self.width - 40.0).max(0.0);
        let text = self.fit_text(&*render, &label, font_size, avail_w);
        let tx = self.x + 24.0;
        let ty = y + (self.row_height - font_size) / 2.0;
        let text_obj = Text::new(tx as i32, ty as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, attr)));
    }

    /// 使用默认样式渲染数据行（无模板时使用）。
    /// 三分带渲染（锁定列感知）：先画可滚列（裁剪到中部视口），再叠画左/右锁定带；
    /// 锁定带先以裁剪内的行背景（含悬停/选中态）铺底不透明再画格，遮挡滚到其下方的
    /// 可滚列。无锁定列时可滚带覆盖全部列、锁定带为空，与旧的整行循环等价。
    fn render_row_default(&self, render: &mut dyn Render, row_idx: usize, y: f32, grid: Option<&Vec<Vec<CellSpan>>>) {
        let is_hovered = self.hovered_row == Some(row_idx);
        let is_selected = self.selected_row == Some(row_idx);

        // 行背景（整宽）
        self.draw_row_background(render, y, self.row_height, row_idx, is_hovered, is_selected);

        // 选择列行复选框（固定于左缘 gutter，不随横向滚动）
        if self.selectable {
            let (bx, by, size) = self.checkbox_geom(y, self.row_height);
            let st = if self.is_row_checked(row_idx) { CheckState::Checked } else { CheckState::Unchecked };
            self.draw_checkbox(render, bx, by, size, st);
        }

        // 可滚带：随 scroll_offset_x 平移，裁剪到中部视口
        render.push_clip(self.mid_x0() as i32, y as i32, self.mid_width().max(0.0) as u32, self.row_height as u32);
        let mut x_offset = self.group_origin_x(FixedColumn::None);
        for col_idx in self.cols_in_group(FixedColumn::None) {
            self.render_row_cell(render, row_idx, col_idx, x_offset, y, grid);
            x_offset += self.columns[col_idx].width;
        }
        render.pop_clip();

        // 左锁定带：紧接 gutter，不随滚动
        let flw = self.fixed_left_width();
        if flw > 0.0 {
            let x0 = self.x + self.gutter();
            render.push_clip(x0 as i32, y as i32, flw as u32, self.row_height as u32);
            self.draw_row_background(render, y, self.row_height, row_idx, is_hovered, is_selected);
            let mut x = x0;
            for col_idx in self.cols_in_group(FixedColumn::Left) {
                self.render_row_cell(render, row_idx, col_idx, x, y, grid);
                x += self.columns[col_idx].width;
            }
            render.pop_clip();
        }

        // 右锁定带：贴表格右缘，不随滚动
        let frw = self.fixed_right_width();
        if frw > 0.0 {
            let x0 = self.x + self.width - frw;
            render.push_clip(x0 as i32, y as i32, frw as u32, self.row_height as u32);
            self.draw_row_background(render, y, self.row_height, row_idx, is_hovered, is_selected);
            let mut x = x0;
            for col_idx in self.cols_in_group(FixedColumn::Right) {
                self.render_row_cell(render, row_idx, col_idx, x, y, grid);
                x += self.columns[col_idx].width;
            }
            render.pop_clip();
        }
    }

    /// 渲染行的单个数据单元格（编辑框 / 自定义模板 / 纯文本 + 列分隔线）；
    /// x_offset 为该列左缘屏幕 x。span-method 非 Plain 格直接返回（宽度累加由调用方）。
    fn render_row_cell(&self, render: &mut dyn Render, row_idx: usize, col_idx: usize, x_offset: f32, y: f32, grid: Option<&Vec<Vec<CellSpan>>>) {
        let theme = crate::theme::get_theme();
        let col = &self.columns[col_idx];

        // span-method：覆盖格与合并锚点均跳过（锚点留待 pass 2 置顶绘制）
        if let Some(g) = grid
            && let Some(cell) = g.get(self.data_to_slot(row_idx).unwrap_or(row_idx)).and_then(|rowg| rowg.get(col_idx))
                && !matches!(cell, CellSpan::Plain) {
                    return;
                }

        let row_data = &self.data[row_idx];
        let is_hovered = self.hovered_row == Some(row_idx);
        let is_selected = self.selected_row == Some(row_idx);

        // 检查是否正在编辑此单元格
        let is_editing = self.editing_row == Some(row_idx) && self.editing_col == Some(col_idx);

        if is_editing {
            // 编辑框宽度自适应：按实测文本宽度撑开编辑框（至少占满本列），使长文本 / 中文
            // 及其光标始终落在白底框内，不再溢出压盖相邻列内容。测量与绘制同源
            // （measure_width 走主题字体族），避免旧 len()*字号*0.6 估算对 CJK 多字节失真。
            let font_size = 13.0;
            let edit_text_w = self.measure_width(&*render, &self.editing_text, font_size);
            let edit_w = col.width.max(edit_text_w + 12.0);

            // 渲染编辑框
            let edit_bg = Color::rgb(255, 255, 255);
            let edit_rect = Rectangle::new(x_offset as i32, y as i32, edit_w as i32, self.row_height as i32);
            let edit_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(edit_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(edit_rect, edit_draw_attr)));

            // 编辑框边框
            let border_color = theme.primary_color;
            let border_rect = Rectangle::new(x_offset as i32, y as i32, edit_w as i32, 2);
            let border_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));

            // 编辑文本 + 光标
            let text_x = x_offset + 6.0;
            let text_y = y + (self.row_height - font_size) / 2.0;
            let text_color = Color::rgb(0, 0, 0);
            let text = Text::new(text_x as i32, text_y as i32, self.editing_text.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));

            // 自由文本编辑：光标紧贴文本末尾（与绘制同源测量）
            let cursor_x = text_x + edit_text_w;
            let cursor_rect = Rectangle::new(cursor_x as i32, (y + 4.0) as i32, 1, (self.row_height - 8.0) as i32);
            let cursor_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(cursor_rect, cursor_draw_attr)));
        } else if !col.cell_template.is_empty() {
            // 列自定义模板：按模板横向排布渲染该格（图标 / 标签 / 按钮等），取代默认纯文本
            let key = row_data.key();
            let display = row_data.display_value();
            self.render_cell_template(RenderCellTemplateArgs { render, children: &col.cell_template, x: x_offset, y, width: col.width, height: self.row_height, index: row_idx, col_index: col_idx, key: &key, display_value: &display, is_hovered, row_data: &**row_data });
        } else {
            // 获取单元格值：优先编辑覆盖缓存，其次 get_value(field)，回退到 display_value
            let cell_text = self.cell_text(row_idx, &col.field, &**row_data);

            // 树形表格：首列额外绘制展开/折叠箭头（叶子行只缩进占位、上下对齐）；
            // 层级缩进量取自 `tree_indent_for_cell`，与划选几何同源。
            let tree_indent = self.tree_indent_for_cell(row_idx, col_idx);
            if self.tree_enabled && col_idx == 0 {
                let depth = self.tree_indent_of(row_idx);
                let has_kids = self.tree_has_children.get(row_idx).copied().unwrap_or(false);
                if has_kids {
                    let ax = x_offset + 4.0 + depth as f32 * 14.0;
                    let ay = y + self.row_height / 2.0;
                    crate::common::icon_draw::draw_chevron(crate::common::icon_draw::DrawChevronArgs { render, cx: ax, cy: ay, half_w: 3.0, half_h: 3.0, w: 1.6, color: theme.on_surface_color, dir: if self.tree_row_expanded(row_idx) { b'd' } else { b'r' } });
                }
            }

            // 绘制几何（内边距 / 省略号截断 / 对齐落位 / 垂直居中）与划选命中同源，见 `cell_text_geometry_of`。
            let geo = self.cell_text_geometry_of(&*render, &cell_text, col, tree_indent, x_offset, y);

            // 悬浮显示全内容：本格被悬停且**真的看不全**时记下全文与格位，表体画完后自绘浮层。
            // 判据换成 `geo.truncated`——旧式比「首行绘制串 != 全文」会把
            // 「行数被砍但首行没超宽」的多行格静默漏掉。
            if self.hovered_row == Some(row_idx)
                && self.hovered_col == Some(col_idx)
                && geo.truncated
            {
                *self.cell_tooltip.borrow_mut() = Some(CellTooltip {
                    text: cell_text.clone(),
                    x: x_offset,
                    y,
                    w: col.width,
                    h: self.row_height,
                });
            }

            // 文字色：选中态用主题 on_surface，否则允许 row-style 回调覆盖
            let text_color = if is_selected {
                theme.on_surface_color
            } else {
                self.row_style_at(row_idx)
                    .and_then(|s| s.text)
                    .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
                    .unwrap_or(theme.list_item_text_color)
            };

            // 纯文本单元格也补一行坐标日志（与 `Label::render` 同格式）。
            // `text` 取**省略号截断后实际绘制的那一串**，与画面所见一致；本串随后被
            // `Text::new` 消费，故日志必须在构造之前发。
            tracing::debug!(
                "Table::render_cell_text called: {} id='{}' row={} col={} x={:.1} y={:.1} w={:.1} h={:.1} text='{}'",
                crate::ui::widget_factory::render_scope_tag(),
                self.id, row_idx, col_idx, x_offset, y, col.width, self.row_height, geo.display
            );

            // （用户需求「表格文本要能鼠标划选并复制」）：选区高亮带画在文字之前，
            // 底色不盖字；边界下标直接取按下/拖拽解析出的那一张，故高亮与光标落位逐像素对齐。
            // 多行格不参与划选（见 `text_cell_at`），此处再守一道，防「选区建立后才改回多行」的陈旧态。
            if geo.lines.len() == 1
                && let Some(sel) = self.text_selection.as_ref()
                    && sel.0 == row_idx && sel.1 == col_idx {
                        self.draw_text_selection(render, &geo, sel.2, sel.3);
                    }

            // 逐行各发一次 `Shape::Text`（与 Label / TextArea 同一条多行口径）。
            // 渲染层位图高已按实际行数算，故每行都能完整落地；单行格只循环一次，
            // 落位公式与旧式逐字相同（`lines[0] == display`、`line_xs[0] == x`）。
            for (i, line) in geo.lines.iter().enumerate() {
                let lx = geo.line_xs.get(i).copied().unwrap_or(geo.x);
                let ly = geo.y + i as f32 * geo.line_step;
                let text = Text::new(lx as i32, ly as i32, line.clone())
                    .with_font(Font::new(theme.font_family.clone(), geo.font_size));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            }
        }

        // 列分隔线（表体列线一族，`column-line*`；开关与取色在 draw 内部解析）
        self.draw_column_line_at(render, x_offset + col.width, y, self.row_height);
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
        self.draw_row_background(render, y, item_height, row_idx, is_hovered, is_selected);

        let row_data = &self.data[row_idx];
        let key = row_data.key();
        let display = row_data.display_value();

        // 行级模板（`TableRowLayout`）整行一个矩形，与列模板同病：
        // 子件不经 `Label::render`/`Button::render`，日志里找不到坐标。这里按整行矩形报一行。
        tracing::debug!(
            "Table::render_row_template called: {} id='{}' row={} tag='{}' x={:.1} y={:.1} w={:.1} h={:.1}",
            crate::ui::widget_factory::render_scope_tag(),
            self.id, row_idx, template.tag,
            self.x - self.scroll_offset_x, y, self.width, item_height
        );

        if super::row_template::has_stack(template) {
            super::row_template::render(render, template, (self.x - self.scroll_offset_x, y, self.width, item_height), &|raw| self.resolve_template_with_data(raw, row_idx, &key, &display, &**row_data));
            return;
        }
        let tag = template.tag.as_str();
        match tag {
            "HLayout" | "BoxLayout" => {
                self.render_hlayout_row(RenderHlayoutRowArgs { render, layout: template, item_x: self.x - self.scroll_offset_x, item_y: y, item_w: self.width, item_h: item_height, index: row_idx, key: &key, display_value: &display, is_hovered, row_data: &**row_data });
            }
            _ => {
                // 单个组件作为模板
                match tag {
                    "Label" | "Text" => {
                        self.render_label_at(RenderLabelAtArgs { render, component: template, x: self.x - self.scroll_offset_x, y, width: self.width, height: item_height, index: row_idx, key: &key, display_value: &display, row_data: &**row_data });
                    }
                    "Button" => {
                        self.render_button_at(RenderButtonAtArgs { render, component: template, x: self.x - self.scroll_offset_x, y, width: self.width, height: item_height, index: row_idx, key: &key, display_value: &display, is_hovered, row_data: &**row_data });
                    }
                    _ => {}
                }
            }
        }
    }

    fn render_hlayout_row(&self, args: RenderHlayoutRowArgs<'_>) {
    let RenderHlayoutRowArgs { render, layout, item_x, item_y, item_w, item_h, index, key, display_value, is_hovered, row_data } = args;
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
        for (child_x, child_y, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_h
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_h)
            };

            let tag = child.tag.as_str();
            match tag {
                "Label" | "Text" => {
                    self.render_label_at(RenderLabelAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, key, display_value, row_data });
                }
                "Button" => {
                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, key, display_value, is_hovered, row_data });
                }
                _ => {}
            }
        }
    }

    /// 自绘单元格悬浮提示：文本超出列宽被截断时，在格子上/下方弹一个浮层展示全文。
    ///
    /// 不用框架顶层 Tooltip 组件：它按组件矩形命中，而表格单元格不是独立组件；
    /// 这里复用悬停态已算好的 (row, col) 与格位，浮层钳在表格矩形内并避开表头。
    fn draw_cell_tooltip(&self, render: &mut dyn Render) {
        let tip = match self.cell_tooltip.borrow().clone() {
            Some(t) => t,
            None => return,
        };
        if tip.text.is_empty() || self.is_editing() {
            return;
        }
        let theme = crate::theme::get_theme();
        let font_size = 12.0;
        let line_step = font_size * 1.2;
        let pad_x = 8.0;
        let pad_y = 5.0;
        let body_top = self.y + self.header_height;
        let body_bottom = self.y + self.height - 2.0;
        let max_w = (self.width - 8.0).max(60.0);

        // 先定宽、再按该宽度软换行定行数。
        // 宽度 = 「最长一行实测宽 + 左右内边距」（`measure_width` 对多行串返回的本就是最宽一行），
        // 高度 = 行数 × 行距 + 上下内边距。旧实现把 `box_h` 硬编码 22px（单行高），
        // 多行正文只剩首行露出来，而宽度又被最宽行撞满 ⇒ 用户看到的就是「太宽、太矮」。
        let text_w = self.measure_width(&*render, &tip.text, font_size);
        let box_w = (text_w + pad_x * 2.0).min(max_w);
        // 行数上限由可视高度反推：浮层再长也不许溢出表体（被砍的部分由末行 `…` 如实交代）。
        let avail_h = (body_bottom - body_top).max(line_step + pad_y * 2.0);
        let max_lines = (((avail_h - pad_y * 2.0) / line_step).floor() as usize).max(1);
        // 浮层内**不再**过第二次 `fit_text`——它的目的就是展示全文，
        // 再单行截一次等于自己否定自己。这里只按宽度软换行；真限行时由 `wrap_and_elide` 在末行加 `…`。
        let lines = crate::component::widget::text_overflow::wrap_and_elide(
            &*render,
            &tip.text,
            font_size,
            (box_w - pad_x * 2.0).max(1.0),
            Some(max_lines),
            crate::component::widget::text_overflow::Elide::End,
        );
        let box_h = lines.len() as f32 * line_step + pad_y * 2.0;

        // 默认贴在格下，放不下则翻到格上；横向优先对齐格左缘，右侧不够时改用格右缘对齐
        let mut bx = tip.x;
        if bx + box_w > self.x + self.width - 4.0 {
            bx = (tip.x + tip.w - box_w)
                .min(self.x + self.width - 4.0 - box_w)
                .max(self.x + 4.0);
        }
        bx = bx.max(self.x + 4.0);
        if bx + box_w > self.x + self.width - 2.0 {
            bx = self.x + self.width - 2.0 - box_w;
        }
        let natural_by = tip.y + tip.h + 2.0;
        let flipped_by = tip.y - box_h - 2.0;
        let mut by = natural_by;
        if by + box_h > body_bottom {
            by = flipped_by;
        }
        // 旧实现在这里直接 `return`（静静什么都不画，用户眼里等同「没截断」）。
        // 现改为**钳进可视区**：宁可盖住本格，也要让全文看得见；钳过的情形留一条 debug
        // （每帧都会走到，warn 会刷屏；真正该哔的「整块不画」已经不存在）。
        if by + box_h > body_bottom {
            by = body_bottom - box_h;
        }
        if by < body_top {
            by = body_top;
        }
        if by != natural_by && by != flipped_by {
            tracing::debug!(
                "Table id='{}' 单元格浮层上下空间都不够，已钳进表体可视区：by={:.1} h={:.1}",
                self.id, by, box_h
            );
        }

        let bg = Rectangle::new(bx as i32, by as i32, box_w as i32, box_h as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(48, 48, 54))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg, bg_attr)));
        let border = Rectangle::new(bx as i32, by as i32, box_w as i32, 1);
        let border_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(border, border_attr)));

        // 逐行绘制（已由 wrap_and_elide 保证每行宽 ≤ 可用宽，不再二次截断）。
        for (i, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let ty = by + pad_y + i as f32 * line_step;
            let obj = Text::new((bx + pad_x) as i32, ty as i32, line.clone())
                .with_font(Font::new(theme.font_family.clone(), font_size));
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
            render.draw_shape(Shape::Text(ShapeAttr(obj, attr)));
        }
    }
}

// ======================== 6. Widget trait 实现 ========================

/// Table 的运行期态快照载荷。
///
/// 这些都是「点一下就变、DSL 与绑定模型里都没有」的态：排序列/方向、分组列、折叠组、
/// 树展开集、勾选行、选中行。此前一个都没搬运 ⇒ 点表头排序后任何属性变更引发整树重建，
/// 行序弹回模型序、高亮与勾选全部消失（与 `active-group` 同一成因）。
///
/// 下标不入库：`data` 的行序会随排序/分组/树展开而变，按下标搬运会与重建后的新序错位，
/// 故勾选与选中都以 [`TableItemData::key`] 为凭据找回下标（与 `tree_expanded`/
/// `collapsed_groups` 本来就按 key 存储同一口径）。
///
/// （真机走查发现）另搬**行集本身**：业务经
/// `global_api::with_widget_by_id::<Table, _>(id, |t| t.set_data(rows))` 命令式灌入的行只活在
/// 组件实例里，DSL 与模型都没有 ⇒ 整树重建（resize / 动态建窗的二次构建）后新实例 `data` 为空，
/// 表体全白。此前只搬「点一下就变」的交互态，恰恰漏了这份最显眼的数据。
pub struct TableRuntimeState {
    /// 命令式灌入的行集（`data` 无 `{{}}` 绑定时才认领，见 [`Table::runtime_state_snapshot`]）。
    ///
    /// 树形表搬**顶层节点** `source_data`（展开态由 `tree_expanded` 另行搬运，回注后按同一展开集
    /// 重新扁平化，故搬扁平可见行会把子行重复计入顶层）；普通表搬可见行 `data`。
    /// `None` = 行集归模型所有（重建路径已从 view_ref 重读推下）或本就为空，不搬。
    pub rows: Option<Vec<Box<dyn TableItemData>>>,
    /// 运行期列集（命令式 `set_columns` 或用户拖拽列宽/列序）。静态 DSL 列为 `None`；
    /// 动态列（如 SQL 结果集）在整树重建后须按此还原列名、宽度与列序。
    pub columns: Option<Vec<TableColumn>>,
    /// 排序列下标 + 方向（重建后需重新施加，否则行序与其余按下标存的态对不上）
    pub sort: Option<(usize, bool)>,
    /// 分组列下标（拖行到表头产生，`None`=未分组）
    pub group_column: Option<usize>,
    /// 选中行的 key
    pub selected_key: Option<String>,
    /// 已勾选行的 key 集
    pub checked_keys: Vec<String>,
    /// 已折叠分组键
    pub collapsed_groups: Vec<String>,
    /// 已展开树节点键
    pub tree_expanded: Vec<String>,
}

impl TableRuntimeState {
    /// 全无态时不交载荷：绝大多数表一生不被排序/分组/勾选，没必要多一次回注与标脏。
    fn is_idle(&self) -> bool {
        self.rows.is_none()
            && self.columns.is_none()
            && self.sort.is_none()
            && self.group_column.is_none()
            && self.selected_key.is_none()
            && self.checked_keys.is_empty()
            && self.collapsed_groups.is_empty()
            && self.tree_expanded.is_empty()
    }
}

impl Table {
    /// C3 专用：只重绘旧/新 hover 行，连行以外的图元收集工作也一起省掉。
    /// 普通渲染路径保持原样；合并单元格已在准入阶段排除，故这里不需要 span grid。
    fn render_hover_rows_only(&self, render: &mut dyn Render, clip: (f32, f32, f32, f32)) {
        let (x, y_raw, w, h_raw) = clip;
        // 防御：表头带永不属于行增量重绘区，与 hover_damage_rect / 全量 render() 同口径。
        let y = y_raw.max(self.y + self.header_height);
        let h = (y_raw + h_raw - y).max(0.0);
        if h <= 0.0 {
            return;
        }
        *self.cell_tooltip.borrow_mut() = None;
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
        if !self.data.is_empty() {
            let available_height = self.height - self.header_height;
            let visible_rows = (available_height / self.row_pitch()).ceil() as usize + 1;
            let start_row = (self.scroll_offset_y / self.row_pitch()).floor().max(0.0) as usize;
            for slot in start_row..(start_row + visible_rows).min(self.slot_count()) {
                let row_y = self.slot_y(slot);
                if row_y + self.row_height < y || row_y > y + h {
                    continue;
                }
                match self.row_slots[slot] {
                    RowSlot::Group(gi) => self.render_group_band(render, gi, row_y),
                    RowSlot::Data(di) => {
                        if let Some(ref template) = self.row_layout_template {
                            self.render_row_with_template(render, template, di, row_y);
                        } else {
                            self.render_row_default(render, di, row_y, None);
                        }
                    }
                }
                self.draw_row_line_at(render, row_y + self.row_height);
            }
        }
        // 行底色铺满整条横带（x .. x+width），其中含表格右缘的垂直滚动条独占带
        // （`width-8 .. width`）。若不在此补画，鼠标划过滑块所在行时滑块被底色整段抹掉，
        // 表现为「表格把滚动条遮住 / 滚动条时隐时现」，用户想拖滚动条时先划过数据行、
        // 滑块先消失。增量帧与全量帧共用的装饰绘制口径：补画滚动条 + 锁定带分界线，
        // 都裁在本条带内，只恢复被本次重绘覆盖的像素，不越界重画整条轨道。
        self.draw_scrollbar_y(render);
        self.draw_scrollbar_x(render);
        self.draw_fixed_column_lines(render);
        render.pop_clip();
        self.draw_cell_tooltip(render);
    }
}

impl Widget for Table {
    fn sync_template_styles(&mut self, styled: &Component) {
        self.reapply_template_styles(styled);
    }

    // =====  C3 通用钩子 =====

    /// 返回 hover 行区间（与 `render()` 将消费的 `hover_damage` 同源），三条件缺一即回退
    /// `None`（整控件重画）：增量脏帧未就绪 / 已有 cell tooltip（tooltip 残影要整绘清除）/
    /// 本帧没有登记行裁剪。注册表用它做兜底 clip + 局部脏区登记，像素与内部裁剪一致。
    fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> {
        if self.incremental_render.get() && self.cell_tooltip.borrow().is_none() {
            self.hover_damage.get().map(|r| vec![r])
        } else {
            None
        }
    }

    // =====  运行期态自述 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // 「已有 `{{}}` 通道者不认领」：`sort-column`/`group-column`/`selected-row` 都是 `Option<usize>`
        // 属绑定宏白名单，DSL 一旦声明绑定，重建时由绑定重放下发新值，快照再认领就会用重建前的
        // 旧值盖掉它。勾选集/折叠组/展开节点是 `HashSet`——宏根本不认（`_ => continue`），无通道，恒认领。
        let unbound = |name: &str| !bound_attrs.iter().any(|a| a == name);
        let state = TableRuntimeState {
            // 行集只在「无 `data:` 绑定」时认领——绑定表的数据归模型所有，重建路径的
            // RE-SYNC 会从 view_ref 重读推下来，快照再搬一份旧行就可能盖掉模型刚推的新数据。
            // 空表不搬（`None`）：既省一次回注，也让「业务把行删空」与「从未灌过」同归 DSL 初值。
            rows: if unbound("data") && !self.data.is_empty() {
                let src: &[Box<dyn TableItemData>] = if self.tree_enabled && !self.source_data.is_empty() {
                    &self.source_data
                } else {
                    &self.data
                };
                Some(src.iter().map(|item| item.clone_box()).collect())
            } else {
                None
            },
            columns: if self.columns_modified.get() && !self.columns.is_empty() {
                Some(self.columns.clone())
            } else {
                None
            },
            sort: self
                .sort_column
                .filter(|_| unbound("sort-column"))
                .map(|c| (c, self.sort_ascending)),
            group_column: self.group_column.filter(|_| unbound("group-column")),
            selected_key: self
                .selected_row
                .filter(|_| unbound("selected-row"))
                .and_then(|r| self.data.get(r).map(|item| item.key())),
            checked_keys: {
                // 排序 + 去重：`checked_rows` 是行下标集，两行同 key 时会交出重复项。
                // 回注靠 `position` 按 key 找回下标，同 key 的多行本就不可区分（只会复位到首行），
                // 归一化后载荷即「已勾选 key 的集合」，语义诚实、比对与日志也不再受迭代序影响。
                // （与 `tree_expanded`/`collapsed_groups` 按 key 存储同口径：key 唯一是数据侧的前提。）
                let mut keys: Vec<String> = self
                    .checked_rows
                    .iter()
                    .filter_map(|&r| self.data.get(r).map(|item| item.key()))
                    .collect();
                keys.sort();
                keys.dedup();
                keys
            },
            collapsed_groups: {
                let mut keys: Vec<String> = self.collapsed_groups.iter().cloned().collect();
                keys.sort();
                keys
            },
            tree_expanded: {
                let mut keys: Vec<String> = self.tree_expanded.iter().cloned().collect();
                keys.sort();
                keys
            },
        };
        if state.is_idle() {
            return None;
        }
        Some(Box::new(state))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<TableRuntimeState>() else { return };
        let st = *st;
        // ⓪' 动态列先落地：重建出的新实例没有 DSL Column 子节点，列集全靠快照还原；
        //     随后行集/排序/分组按列下标查找才不会错位，拖拽过的列宽与列序也不丢。
        if let Some(columns) = st.columns {
            self.columns = columns;
            self.columns_modified.set(true);
            self.scroll_offset_x = self.scroll_offset_x.min(self.max_scroll_x());
        }
        // ⓪  行集先落地：后面每一步（排序 / 按 key 找回勾选与选中）都要以「有行的 data」
        //    为坐标系，空表回注等于全部落空。仅在新实例**仍无行**时回灌：本钩子跑在数据 RE-SYNC
        //    与 `{{}}` 绑定重放**之后**，绑定表此刻已由模型推下新行，不得用重建前的旧行盖掉。
        if let Some(rows) = st.rows
            && self.data.is_empty() && !rows.is_empty() {
                self.set_data_from_items(rows);
            }
        // ① 排序先落地：后面按 key 找回下标要以「施加过排序的 data」为坐标系
        if let Some((col, ascending)) = st.sort
            && col < self.columns.len() {
                self.sort_column = Some(col);
                self.sort_ascending = ascending;
                self.apply_sort();
            }
        // ② 树展开：**整体替换**而非并入——快照就是该 widget id 的权威运行期态。
        //    典型分歧场景是 DSL `expand-all: true` 下用户手动折叠：旧实例已把隐式全展开
        //    物化成显式集合，回注时须同时关掉隐式标志，否则被折叠的节点会重新撑开。
        //    已知边界：若旧实例把展开集彻底清空（expand-all 下折叠掉所有分支），空集与
        //    「从未动过」不可区分（组件不记 DSL 原始标志），此时保持重建后的 DSL 初值。
        if !st.tree_expanded.is_empty() {
            self.tree_expanded = st.tree_expanded.into_iter().collect();
            self.tree_default_expand_all = false;
            if self.tree_enabled {
                self.rebuild_tree_view();
            }
        }
        // ③ 分组列与折叠组：`set_group_column` 内部会 `rebuild_row_slots`，故先设列再灌折叠集重排
        //（折叠集与树展开同口径取「快照为准」整体替换，不与重建后的 DSL 初值并入）。
        if let Some(col) = st.group_column {
            self.set_group_column(Some(col));
        }
        if !st.collapsed_groups.is_empty() {
            self.collapsed_groups = st.collapsed_groups.into_iter().collect();
            self.rebuild_row_slots();
        }
        // ④ 勾选/选中按 key 找回新 data 里的下标（排序/分组/换绑都会推下标）
        self.checked_rows = st
            .checked_keys
            .iter()
            .filter_map(|key| self.data.iter().position(|item| &item.key() == key))
            .collect();
        self.selected_row = st
            .selected_key
            .as_ref()
            .and_then(|key| self.data.iter().position(|item| &item.key() == key));
        // 行集因排序/分组/展开而变，可滚范围跟着变：把已回注的偏移钳回新范围
        //（本钩子跑在 `restore_scroll_offsets` 之后，不钳则可能滚到空白区）。
        self.scroll_offset_y = self.scroll_offset_y.min(self.get_max_scroll_offset_y());
    }

    // ===== DSL id 寻址：覆写后即可被 WidgetRegistry::with_widget_by_id 通配命中（命中自动标脏重绘）=====
    fn dsl_id(&self) -> &str {
        &self.id
    }

    fn set_dsl_id(&mut self, id: &str) {
        self.id = id.to_string();
    }

    // =====  A3 拖拽行级能力：Table 是行级拖拽源 + 行级落点 =====
    /// 表内按下必须落到具体可拖项（表头列 / 数据行）才起拖：
    /// 列右缘调宽热区、滚动条、表头空白处一概不得退化为「整块 Table 快照幽灵」
    ///（那会把整张表放大叠在左栏与操作栏上）。与文本控件同一条 `dnd_requires_item_source` 门。
    fn dnd_requires_item_source(&self) -> bool {
        true
    }

    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        // 每次起拖评估先复位列拖标志，避免上一次残留（与 Tab drag_from_split 同法）。
        self.drag_col_source.set(None);
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        // 表头带命中 → 列拖（仅可滚组列参与改序，锁定列不作起拖源）。
        if y <= self.y + self.header_height {
            // 列右缘调宽热区不起列序拖拽：两者同在表头带，靠热区宽度区分语义
            if self.hit_resize_border(x, y).is_some() {
                return None;
            }
            if let Some(i) = self.hit_col(x)
                && self.cols_in_group(FixedColumn::None).contains(&i) {
                    self.drag_col_source.set(Some(i));
                    let rect = self.col_screen_rect(i);
                    return Some((i, self.columns[i].title.clone(), rect));
                }
            return None;
        }
        if !self.row_draggable || self.row_height <= 0.0 {
            return None;
        }
        // 后半：分组视图下行拖源仍按**数据行号**报出（随负载/回写语义不变），
        // 幽灵矩形按槽位几何定位；分组带行不起拖。
        let slot = self.y_to_slot(y)?;
        let row = self.slot_to_data(slot)?;
        let item = self.data.get(row)?;
        let display = item.display_value();
        Some((row, display, (self.x, self.slot_y(slot), self.width, self.row_height)))
    }
    fn drag_item_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        // 列拖负载：可滚组列的字段名（供 @drop 回调按 field 感知列序变化）；行拖负载不变。
        if self.drag_col_source.get().is_some() {
            return self.columns.get(index).map(|c| Box::new(c.field.clone()) as Box<dyn std::any::Any + Send + Sync>);
        }
        self.data.get(index).map(|item| item.clone_any())
    }
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        // 列拖落点：按 x 求可滚组内插入位（与行序全局索引语义分离，靠 drag_col_source 分流）。
        if self.drag_col_source.get().is_some() {
            return self.drop_col_index_at(x);
        }
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        // 后半：分组态下行插入位无意义（跨组拖序被禁用），不报插入位也不画插入线。
        if self.group_column.is_some() {
            return None;
        }
        let top = self.y + self.header_height;
        if y < top {
            return Some(0);
        }
        if self.row_height <= 0.0 {
            return Some(self.data.len());
        }
        let rel = (y - top + self.scroll_offset_y) / self.row_pitch();
        let idx = rel.floor().max(0.0) as usize;
        Some(idx.min(self.data.len()))
    }
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        // 列拖：竖向插入线（跨表高）；行拖：横向插入线（原逻辑）。
        if self.drag_col_source.get().is_some() {
            return self.col_insert_rect(index);
        }
        let y = self.y + self.header_height + index as f32 * self.row_pitch() - self.scroll_offset_y;
        Some((self.x, y - 1.0, self.width, 2.0))
    }
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        let top = self.y + self.header_height;
        if x < self.x || x > self.x + self.width || y < top || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let before = self.scroll_offset_y;
        self.cancel_scroll_anim(false);
        // 一次推进一个行步进（行高 + 行间距），与绘制口径一致。
        let step = self.row_pitch();
        if y < top + edge {
            self.scroll_offset_y = (self.scroll_offset_y - step).max(0.0);
        } else if y > self.y + self.height - edge {
            let max = self.get_max_scroll_offset_y();
            self.scroll_offset_y = (self.scroll_offset_y + step).min(max);
        } else {
            return false;
        }
        (self.scroll_offset_y - before).abs() > 0.01
    }

    // =====  框架自动接管同源行重排：DSL 只写 `draggable: true` 即可拖动换序 =====
    fn dnd_self_target_default(&self) -> bool {
        true
    }

    // 后半：行拖悬停可滚组列表头带期间，点亮该列表头作「松手即分组」预览；
    // 列拖（drag_col_source 已置位）不亮分组预览，避免与改列序手感互扰。
    fn dnd_set_preview(&mut self, x: f32, y: f32) -> bool {
        if self.drag_col_source.get().is_some() {
            return false;
        }
        let hit = if y >= self.y
            && y <= self.y + self.header_height
            && x >= self.x
            && x <= self.x + self.width
        {
            self.hit_col(x).filter(|i| self.cols_in_group(FixedColumn::None).contains(i))
        } else {
            None
        };
        if self.group_preview_col.get() != hit {
            self.group_preview_col.set(hit);
            return true;
        }
        false
    }

    fn dnd_clear_preview(&mut self) -> bool {
        if self.group_preview_col.get().is_some() {
            self.group_preview_col.set(None);
            return true;
        }
        false
    }

    fn dnd_auto_drop(&mut self, src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        let Some(from) = src_index else {
            return DndAuto::Ignored;
        };
        // 列拖：改可滚组列序（列是组件内部结构、非绑定行模型，故 Restructured 触发重绘不入回写队）。
        if let Some(src_col) = self.drag_col_source.get() {
            let Some(insert_local) = self.drop_col_index_at(x) else {
                return DndAuto::Ignored;
            };
            return if self.reorder_column_group(src_col, insert_local) {
                DndAuto::Restructured
            } else {
                DndAuto::Ignored
            };
        }
        // 落点插入位与幽灵/插入线同一口径（drop_index_at），表头以下才重排行。
        // 后半：行拖到表头带 = 按命中列分组/解除分组（组件内部结构变化，
        // 不回写绑定模型 → Restructured）；分组激活时身体区落放不做跨组行重排（交 @drop）。
        if y <= self.y + self.header_height
            && let Some(i) = self.hit_col(x).filter(|i| self.cols_in_group(FixedColumn::None).contains(i)) {
                let target = if self.group_column == Some(i) { None } else { Some(i) };
                return if self.set_group_column(target) {
                    DndAuto::Restructured
                } else {
                    DndAuto::Ignored
                };
            }
            // 表头带但未命中可滚列（gutter/锁定列缝）：回退旧语义＝插到第 0 行。
        if self.group_column.is_some() {
            return DndAuto::Ignored;
        }
        let Some(insert) = self.drop_index_at(x, y) else {
            return DndAuto::Ignored;
        };
        match self.reorder_row(from, insert) {
            Some(to) => DndAuto::Reordered { from, to },
            None => DndAuto::Ignored,
        }
    }

    fn render(&self, render: &mut dyn Render) {
        // C3：一次性消费 hover 行裁剪。非增量帧直接丢弃，防止全量渲染被上一帧裁成一行。
        // 上一帧有单元格 tooltip 时必须整控件重绘，否则 tooltip 原来覆盖的其它行不会被清掉。
        let had_cell_tooltip = self.cell_tooltip.borrow().is_some();
        let incremental = self.incremental_render.replace(false);
        let hover_clip = self.hover_damage.take().filter(|_| incremental && !had_cell_tooltip);
        if let Some(clip) = hover_clip {
            self.render_hover_rows_only(render, clip);
            return;
        }
        let has_data = !self.data.is_empty();
        let has_template = self.row_layout_template.is_some();
        // 每轮重绘重集：本轮渲染到哪一格被截断悬停，就在表体画完后为它画浮层
        *self.cell_tooltip.borrow_mut() = None;

        // 背景 / 裁剪区 / 外框共用同一套像素对齐边界（见 pixel_rect）：小数坐标下
        // 若背景与裁剪区各自 `as i32` 截断，右侧/底部会多出或少掉 1px，外框随之缺失。
        let (px, py, pw, ph) = self.pixel_rect();

        // 先绘制背景，覆盖旧内容
        {
            let theme = crate::theme::get_theme();
            let bg_style = if let Some(ref color) = self.background_color {
                color.clone()
            } else {
                ColorStyle::Color(theme.surface_color)
            };
            let bg_rect = Rectangle::new(px, py, pw, ph);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, draw_attr)));
        }

        // 裁剪内容区域
        render.push_clip(px, py, pw as u32, ph as u32);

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

            // 无模板时才应用 span-method 合并；构建整张占位网格（None 表示不合并；
            // 后半分组态与合并互斥，span_fn_active 已门控）
            let span_grid = if has_template {
                None
            } else {
                self.span_fn_active().map(|f| self.build_span_grid(f))
            };

            let start_row = (self.scroll_offset_y / self.row_pitch()).floor() as usize;
            let available_height = self.height - self.header_height;
            let visible_rows = (available_height / self.row_pitch()).ceil() as usize + 1;

            // pass 1：逐**可见行槽位**绘制——数据槽走原行绘制（内容按数据下标），
            // 分组带槽绘制带行（后半）；未分组时槽位=数据行号，与旧循环逐字等价。
            for slot in start_row..(start_row + visible_rows).min(self.slot_count()) {
                let row_y = self.slot_y(slot);
                if row_y + self.row_height < self.y + self.header_height {
                    continue;
                }
                if row_y > self.y + self.height {
                    break;
                }

                match self.row_slots[slot] {
                    RowSlot::Group(gi) => {
                        self.render_group_band(render, gi, row_y);
                    }
                    RowSlot::Data(di) => {
                        if has_template {
                            if let Some(ref template) = self.row_layout_template {
                                self.render_row_with_template(render, template, di, row_y);
                            }
                        } else {
                            self.render_row_default(render, di, row_y, span_grid.as_ref());
                        }
                    }
                }

                // 行分隔线（表体行线一族，默认开启）：画在本行底缘，模板行、普通行与分组带行均适用。
                // 合并区会在 pass 2 用底色覆盖其内部线段，并在自身底缘重绘，故合并不产生多余横线。
                self.draw_row_line_at(render, row_y + self.row_height);
            }

            // pass 2：合并锚点统一置顶绘制（覆盖跨行/跨列区域，规避被后续行背景覆盖）
            if let Some(grid) = span_grid.as_ref() {
                for (r, row) in grid.iter().enumerate().take(self.data.len()) {
                    for (c, span) in row.iter().enumerate().take(self.columns.len().min(row.len())) {
                        if let CellSpan::Anchor { rs, cs } = *span {
                            self.render_merged_anchor(render, r, c, rs, cs);
                        }
                    }
                }
            }

            // 竖线补齐到底：数据不满一屏时，末行以下的空白区继续画列分隔线。
            // 列是贯穿整个表体的，只在行内画会让竖线到末行就断掉，看上去
            // 「上半有框、下半没框」。横线不补（空白区没有行）。
            if self.column_line_visible() {
                let content_bottom = self.y + self.header_height
                    + self.content_height()
                    - self.scroll_offset_y;
                let table_bottom = self.y + self.height;
                if content_bottom < table_bottom - 0.5 {
                    let gap = table_bottom - content_bottom;
                    // 可滚带先裁剪到中部视口，竖线不落到左右锁定带上（锁定带尾列已各自画到列底）
                    render.push_clip(
                        self.mid_x0() as i32,
                        content_bottom as i32,
                        self.mid_width().max(0.0) as u32,
                        gap as u32,
                    );
                    let mut x = self.group_origin_x(FixedColumn::None);
                    for &i in &self.cols_in_group(FixedColumn::None) {
                        x += self.columns[i].width;
                        self.draw_column_line_at(render, x, content_bottom, gap);
                    }
                    render.pop_clip();
                    for side in [FixedColumn::Left, FixedColumn::Right] {
                        let mut x = self.group_origin_x(side);
                        for &i in &self.cols_in_group(side) {
                            x += self.columns[i].width;
                            self.draw_column_line_at(render, x, content_bottom, gap);
                        }
                    }
                }
            }

            render.pop_clip();
        }

        self.draw_scrollbar_y(render);
        self.draw_scrollbar_x(render);

        // 锁定带边界线：钉在左右锁带与可滚区的分界，不随横向滚动（默认关闭）
        self.draw_fixed_column_lines(render);

        // 列宽拖拽提示线：在表格最上层描一道主色竖线，标示当前正在调的列边界
        if let Some(ci) = self.resize_col
            && ci < self.columns.len() {
                let theme = crate::theme::get_theme();
                let right = self.col_x(ci) + self.columns[ci].width;
                let rect = Rectangle::new((right - 1.0) as i32, self.y as i32, 2, self.height as i32);
                let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.primary_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
            }

        // 外框最后画：表头底色、行背景与行/列分隔线都是「铺满整表矩形」的，
        // 若先画外框会被它们逐条盖掉（顶部被表头底色、左右被行背景、底部被末行背景/行线），
        // 表现为四条边时有时无。挪到内容之后画，保证有框就有完整一圈、无框则一条都不画。
        self.draw_border(render);

        // 悬浮提示可越出 hover 行，必须先退出 C3 行裁剪再画。
        if hover_clip.is_some() {
            render.pop_clip();
        }
        // 悬浮提示浮层（最后画，盖在行/滚动条之上）
        self.draw_cell_tooltip(render);

        // 恢复裁剪区域
        render.pop_clip();
    }

    // =====  光标形状：悬在列右缘热区或正拖拽调宽 → 左右调整光标 =====
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        if self.resize_col.is_some() {
            return Some(crate::operation::cursor::CursorShape::ColResize);
        }
        let (mx, my) = self.mouse_pos.get();
        if self.hit_resize_border(mx, my).is_some() {
            return Some(crate::operation::cursor::CursorShape::ColResize);
        }
        // （用户需求「表格文本要能鼠标划选并复制」）：悬在可划选的纯文本格上
        // 给 I-beam，提示「这里能选字」；表头/滚动条带/模板格/分组带均不命中（与起锚同门控）。
        if self.text_cell_at(mx, my).is_some() {
            return Some(crate::operation::cursor::CursorShape::Text);
        }
        None
    }

    /// 运行时属性回填（DSL `{{}}` 绑定 / `set_widget_attr` / 设计器实时编辑）。
    ///
    /// 此前 Table **完全没覆写本钩子**：`selected-row: {{rel_child_index}}` 会落到
    /// [`Widget::set_attr`] 的默认实现（只认 `width`/`height`）被静默吞掉，而
    /// [`TableRuntimeState`] 早在  就把 `selected-row` 记作「有绑定通道者不认领」——
    /// 那条通道其实并不存在，绑定表重建时既没人下发、也没人认领，选中行直接丢。
    /// 现在补上这一格，`selected-row` 才真的成为有通道者。未识别项一律交公共几何兜底。
    ///
    /// 本钩子必须**幂等无副作用**：`apply_attr_bindings` 每帧整体重放全部绑定，
    /// 标脏由注册表按「值与上次是否不同」统一判定，组件侧不得自行请求重绘。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "selected-row" => {
                self.apply_selected_row(value);
            }
            // `max-lines` / `elide` 此前只在工厂臂里被消费（写 DSL 生效、
            // 运行期改 `{{}}` 绑定或 `set_attr` 静默丢失）。现按同一套语义补齐。
            "max-lines" => {
                if let Ok(n) = value.trim().parse::<f32>() {
                    self.set_max_lines(n.max(0.0) as usize);
                }
            }
            "elide" => {
                self.elide = value.trim().to_string();
            }
            "row-draggable" => {
                let t = value.trim();
                self.row_draggable = !matches!(t, "false" | "0" | "off" | "no");
            }
            // 换肤重放经 `set_widget_attr` 下发伪类运行期键（见 style::PSEUDO_STYLE_PROPS），
            // 不接这两臂会让表的 hover/clicked 底色停在首次建件时的旧皮肤色。
            "hover-bg-color" => self.hover_bg_color = Some(value.to_string()),
            "clicked-bg-color" => self.clicked_bg_color = Some(value.to_string()),
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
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
        // 光标坐标快照：cursor_shape 无坐标入参，靠它判断是否落在列宽热区
        self.mouse_pos.set((mx, my));
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_row = None;
            self.hovered_col = None;
            self.hovered_header_col = None;
            return;
        }

        // 如果在表头区域：清空数据区悬停态，改记悬停表头列（供标题被省略号截断时弹表头 tooltip）
        if my <= self.y + self.header_height {
            self.hovered_row = None;
            self.hovered_col = None;
            self.hovered_header_col = self.hit_col(mx);
            return;
        }

        // 计算悬停的行槽位并映射到数据行（后半：分组带行无悬停/列悬停态）
        self.hovered_header_col = None;
        if let Some((_, RowSlot::Data(row_index))) = self.y_to_slot(my).map(|slot| (slot, self.row_slots[slot])) {
            self.hovered_row = Some(row_index);
            // 计算悬停的列索引（锁定列优先，可滚列限视口可见部分）
            self.hovered_col = self.hit_col(mx);
        } else {
            self.hovered_row = None;
            self.hovered_col = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_row.is_some()
    }
}

// ======================== 9. 单元测试 ========================

#[cfg(test)]
mod tests {
    use super::*;

    fn col_fields(t: &Table) -> Vec<String> {
        t.get_columns().iter().map(|c| c.field.clone()).collect()
    }

    #[test]
    fn reapply_template_styles_updates_cell_links_without_touching_text() {
        use huiyu_gui_ui::tree::style::attr_value_repr;
        let mut t = Table::new(0.0, 0.0, 300.0, 100.0);
        let mut link = Component::new("Label".into());
        link.attributes.insert("text".into(), AttrValue::String("{{op_delete}}".into()));
        link.attributes.insert("color".into(), AttrValue::String("#F56C6C".into()));
        t.add_column_with_template("op", "操作", 100.0, false, vec![link]);

        let styled = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r##"Table {
                Column { field: "op" title: "操作"
                    Label { text: "{{op_delete}}" color: "#D9534F" :hover { color: "#e5736f" } }
                }
            }"##,
        )
        .remove(0);
        t.reapply_template_styles(&styled);

        let cell = &t.get_columns()[0].cell_template[0];
        assert_eq!(cell.attributes.get("color").map(attr_value_repr).as_deref(), Some("#D9534F"));
        assert_eq!(cell.attributes.get("text").map(attr_value_repr).as_deref(), Some("{{op_delete}}"));
        assert_eq!(cell.hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#e5736f"));
    }

    // ===== 行模板（TableRowLayout/HLayout）布局口径 =====

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn cell(tag: &str, width: f32) -> Component {
        let mut c = Component::new(tag.to_string());
        c.attributes.insert("width".to_string(), px(width));
        c
    }

    /// 行模板此前只认像素宽与 `match_parent`：`space` / `padding-*` / `weight` 全部静默失效。
    /// 现与 List/Tree/Tab 同口径——padding 收缩内容盒、gap 共 n-1 个、weight 吃余宽、
    /// hidden 子件不占位也不占 gap。
    #[test]
    fn row_template_honors_space_padding_weight_and_hidden() {
        let mut weight_cell = cell("Label", 0.0);
        weight_cell.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut hidden_cell = cell("Label", 50.0);
        hidden_cell.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("space".to_string(), px(8.0));
        row.attributes.insert("padding-left".to_string(), px(6.0));
        row.attributes.insert("padding-right".to_string(), px(4.0));
        row.children.push(cell("Label", 40.0));
        row.children.push(hidden_cell);
        row.children.push(weight_cell);
        row.children.push(cell("Label", 60.0));

        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let pos = t.calc_hlayout_child_positions(&row, 0.0, 0.0, 400.0, 30.0);
        assert_eq!(pos.len(), 3, "hidden 单元格不参与行布局");
        // 400 - 6 - 4 - 40 - 60 - 8*2 = 274 给 weight 单元格
        assert_eq!((pos[0].0, pos[0].2), (6.0, 40.0), "首格从 padding-left 起");
        assert_eq!((pos[1].0, pos[1].2), (54.0, 274.0), "weight 格吃扣完固定宽与间距后的余宽");
        assert_eq!((pos[2].0, pos[2].2), (336.0, 60.0));
        assert_eq!(pos[2].0 + pos[2].2, 396.0, "末格右端 = 400 - padding-right");
    }

    ///  金标·Table：行模板（`TableRowLayout`）写双轴简写 `gravity: center` 必须与
    /// 逐轴 `v-align: center` 等价——40px 行内的 28px 按钮落点 y = 6，且绘制与命中同口径。
    /// 此前单元格只裸读子件自身的 `v-align`，把对齐写在行模板上属「写了不响」；简写只有
    /// 主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉。
    #[test]
    fn row_gravity_shorthand_shifts_child_cross_axis() {
        let mut button = cell("Button", 60.0);
        button.attributes.insert("height".to_string(), px(28.0));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(cell("Label", 40.0));
        row.children.push(button);

        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let pos = t.calc_hlayout_child_positions(&row, 0.0, 0.0, 400.0, 40.0);
        // 未声明 height 的单元格占位高 = 行高 ⇒ 无余量可移，恒贴行顶。
        assert_eq!(pos[0].1, 0.0, "占满行高的单元格没有交叉轴余量");
        assert_eq!(pos[1].1, 6.0, "行模板 gravity: center 应把 28px 单元格在 40px 行内居中");

        // 两处都不声明 ⇒ 逐位等于改造前。
        let mut bare = Component::new("HLayout".to_string());
        let mut bare_button = cell("Button", 60.0);
        bare_button.attributes.insert("height".to_string(), px(28.0));
        bare.children.push(bare_button);
        assert_eq!(t.calc_hlayout_child_positions(&bare, 0.0, 0.0, 400.0, 40.0)[0].1, 0.0);
    }

    #[test]
    fn reorder_column_group_moves_within_scrollable_group() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 80.0, false, FixedColumn::None, vec![]);
        t.sort_column = Some(0); // 排序列 = a
        // 把 a（组内 pos=0）插到组内插入位 2（移除前）→ to=1，列序变 b,a,c。
        assert!(t.reorder_column_group(0, 2));
        assert_eq!(col_fields(&t), vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        // 排序列下标随之从 0 位移到 1（仍指向被拖的 a）。
        assert_eq!(t.sort_column, Some(1));
    }

    #[test]
    fn reorder_column_group_skips_locked_columns() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("id", "ID", 60.0, false, FixedColumn::Left, vec![]);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("op", "OP", 60.0, false, FixedColumn::Right, vec![]);
        // 可滚组=[1,2,3]；把 a（real=1, pos=0）插到组内插入位 3 → to=2，得到 b,c,a；锁定列不动。
        assert!(t.reorder_column_group(1, 3));
        assert_eq!(
            col_fields(&t),
            vec!["id".to_string(), "b".to_string(), "c".to_string(), "a".to_string(), "op".to_string()]
        );
    }

    #[test]
    fn reorder_column_group_rejects_noop_and_single() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        // 同位（pos=0 → insert=1 移除前等价 to=0）无变化 → false。
        assert!(!t.reorder_column_group(0, 1));
        // 单列可滚组不足以重排 → false。
        let mut t1 = Table::new(0.0, 0.0, 400.0, 300.0);
        t1.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        assert!(!t1.reorder_column_group(0, 1));
    }

    // =====  后半：行拖到表头 = 按列分组 =====

    /// 双可滚列（field 名 `value` 才能从 String 行数据取到分组键）与三行数据 b/a/b。
    fn group_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "O", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "b".to_string()]);
        t
    }

    #[test]
    fn c3_hover_clip_only_for_adjacent_data_rows() {
        let mut t = group_fixture();
        t.handle_mouse_move(10.0, t.y + t.header_height + 5.0);
        assert_eq!(t.hovered_row, Some(0));
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + t.row_height + 5.0));
        let clip = t.hover_damage.get().expect("相邻行 hover 应生成一次性裁剪");
        assert_eq!(clip.0, t.x);
        assert!(clip.1 >= t.y + t.header_height, "裁剪顶缘不得侵入表头带");
        assert!((clip.3 - (t.row_height * 2.0 + 1.0)).abs() < 0.01);

        // 远距离跳行回退整控件，避免并集区过大。
        t.hovered_row = Some(0);
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + t.row_height * 2.0 + 5.0));
        assert!(t.hover_damage.get().is_none());

        // 表头 hover 不适用行裁剪。
        t.hovered_row = Some(1);
        assert!(t.handle_mouse_move_changed(10.0, t.y + 5.0));
        assert!(t.hover_damage.get().is_none());
    }

    /// 滚动后 `slot_y(0) = y + header_height - scroll_offset_y` 会落进表头带内；
    /// 若 hover 行裁剪不钳到表头下缘，增量帧会用行底色铺掉表头下半截并画上数据行，
    /// 表现为「有时候表头被盖住半截」（真机病例管理表实测）。
    #[test]
    fn c3_hover_clip_never_intrudes_header_after_scroll() {
        let mut t = group_fixture();
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.scroll_offset_y = 10.0; // 半行滚动：slot_y(0)=10 < 表头下缘 20
        t.set_render_incremental(true);
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + 5.0));
        assert_eq!(t.hovered_row, Some(0));
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + 30.0));
        assert_eq!(t.hovered_row, Some(1));
        let clip = t.hover_damage.get();
        if let Some((_, cy, _, ch)) = clip {
            assert!(
                cy >= t.y + t.header_height,
                "hover 裁剪顶缘不得侵入表头带: {clip:?}"
            );
            assert!(ch > 0.0);
        }
        // dirty_region_hint 必须与消费的裁剪同源，也不得越过表头下缘。
        for r in t.dirty_region_hint().unwrap_or_default() {
            assert!(r.1 >= t.y + t.header_height, "脏区提示不得侵入表头: {r:?}");
        }
    }

    #[test]
    fn c3_full_render_discards_pending_hover_clip() {
        let mut t = group_fixture();
        t.hovered_row = Some(0);
        t.hover_damage.set(Some((0.0, 20.0, 400.0, 52.0)));
        t.set_render_incremental(false);
        assert!(t.hover_damage.get().is_none());
    }

    /// C3 通用钩子：hint 与 `render()` 将消费的 hover 裁剪同源——增量帧 + 有裁剪 + 无
    /// tooltip 时返回同一矩形；三个回退条件（非增量帧 / 无裁剪 / 带 tooltip）各自回退 None。
    #[test]
    fn c3_dirty_region_hint_matches_hover_clip_consumption() {
        let mut t = group_fixture();
        // 非增量帧：hint 必须为 None，整树帧不得被上一帧遗留区间裁掉。
        t.hover_damage.set(Some((0.0, 20.0, 400.0, 52.0)));
        assert!(t.dirty_region_hint().is_none());

        // 增量帧 + 有裁剪：返回与 hover_damage 相同的矩形。
        t.set_render_incremental(true);
        let hint = t.dirty_region_hint().expect("增量帧 + 已登记裁剪应有 hint");
        assert_eq!(hint, vec![(0.0, 20.0, 400.0, 52.0)]);

        // 带 cell tooltip：整控件重绘清除 tooltip 覆盖，回退 None。
        *t.cell_tooltip.borrow_mut() = Some(CellTooltip { text: "x".into(), x: 0.0, y: 0.0, w: 10.0, h: 10.0 });
        assert!(t.dirty_region_hint().is_none());

        // 增量帧但无裁剪（如首次 hover 进入）：整控件重画。
        *t.cell_tooltip.borrow_mut() = None;
        t.hover_damage.set(None);
        assert!(t.dirty_region_hint().is_none());
    }

    #[test]
    fn ungrouped_row_slots_are_identity() {
        let mut t = group_fixture();
        assert_eq!(t.row_slots.len(), 3);
        for i in 0..3 {
            assert_eq!(t.slot_to_data(i), Some(i), "未分组时槽位号=数据行号");
        }
        assert_eq!(t.group_column(), None);
        assert!(!t.set_group_column(None), "重复解除未分组不算变化");
    }

    #[test]
    fn group_by_column_inserts_band_slots_sorted_by_key() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 键升序 a,a? 实为 a(行1) / b(行0,行2)：每组的带行 + 成员 = 1+1 + 1+2 = 5 槽
        assert_eq!(t.row_slots.len(), 5);
        assert_eq!(t.slot_to_data(0), None, "槽 0 = 组带行");
        assert_eq!(t.slot_to_data(1), Some(1), "组 a 成员为数据行 1");
        assert_eq!(t.slot_to_data(2), None, "槽 2 = 组带行");
        assert_eq!(t.slot_to_data(3), Some(0), "稳定序：组 b 内保持原序 0→2");
        assert_eq!(t.slot_to_data(4), Some(2));
        // 总高按槽位计：5 槽 × 25 = 125 < 可用高 280 → 不溢出、不可滚
        assert_eq!(t.get_max_scroll_offset_y(), 0.0);
    }

    #[test]
    fn collapse_group_hides_members_and_restores() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        t.toggle_group_collapsed(0); // 折叠组 a
        assert_eq!(t.row_slots.len(), 4, "折叠后只余两条带行 + 组 b 两成员");
        assert_eq!(t.slot_to_data(0), None);
        assert_eq!(t.slot_to_data(1), None);
        t.toggle_group_collapsed(0); // 展开还原
        assert_eq!(t.row_slots.len(), 5);
    }

    #[test]
    fn drag_row_to_header_groups_then_toggles_off() {
        let t = group_fixture();
        let mut w: Box<dyn Widget> = Box::new(t);
        // 列 0（x=100）表头带（y=10）：行 0 拖上去 → 按列 0 分组（Restructured，不回写模型）
        assert_eq!(w.dnd_auto_drop(Some(0), 100.0, 10.0), DndAuto::Restructured);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.group_column(), Some(0));
        // 分组激活时身体区落放不再行重排（跨组拖序被禁用）
        assert_eq!(w.dnd_auto_drop(Some(1), 100.0, 100.0), DndAuto::Ignored);
        // 再拖到同列表头 → 解除分组
        assert_eq!(w.dnd_auto_drop(Some(1), 100.0, 10.0), DndAuto::Restructured);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.group_column(), None);
        // 未分组后身体区行重排照旧（零回归）
        assert_eq!(w.dnd_auto_drop(Some(0), 100.0, 100.0), DndAuto::Reordered { from: 0, to: 2 });
    }

    #[test]
    fn grouped_row_drag_source_reports_data_index_at_slot_geometry() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 槽 1 = 数据行 1（组 a 成员）：屏幕 y = 20(表头) + 1*25 + 5 → 命中槽 1
        let (idx, display, rect) = Widget::hit_drag_item(&t, 100.0, 50.0).expect("分组态数据行仍可起拖");
        assert_eq!(idx, 1, "起拖源按数据行号报出（与负载/回写语义一致）");
        assert_eq!(display, "a");
        assert!((rect.1 - 45.0).abs() < 0.01, "幽灵矩形按槽位几何定位");
        // 组带槽（槽 0，y=30）不起拖
        assert!(Widget::hit_drag_item(&t, 100.0, 30.0).is_none());
        // 分组态下作为落点不报插入位（插入线随之隐藏）
        assert!(Widget::drop_index_at(&t, 100.0, 100.0).is_none());
    }

    #[test]
    fn row_drag_header_preview_lights_scrollable_group_only() {
        let mut t = group_fixture();
        // 行拖悬停可滚组列表头 → 点亮预览列 1
        assert!(t.dnd_set_preview(300.0, 10.0));
        assert_eq!(t.group_preview_col.get(), Some(1));
        // 离开表头带 → 熄灭
        assert!(t.dnd_set_preview(300.0, 100.0));
        assert_eq!(t.group_preview_col.get(), None);
        // 收尾清除幂等；首次持有预览时返回 true
        assert!(t.dnd_set_preview(100.0, 5.0));
        assert!(t.dnd_clear_preview());
        assert!(!t.dnd_clear_preview());
    }

    #[test]
    fn grouping_survives_rebind_and_invalidates_dropped_column() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 数据换绑：分组保留并按新数据重新分桶
        t.set_data(vec!["a".to_string(), "a".to_string(), "b".to_string(), "a".to_string()]);
        assert_eq!(t.group_column(), Some(0));
        assert_eq!(t.row_slots.len(), 2 + 4, "两组带行 + 4 成员");
        assert_eq!(t.slot_to_data(1), Some(0));
        assert_eq!(t.slot_to_data(2), Some(1));
        assert_eq!(t.slot_to_data(3), Some(3));
        assert_eq!(t.slot_to_data(4), None, "b 组带行");
        assert_eq!(t.slot_to_data(5), Some(2));
    }

    // ===== 程序化滚动定位（scroll_to_* 系列）=====

    /// 纵向溢出场景：10 行 × 25px = 250px 总高 > 可视区 180px（高 200 - 表头 20）→ 最大可滚 70px。
    /// 测试统一关渐进曲线走立即贴位语义，避免断言依赖逐帧时间。
    fn v_overflow_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..10).map(|i| format!("r{i}")).collect::<Vec<_>>());
        t
    }

    /// 横向场景：左锁列 60 + 可滚 8 列 × 100（总宽 800）+ 右锁列 60；表宽 300
    /// 中部视口 180px、最大横滚 620px。
    fn h_overflow_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("id", "ID", 60.0, false, FixedColumn::Left, vec![]);
        for i in 0..8 {
            t.add_column_fixed(&format!("c{i}"), "C", 100.0, false, FixedColumn::None, vec![]);
        }
        t.add_column_fixed("op", "OP", 60.0, false, FixedColumn::Right, vec![]);
        t
    }

    #[test]
    fn scroll_to_offset_snaps_and_clamps_both_ends() {
        let mut t = v_overflow_fixture();
        assert_eq!(t.get_max_scroll_offset_y(), 70.0);
        assert!(t.scroll_to_offset(50.0));
        assert_eq!(t.scroll_offset_y, 50.0);
        // 越界钳到上下边界
        assert!(t.scroll_to_offset(999.0));
        assert_eq!(t.scroll_offset_y, 70.0);
        assert!(t.scroll_to_offset(-10.0));
        assert_eq!(t.scroll_offset_y, 0.0);
        // 已在目标位：无位移 → false（不触发重绘）
        assert!(!t.scroll_to_offset(0.0));
        // 无溢出的表格不可滚
        let mut flat = Table::new(0.0, 0.0, 400.0, 300.0);
        flat.header_height = 20.0;
        flat.row_height = 25.0;
        flat.smooth_enabled = false;
        flat.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        flat.set_data(vec!["a".to_string()]);
        assert!(!flat.scroll_to_offset(100.0));
        assert_eq!(flat.scroll_offset_y, 0.0);
    }

    #[test]
    fn scroll_to_row_snaps_last_rows_to_bottom() {
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_row(2));
        assert_eq!(t.scroll_offset_y, 50.0, "行顶缘与表头下缘对齐：2 × 25");
        // 末尾行不足一屏→ 钳到底（不强拉到顶部对齐）
        assert!(t.scroll_to_row(9));
        assert_eq!(t.scroll_offset_y, 70.0);
        assert!(!t.scroll_to_row(10), "越界行返回 false");
    }

    #[test]
    fn scroll_to_top_and_bottom_are_clamped_by_current_range() {
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 70.0, "传 f32::MAX 由内部钳到最大可滚量");
        assert!(t.scroll_to_top());
        assert_eq!(t.scroll_offset_y, 0.0);
        assert!(!t.scroll_to_top(), "已在顶部 → 无变化");
    }

    #[test]
    fn scroll_row_into_view_uses_minimum_delta_and_skips_visible() {
        let mut t = v_overflow_fixture(); // 可视区 180px（表高 200 - 表头 20），当前 offset=0
        assert!(!t.scroll_row_into_view(0), "首行已完整可见：不动");
        assert!(!t.scroll_row_into_view(6), "行 6 下缘 175 仍在视口内：不动");
        assert!(t.scroll_row_into_view(7));
        assert_eq!(t.scroll_offset_y, 20.0, "最小滚动量上推：行 7 下缘 200 - 视口 180");
        assert!(!t.scroll_row_into_view(1), "上方行已可见：不动");
        assert!(t.scroll_row_into_view(0));
        assert_eq!(t.scroll_offset_y, 0.0, "被裁在上→ 顶缘对齐");
        assert!(t.scroll_row_into_view(9));
        assert_eq!(t.scroll_offset_y, 70.0, "末行下缘 250 → 钳到底");
        assert!(!t.scroll_row_into_view(99), "越界行返回 false");
    }

    #[test]
    fn scroll_to_row_maps_data_index_through_group_slots() {
        // 六行 b/a/b/a/b/a → 分组后槽位：0=组a带 1=行1 2=行3 3=行5 4=组b带 5=行0 6=行2 7=行4（共 8 槽）；
        // 总高 8×25=200 > 可视区 180 → 最大可滚 20px（不溢出则定位目标会被钳回 0，测不出换算）
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b", "a", "b", "a", "b", "a"].into_iter().map(String::from).collect::<Vec<_>>());
        assert!(t.set_group_column(Some(0)));
        assert_eq!(t.row_slots.len(), 8);
        // 数据行 0 落在槽 5（而非行号 0）：目标 125 钳到最大可滚 20px（未分组时行 0 就在顶部、不会滚）
        assert!(t.scroll_to_row(0));
        assert_eq!(t.scroll_offset_y, 20.0, "分组态按「数据行→槽位」换算定位");
        // 折叠组 b（gi=1，成员行 0/2/4 不入槽）→ 只剩组 a 带 + 行 1/3/5：行 0 不可见
        t.toggle_group_collapsed(1);
        assert_eq!(t.slot_to_data(1), Some(1), "折叠后首个可见数据行为行 1（槽 1）");
        assert!(!t.scroll_to_row(0), "折叠组成员不可见：返回 false 且不动");
        // 既有语义（非本次引入）：toggle_group_collapsed 会把滚动位钳到新范围——
        // 折叠后只余 4 槽（100px）不再溢出可视区 180px → 自动回到 0
        assert_eq!(t.scroll_offset_y, 0.0);
    }

    #[test]
    fn scroll_to_offset_with_easing_chases_and_ignores_duplicate_request() {
        let mut t = v_overflow_fixture();
        t.smooth_enabled = true;
        assert!(t.scroll_to_offset(60.0), "渐进开：启动追及动画即算有变化");
        assert_eq!(t.scroll_offset_y, 0.0, "本帧不落位，交 advance_scroll_anim 逐帧推进");
        assert!(t.scroll_anim_active(), "jump_to 应转入 Follow 且清零惯性");
        // 同一目标的重复请求：追及未完成 → 空操作（不得把未落位的 offset 硬贴到目标上）
        assert!(!t.scroll_to_offset(60.0), "目标未变 → 不重启动画、不请求重绘");
        assert!(t.scroll_anim_active(), "追及未完成，动画不得被取消");
        assert_eq!(t.scroll_offset_y, 0.0, "空操作不得改写 offset");
        // 改向新目标：同样不跳位，只重置动画目标
        assert!(t.scroll_to_offset(30.0));
        assert_eq!(t.scroll_offset_y, 0.0);
        assert_eq!(t.y_anim.get().target, 30.0);
        // 逐帧推进后应收敛到新目标并转 Idle
        for _ in 0..5000 {
            if !t.advance_scroll_anim() {
                break;
            }
        }
        assert_eq!(t.scroll_offset_y, 30.0, "渐进追及应收敛到最后一个绝对目标");
        assert!(!t.scroll_anim_active());
        assert!(!t.scroll_to_offset(30.0), "已在目标位 → 无变化");
    }

    #[test]
    fn scroll_to_offset_x_requires_horizontal_overflow() {
        let mut t = h_overflow_fixture();
        assert_eq!(t.max_scroll_x(), 620.0);
        assert!(t.scroll_to_offset_x(100.0));
        assert_eq!(t.scroll_offset_x, 100.0);
        assert!(t.scroll_to_offset_x(99999.0));
        assert_eq!(t.scroll_offset_x, 620.0, "钳到最大横滚位");
        // 无横向溢出的表格不应启动横动画
        let mut narrow = Table::new(0.0, 0.0, 400.0, 300.0);
        narrow.smooth_enabled = false;
        narrow.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        assert!(!narrow.scroll_to_offset_x(50.0));
        assert!(!narrow.scroll_anim_active());
    }

    /// balance_column_widths 把列宽等比拉伸到恰好铺满时，浮点残差会让 content
    /// 比 track_w 多出不足 1px，裸判定会画出一条滑块≈轨道、拖不动的假滚动条。
    /// 这里钉住：亚像素溢出不画条、不给滚动范围；真溢出仍照常画。
    #[test]
    fn subpixel_horizontal_overflow_does_not_draw_scrollbar() {
        // 视口 100px；两列 60 + 39.9999 = 99.9999，溢出不足阈值 → 无条
        let mut t = Table::new(0.0, 0.0, 100.0, 80.0);
        t.add_column_fixed("a", "A", 60.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 39.9999, false, FixedColumn::None, vec![]);
        assert!(!t.has_horizontal_overflow(), "亚像素残差不算溢出");
        assert_eq!(t.max_scroll_x(), 0.0);
        assert!(t.scrollbar_x_rect().is_none(), "不应画假滚动条");
        assert!(!t.scroll_to_offset_x(10.0));

        // 真溢出 21px → 照常画条、可滚
        let mut real = Table::new(0.0, 0.0, 100.0, 80.0);
        real.add_column_fixed("a", "A", 60.0, false, FixedColumn::None, vec![]);
        real.add_column_fixed("b", "B", 61.0, false, FixedColumn::None, vec![]);
        assert!(real.has_horizontal_overflow());
        assert!((real.max_scroll_x() - 21.0).abs() < 0.01);
        assert!(real.scrollbar_x_rect().is_some());
    }

    #[test]
    fn scroll_column_into_view_skips_locked_and_avoids_trailing_gap() {
        let mut t = h_overflow_fixture(); // 中部视口 180px；可滚列（真实下标 1..=8）局部坐标 0/100/.../700
        assert!(!t.scroll_column_into_view(0), "左锁定列恒可见");
        assert!(!t.scroll_column_into_view(9), "右锁定列恒可见");
        assert!(!t.scroll_column_into_view(99), "越界列");
        assert!(!t.scroll_column_into_view(1), "c0(0..100) 已完整可见：不动");
        assert!(t.scroll_column_into_view(3));
        // c2 右缘 300 贴视口右缘：300 - 180 = 120（而非把整列推到最左的 200）
        assert_eq!(t.scroll_offset_x, 120.0);
        assert!(!t.scroll_column_into_view(3), "c2(200..300) 此时恰填满视口右缘：不动");
        assert!(t.scroll_column_into_view(6));
        assert_eq!(t.scroll_offset_x, 420.0, "c5 右缘 600 → 600 - 180");
        // 往回定位：c3(300..400) 已整体落在视口(420..600)左侧 → 左缘对齐
        assert!(t.scroll_column_into_view(4));
        assert_eq!(t.scroll_offset_x, 300.0, "c3 左缘 300 对齐视口左缘");
        assert!(!t.scroll_column_into_view(4), "回推后 c3 已完整可见：不动");
        assert!(t.scroll_column_into_view(5));
        assert_eq!(t.scroll_offset_x, 320.0, "c4 右缘 500 → 500 - 180");
        assert!(!t.scroll_column_into_view(5), "c4(400..500) 现完整可见：不动");
        // 超出可滚范围时钳到底：c7 右缘 800 → 620，此时 c7(700..800) 完整可见
        assert!(t.scroll_column_into_view(8));
        assert_eq!(t.scroll_offset_x, 620.0);
        assert!(!t.scroll_column_into_view(8), "钳到底后 c7 已完整可见：不反复启动动画");
        // 溢出左缘 → 左缘对齐
        t.scroll_offset_x = 500.0;
        assert!(t.scroll_column_into_view(3));
        assert_eq!(t.scroll_offset_x, 200.0, "c2 左缘 200 与视口左缘对齐");
        assert!(!t.scroll_column_into_view(3), "对齐后 c2(200..300) 完整可见：不动");
    }

    #[test]
    fn rebind_to_shorter_page_clamps_residual_offset_to_top() {
        // 先置于可滚溢出态并滚到底（offset=70）
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 70.0);
        // 翻页到不足一屏：5 行 × 25 = 125 < 可视区 180 → 最大可滚 0
        t.set_data((0..5).map(|i| format!("p{i}")).collect::<Vec<_>>());
        assert_eq!(t.get_max_scroll_offset_y(), 0.0, "末页不满一屏：不可滚");
        assert_eq!(t.scroll_offset_y, 0.0, "换绑后残留偏移钳回归零，从首行起渲染");
        assert_eq!(t.y_anim.get().target, 0.0, "旧动画目标同钳到新范围，防被继续追及回越界位");
        assert!(!t.scroll_anim_active(), "Idle 态不因换绑被复活");
        assert!(t.scrollbar_y_rect().is_none(), "不满一屏：不出现滚动条");
    }

    /// 垂直滑块封顶到轨道 1/4：内容刚过一屏时不再是一根大长条；
    /// 绘制 / 拖拽 / 跳页共用同一高度真源，内容远超一屏时仍走原比例。
    #[test]
    fn vertical_thumb_is_capped_and_shared_across_paths() {
        let t = v_overflow_fixture(); // 可视 180，内容 250（10 行 × 25）
        let available = t.height - t.header_height; // 180
        let original = available * (available / t.content_height()); // 129.6 —— 占轨道 72%，大长条
        let capped = available * Table::VERTICAL_THUMB_MAX_RATIO; // 45

        assert!(original > capped, "夹具应落在需封顶区间");
        assert_eq!(t.vertical_thumb_height(), capped, "滑块封顶到轨道 1/4");
        let (_, _, drawn_h) = t.scrollbar_y_rect().expect("溢出应画条");
        assert_eq!(drawn_h, capped, "绘制高度与真源一致");

        // 内容远超一屏：原比例低于上限时不被截断
        let mut many = v_overflow_fixture();
        many.set_data((0..60).map(|i| format!("r{i}")).collect::<Vec<_>>());
        let small_ratio = available * (available / many.content_height());
        assert!(small_ratio < capped);
        assert!((many.vertical_thumb_height() - small_ratio).abs() < 0.01, "长列表保留原比例");
    }

    /// 在范围内的 Follow 追及目标必须挺过换绑：真实链路上任一点击派发收尾都会
    /// `sync_view_data` 无条件重推绑定数据 → Table 换绑，`scroll_to_offset` 等按钮正是在
    /// 同一次点击里启动动画（渐进开、offset 本帧不落位）。若换绑复位动画，刚设的目标
    /// 当场被抹掉、offset 纹丝不动——即「纵向偏移按钮不管用」回归的防波堤。
    #[test]
    fn rebind_keeps_in_range_follow_animation() {
        let mut t = v_overflow_fixture();
        t.smooth_enabled = true;
        assert!(t.scroll_to_offset(30.0), "渐进开：启动追及即算有变化");
        assert_eq!(t.scroll_offset_y, 0.0, "本帧不落位，交逐帧推进");
        assert!(t.scroll_anim_active());
        // 模拟点击收尾的数据重推：同长数据换绑（max 仍 70，目标 30 在范围内）
        t.set_data((0..10).map(|i| format!("r{i}")).collect::<Vec<_>>());
        assert!(t.scroll_anim_active(), "范围内目标不得被换绑取消");
        assert_eq!(t.y_anim.get().target, 30.0, "目标原样保留");
        assert!(t.advance_scroll_anim(), "换绑后追及应继续推进");
        // 越界目标则钳到新 max：换绑到不足一屏后动画收敛回顶
        t.set_data((0..5).map(|i| format!("p{i}")).collect::<Vec<_>>());
        assert_eq!(t.y_anim.get().target, 0.0, "越界目标钳到 max=0");
        for _ in 0..5000 {
            if !t.advance_scroll_anim() {
                break;
            }
        }
        assert_eq!(t.scroll_offset_y, 0.0, "追及收敛到钳制后的目标：首行起渲染");
    }

    // ===== 行间距（row-gap）=====

    /// 行间距只拓宽行步进：行高不变、表体总高 = 槽位 × 步进 - gap（末行之后不留），
    /// 槽位定位与命中反算同口径（落在缝隙里仍命中上一行）。
    #[test]
    fn row_gap_widens_pitch_but_not_the_row_body() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.row_gap = 5.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..5).map(|i| format!("r{i}")).collect::<Vec<_>>());

        assert_eq!(t.row_pitch(), 30.0);
        assert_eq!(t.content_height(), 145.0, "5×30-5：末行之后不再补 gap");
        assert_eq!(t.get_max_scroll_offset_y(), 0.0, "145 < 可视区 180：不溢出");

        // 槽位顶缘按步进递进；行框高度仍是行高（不含行间距）
        for slot in 0..5 {
            assert_eq!(t.slot_y(slot), 20.0 + 30.0 * slot as f32);
        }
        let (_, _, rect) = t.hit_drag_item(10.0, t.slot_y(1) + 5.0).expect("第二行应可作为拖拽源");
        assert_eq!(rect.3, 25.0, "行框高度不随行间距拉长");

        // 命中按步进反算：缝隙（首行 45..50）算作上一行的延伸
        assert_eq!(t.y_to_slot(44.0), Some(0));
        assert_eq!(t.y_to_slot(47.0), Some(0), "缝隙归上一行");
        assert_eq!(t.y_to_slot(50.0), Some(1), "第二行顶缘在 50");
        assert_eq!(t.y_to_slot(146.0), Some(4));
        assert_eq!(t.y_to_slot(170.0), None, "越过内容底部不再命中");
        assert_eq!(t.y_to_slot(10.0), None, "表头带不算行");

        // 零间距回到逐行紧贴的旧口径
        let mut flat = Table::new(0.0, 0.0, 400.0, 200.0);
        flat.header_height = 20.0;
        flat.row_height = 25.0;
        flat.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        flat.set_data((0..5).map(|i| format!("r{i}")).collect::<Vec<_>>());
        assert_eq!(flat.content_height(), 125.0);
        assert_eq!(flat.y_to_slot(45.0), Some(1), "未配行间距时 45 已属第二行");
    }

    /// 行间距同样进滚动口径：可滚总量与程序化定位按步进算，但需要滚进视口的只是行体本身。
    #[test]
    fn row_gap_keeps_scroll_range_and_positioning_in_sync() {
        let mut t = v_overflow_fixture(); // 10 行 × 25、表头 20、可视区 180
        t.row_gap = 5.0;
        assert_eq!(t.row_pitch(), 30.0);
        assert_eq!(t.content_height(), 295.0, "10×30-5");
        assert_eq!(t.get_max_scroll_offset_y(), 115.0, "295-180");

        // 行 3 顶缘对齐表头下缘：3 × 30 = 90
        assert!(t.scroll_to_row(3));
        assert_eq!(t.scroll_offset_y, 90.0, "定位目标按步进换算");
        assert_eq!(t.slot_y(3), 20.0, "滚到位后行 3 顶缘贴表头下缘");

        // 贴底：末行**行体**下缘贴表底，末行之后的 gap 不占位
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 115.0);
        assert_eq!(t.slot_y(9) + t.row_height, 200.0);

        // 「行完整可见」以行体下缘判定：行 6 顶缘 180、下缘 205 → 上推 25
        assert!(t.scroll_to_top());
        assert!(t.scroll_row_into_view(6));
        assert_eq!(t.scroll_offset_y, 25.0);
        assert!(!t.scroll_row_into_view(5), "行 5 下缘 175 已在视口内：不动");
    }

    // ===== 外框一致性 =====

    /// 小数坐标下（比例布局 / 125% DPI 缩放）背景、裁剪区与外框必须共用同一套像素对齐
    /// 边界：若四边各自 `as i32` 截断，右边框会算到 `x + width - 1`（比裁剪区右缘多 1px）
    /// 而整条被裁掉，表现就是用户反馈的「四边不齐、有的边没了」。
    #[test]
    fn border_sides_share_pixel_aligned_rect() {
        for (x, y, w, h) in [
            (28.4f32, 100.6f32, 1123.6f32, 220.4f32),
            (0.0f32, 0.0f32, 400.0f32, 300.0f32),
        ] {
            let mut t = Table::new(x, y, w, h);
            t.border_width = Some(1.0);
            t.border_color = Some("#e4e7ed".to_string());

            let (bx, by, bw, bh) = t.pixel_rect();
            let thick = 1;
            let sides = [
                (bx, by, bw, thick),                  // 上
                (bx, by + bh - thick, bw, thick),     // 下
                (bx, by, thick, bh),                  // 左
                (bx + bw - thick, by, thick, bh),     // 右
            ];
            for (sx, sy, sw, sh) in sides {
                assert!(sx >= bx && sy >= by, "边框越出上/左边界，会被裁剪区截掉");
                assert!(sx + sw <= bx + bw, "右边框越出右边界（整条会被裁掉）");
                assert!(sy + sh <= by + bh, "下边框越出下边界（整条会被裁掉）");
            }
            // 四边首尾相接：上下铺满整宽、左右铺满整高，角上不留 1px 缺口
            assert_eq!(sides[0].2, bw);
            assert_eq!(sides[1].2, bw);
            assert_eq!(sides[2].3, bh);
            assert_eq!(sides[3].3, bh);
        }
    }

    // ===== 列宽约束 / 拖拽调宽 =====

    #[test]
    fn column_width_is_clamped_by_min_and_max() {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.push_column(TableColumn::new("value", "V", 100.0).with_width_range(60.0, Some(160.0)));
        assert_eq!(t.column_count(), 1);
        assert_eq!(t.column_width(0), Some(100.0));
        assert!(t.set_column_width(0, 40.0));
        assert_eq!(t.column_width(0), Some(60.0), "低于 min-width 钳到下限");
        assert!(t.set_column_width(0, 999.0));
        assert_eq!(t.column_width(0), Some(160.0), "高于 max-width 钳到上限");
        assert!(!t.set_column_width(0, 160.0), "宽度未变 → false（不标脏）");
        assert!(!t.set_column_width(9, 100.0), "越界列不动作");
    }

    /// 表头列右缘 ±3.5px 热区进入调宽拖拽，按「起拖列宽 + 位移」重算并受 min/max 约束。
    #[test]
    fn header_right_edge_drag_resizes_column_within_bounds() {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("value", "V", 100.0).with_width_range(60.0, Some(150.0)));

        // 列右缘 x=100：热区命中 → 进入调宽而非排序
        assert!(t.handle_mouse_pressed(100.5, 10.0).is_none());
        assert_eq!(t.resize_col, Some(0));
        assert!(t.is_scrollbar_dragging(), "调宽与滚动拖拽共用同一条拖拽通道");
        assert!(t.handle_mouse_drag(160.5, 10.0), "右拖 60px → 宽度变化");
        assert_eq!(t.column_width(0), Some(150.0), "超出 max-width 钳到 150");
        assert!(t.handle_mouse_drag(20.5, 10.0));
        assert_eq!(t.column_width(0), Some(60.0), "左拖到底钳到 min-width");
        t.handle_mouse_released();
        assert_eq!(t.resize_col, None, "抬起后退出调宽态");
        assert!(!t.is_scrollbar_dragging());

        // `resizable: false` 的列不产生热区（点击落到排序分支，但不进入调宽态）
        let mut fixed = Table::new(0.0, 0.0, 300.0, 200.0);
        fixed.header_height = 20.0;
        fixed.push_column(TableColumn::new("value", "V", 100.0).with_resizable(false));
        let _ = fixed.handle_mouse_pressed(100.0, 10.0);
        assert_eq!(fixed.resize_col, None);
        assert!(!fixed.is_scrollbar_dragging());
    }

    /// 调宽热区/空白区不得退化为「整块 Table 快照幽灵」；`row-draggable: false` 关行拖、
    /// 保留表头列拖换序（结果集只需要列宽拖拽 + 列头换序 + Tooltip）。
    #[test]
    fn drag_item_requires_column_header_when_row_drag_disabled() {
        use crate::component::widget::widget_trait::Widget;
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("name", "NAME", 100.0));
        t.push_column(TableColumn::new("kind", "KIND", 100.0));
        t.set_data(vec!["devices".to_string(), "readings".to_string()]);
        assert!(Widget::dnd_requires_item_source(&t), "Table 内按下必须有具体可拖项");

        // 列右缘调宽热区：应拒绝起拖，避免退回整表快照幽灵
        assert!(Widget::hit_drag_item(&t, 100.0, 10.0).is_none());
        // 表头本体：列序拖拽照常
        assert!(Widget::hit_drag_item(&t, 50.0, 10.0).is_some());
        // 默认仍允许行拖（其它项目零回归）
        assert!(Widget::hit_drag_item(&t, 50.0, 35.0).is_some());

        t.set_attr("row-draggable", "false");
        assert!(!t.row_draggable);
        assert!(Widget::hit_drag_item(&t, 50.0, 35.0).is_none(), "行拖关闭后数据区不起拖");
        assert!(Widget::hit_drag_item(&t, 50.0, 10.0).is_some(), "列头换序仍保留");
        assert!(Widget::hit_drag_item(&t, 100.0, 10.0).is_none(), "调宽热区仍不起拖");
    }

    // ===== 多级表头 =====

    #[test]
    fn multi_level_header_depth_span_and_leaf_only_sort() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 60.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("a", "A", 100.0).with_header_chain(vec!["总计".into(), "销量".into(), "A".into()]));
        t.push_column(TableColumn::new("b", "B", 100.0).with_header_chain(vec!["总计".into(), "销量".into(), "B".into()]));
        t.push_column(TableColumn::new("c", "C", 100.0).with_header_chain(vec!["备注".into()]));
        assert_eq!(t.header_depth(), 3, "表头层数取最长标题链");
        assert_eq!(t.header_level_h(), 20.0, "表头总高按层均分");
        // 长链列逐层各占一格；单层短链列由唯一节点从顶层纵向贯通到底
        assert_eq!(t.header_node_span(0, 0, 3), (0, 1));
        assert_eq!(t.header_node_span(0, 1, 3), (1, 1));
        assert_eq!(t.header_node_span(0, 2, 3), (2, 1));
        assert_eq!(t.header_node_span(2, 0, 3), (0, 3));

        // 上层分组标题带点击不排序；叶子层才排序
        assert!(t.handle_mouse_pressed(50.0, 10.0).is_none());
        assert_eq!(t.sort_column, None, "顶层分组标题不参与排序");
        assert!(t.handle_mouse_pressed(50.0, 50.0).is_some());
        assert_eq!(t.sort_column, Some(0), "叶子层点击按列排序");
    }

    /// 混合链长（三层 / 两层 / 一层并存）的多级表头：每列的各节点层区间必须不重叠地
    /// 铺满 `[0, depth)`。旧口径让短链列的上层节点向下扩层、叶子又钉在最后一层，
    /// 横向合并只能取最小层数，中间那层没人画格、也就没人画它的右缘列线与底缘行线，
    /// 表头因此出现一整片「边框消失」的空洞（合并单元格越少线）。
    #[test]
    fn multi_level_header_mixed_depth_tiles_without_holes() {
        // 与示例 ac/table.ui 同构：基本信息→身份→姓名/年龄、基本信息→部门、联系方式→电话、状态
        let mut t = Table::new(0.0, 0.0, 990.0, 300.0);
        t.header_height = 90.0;
        for chain in [
            vec!["基本信息", "身份", "姓名"],
            vec!["基本信息", "身份", "年龄"],
            vec!["基本信息", "部门"],
            vec!["联系方式", "电话"],
            vec!["状态"],
        ] {
            let mut col = TableColumn::new("f", chain[chain.len() - 1], 100.0);
            col.header_chain = chain.iter().map(|s| s.to_string()).collect();
            t.push_column(col);
        }
        let depth = t.header_depth();
        assert_eq!(depth, 3);

        // 逐列：叶子节点吃掉缺的层，各节点层区间恰好铺满表头
        for ci in 0..t.columns.len() {
            let len = t.columns[ci].header_chain.len();
            let mut covered = vec![0usize; depth];
            for k in 0..len {
                let (begin, span) = t.header_node_span(ci, k, depth);
                assert_eq!(begin, k, "列 {} 节点 {} 应起于第 {} 层", ci, k, k);
                for cell in covered.iter_mut().skip(begin).take(span) {
                    *cell += 1;
                }
            }
            assert!(
                covered.iter().all(|&n| n == 1),
                "列 {} 的表头层覆盖出现空洞/重叠: {:?}",
                ci,
                covered
            );
        }
        // 两层链（部门 / 电话）：分组格占第 0 层，叶子格纵向跨越第 1~2 层
        assert_eq!(t.header_node_span(2, 0, 3), (0, 1), "部门列的「基本信息」只占顶层");
        assert_eq!(t.header_node_span(2, 1, 3), (1, 2), "部门列的叶子格向下贯通剩余两层");
        // 第 1 层应取到叶子节点（旧口径此处仍返回上层分组节点，导致该层整格漏画）
        assert_eq!(t.header_node_at(2, 1), 1);

        // 叶子格顶缘随链长而变：两层链的叶子自第 1 层起可排序，单层链整个表头带都可排序
        assert_eq!(t.header_leaf_top(2), 30.0);
        assert_eq!(t.header_leaf_top(4), 0.0);
        assert!(t.handle_mouse_pressed(250.0, 40.0).is_some(), "两层链叶子的上沿格也应能排序");
        assert_eq!(t.sort_column, Some(2));
    }

    // ===== 单行自定义样式（row-style） =====

    fn odd_row_highlight(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.row_index % 2 == 1 {
            Some(TableRowStyle::new(Some("#FFF7E6"), Some("#FF6600")))
        } else {
            None
        }
    }

    #[test]
    fn row_style_callback_applies_per_row() {
        register_table_row_style("unit-test-odd-row", odd_row_highlight);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string()]);
        t.set_row_style(Some("unit-test-odd-row".to_string()));
        assert_eq!(t.row_style.as_deref(), Some("unit-test-odd-row"));
        assert!(t.row_style_at(0).is_none(), "偶数行不命中回调 → 回退斑马纹/默认色");
        let s = t.row_style_at(1).expect("奇数行命中行样式");
        assert_eq!(s.bg.as_deref(), Some("#FFF7E6"));
        assert_eq!(s.text.as_deref(), Some("#FF6600"));
        // 关闭后不再生效
        t.set_row_style(None);
        assert!(t.row_style_at(1).is_none());
    }

    /// DSL 单行配色串的解析：`,` `;` 空格作项分隔，`=` `:` 作选择子与颜色的分隔。
    /// 渐变值里的逗号会被项分隔符拆碎，故无选择子的残段要回拼到上一条（否则整条颜色失真）。
    #[test]
    fn parse_row_color_spec_splits_items_and_rejoins_gradient_commas() {
        assert_eq!(
            Table::parse_row_color_spec("2=#FFF7E6, u4=#F0F9EB"),
            vec![
                ("2".to_string(), "#FFF7E6".to_string()),
                ("u4".to_string(), "#F0F9EB".to_string()),
            ]
        );
        // `:` 作键值分隔、`;` 作项分隔同样可用
        assert_eq!(
            Table::parse_row_color_spec("1:#ff0000;3:#0000ff"),
            vec![
                ("1".to_string(), "#ff0000".to_string()),
                ("3".to_string(), "#0000ff".to_string()),
            ]
        );
        // 渐变：逗号被当成项分隔，残段（无选择子）回拼进上一条的值
        let g = Table::parse_row_color_spec("0=linear-gradient(90deg,#ffffff,#ff0000)");
        assert_eq!(g.len(), 1, "渐变不该被拆成多条");
        assert_eq!(g[0].0, "0");
        assert_eq!(g[0].1, "linear-gradient(90deg,#ffffff,#ff0000)");
        // 无选择子 / 无颜色 → 整条丢弃（首个残段没有可回拼的上一条）
        assert!(Table::parse_row_color_spec("#FFF7E6").is_empty());
        assert!(Table::parse_row_color_spec("=red").is_empty());
        assert!(Table::parse_row_color_spec("2=").is_empty());
        assert!(Table::parse_row_color_spec("").is_empty());
    }

    /// 只回背景、不回文字色的行样式回调（用于验证与 DSL 直写的逐字段合并）。
    fn callback_bg_only(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.row_index == 1 {
            Some(TableRowStyle::new(Some("#000000"), None))
        } else {
            None
        }
    }

    /// 回调与 DSL 直写并存时按字段合并：回调已给出的字段保持优先，回调没给的字段由直写补齐。
    #[test]
    fn row_style_callback_and_dsl_map_merge_field_wise() {
        register_table_row_style("unit-test-bg-only", callback_bg_only);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string(), "r2".to_string()]);
        t.set_row_style(Some("unit-test-bg-only".to_string()));
        t.set_row_color_map(
            vec![
                ("1".to_string(), "#FFF7E6".to_string()),
                ("r2".to_string(), "#F0F9EB".to_string()),
            ],
            vec![("1".to_string(), "#123456".to_string())],
        );

        let s = t.row_style_at(1).expect("回调命中行 1");
        assert_eq!(s.bg.as_deref(), Some("#000000"), "回调已给出的背景不该被 DSL 覆盖");
        assert_eq!(s.text.as_deref(), Some("#123456"), "回调未给出的文字色由 DSL 补齐");
        // 回调未命中的行仍走 DSL 直写（此处按 key 命中）
        let s2 = t.row_style_at(2).expect("DSL 命中行 2");
        assert_eq!(s2.bg.as_deref(), Some("#F0F9EB"));
        assert_eq!(s2.text, None);
        assert!(t.row_style_at(0).is_none(), "两条通道都没命中");
    }

    /// 只认 key = r1 的行样式回调（用于验证行序变化后缓存必须作废）。
    fn callback_by_key(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.key == "r1" {
            Some(TableRowStyle::new(Some("#FFF7E6"), None))
        } else {
            None
        }
    }

    /// 行样式缓存的键只是行下标：排序换序后同一行下标对应另一条数据，
    /// 不作废就会把上一轮那行的背景色画到这一行上（换序后首个绘制行尤其明显）。
    #[test]
    fn reordering_rows_invalidates_row_style_cache() {
        register_table_row_style("unit-test-key-row", callback_by_key);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r1".to_string(), "r0".to_string(), "r2".to_string()]);
        t.set_row_style(Some("unit-test-key-row".to_string()));

        assert!(t.row_style_at(0).is_some(), "初始首行是 r1 → 回调命中");
        t.sort_column = Some(0);
        t.sort_ascending = true;
        t.apply_sort();
        assert_eq!(t.data[t.row_proxy.view_to_source(0).unwrap()].key(), "r0", "升序后视图首行应为 r0");
        assert_eq!(t.data[0].key(), "r1", "排序不改变源数据顺序");
        assert!(t.row_style_cache.borrow().is_none(), "换序后必须作废行样式缓存");
        assert!(t.row_style_at(t.row_proxy.view_to_source(0).unwrap()).is_none(), "视图首行按源行取样式");
        assert!(t.row_style_at(t.row_proxy.view_to_source(1).unwrap()).is_some(), "r1 落到视图第 1 行，按源行取样式");
    }

    /// Table 不可 Clone（内含回调与 RefCell），故走一遍完整链路后在锁内就地断言。
    fn inspect_table(src: &str, f: &dyn Fn(&Table)) {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Table 应创建成功");
        let guard = ptr.lock().unwrap();
        f(guard.as_any().downcast_ref::<Table>().expect("应为 Table"));
    }

    /// DSL 静态通道：五族线的开关 / 色 / 宽与单行颜色直写都必须由工厂臂（`create_widget`）落到字段，
    /// 否则 `.ui` 里写了也白写（布尔与字符串属性不走运行期 `set_attr` 那条路）。
    /// 顺带钉住词法层的两个易碎点：双引号串内的 `#RRGGBB` 与逗号不被拆散、`border` 的三种写法都能吃下。
    #[test]
    fn dsl_line_family_and_row_color_attrs_reach_fields() {
        // 五族开关的多种写法：false / true / "on" / 1
        inspect_table(
            r#"Table {
                width: 400px height: 200px
                border: false
                row-line: true
                column-line: "on"
                header-row-line: 1
                header-column-line: false
                header-column-line-color: #ff0000
                header-row-line-width: 2
                row-bg-color: "1=#FFF7E6, u4=#F0F9EB"
                row-text-color: "1=#B88230"
                Column { field: "name" title: "N" width: 100 }
            }"#,
            &|t| {
                assert_eq!(t.show_border, Some(false), "border: false 应只关掉外框而不牵连内线");
                assert_eq!(t.show_row_line, Some(true));
                assert_eq!(t.show_column_line, Some(true), "字符串 on/off 形态同样可用");
                assert_eq!(t.header_row_line, Some(true), "数值 1 等价 true");
                assert_eq!(t.header_column_line, Some(false), "表头列线可单独关闭");
                assert_eq!(t.header_column_line_color.as_deref(), Some("#ff0000"));
                assert_eq!(t.header_row_line_width, Some(2.0));
                // 引号内的逗号与 `#` 未被词法层拆散，两个选择子都进了直写表
                assert_eq!(t.row_bg_map.get("1").map(String::as_str), Some("#FFF7E6"));
                assert_eq!(t.row_bg_map.get("u4").map(String::as_str), Some("#F0F9EB"));
                assert_eq!(t.row_text_map.get("1").map(String::as_str), Some("#B88230"));
            },
        );

        // 简写形态：只在未显式写单值时回填 border_width / border_color，并把开关置真
        // （词法层会把 3 位色扩成 6 位：#ccc → #cccccc）
        inspect_table(
            r#"Table { width: 400px height: 200px border: 1px solid #ccc }"#,
            &|t| {
                assert_eq!(t.show_border, Some(true));
                assert_eq!(t.border_width, Some(1.0));
                assert_eq!(t.border_color.as_deref(), Some("#cccccc"));
            },
        );

        // 单值写在前面时不被简写覆盖
        inspect_table(
            r#"Table { width: 400px height: 200px border-width: 3 border-color: #e4e7ed border: 1px solid #ccc }"#,
            &|t| {
                assert_eq!(t.border_width, Some(3.0), "显式 border-width 不该被简写回填覆盖");
                assert_eq!(t.border_color.as_deref(), Some("#e4e7ed"));
                assert_eq!(t.show_border, Some(true));
            },
        );

        // 全不写 → 五族开关维持「未表态」，观感由表级意图与默认值决定（零回归）
        inspect_table(r#"Table { width: 400px height: 200px }"#, &|t| {
            assert_eq!(t.show_border, None);
            assert_eq!(t.show_row_line, None);
            assert_eq!(t.show_column_line, None);
            assert_eq!(t.header_row_line, None);
            assert_eq!(t.header_column_line, None);
        });
    }

    /// DSL 端到端：`row-gap` 经工厂臂落到字段；负值会让行互相压盖并破坏命中反算，直接忽略。
    #[test]
    fn dsl_row_gap_reaches_field_and_ignores_negative() {
        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px row-gap: 6px }"#, &|t| {
            assert_eq!(t.row_gap, 6.0);
            assert_eq!(t.row_pitch(), 31.0, "步进 = 行高 + 行间距");
        });

        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px }"#, &|t| {
            assert_eq!(t.row_gap, 0.0, "未写 row-gap 时保持零间距");
            assert_eq!(t.content_height(), 0.0, "无数据时表体总高为 0");
        });

        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px row-gap: -8px }"#, &|t| {
            assert_eq!(t.row_gap, 0.0, "负间距应被忽略");
        });
    }

    // ===== 多级树形数据 =====

    /// 手写 `TableItemData` 的行类型：子行字段叫 `kids` 而非 `children`，
    /// 无法被 blanket 实现自动识别，故手写本 trait 并覆写 `children`。
    /// （字段名就叫 `children: Vec<Self>` 的派生结构体走自动识别，见 `derived_children_field_is_auto_detected`。）
    #[derive(Clone)]
    struct TreeNode {
        name: String,
        kids: Vec<TreeNode>,
    }

    impl TreeNode {
        fn leaf(name: &str) -> Self {
            Self { name: name.to_string(), kids: vec![] }
        }
        fn branch(name: &str, kids: Vec<TreeNode>) -> Self {
            Self { name: name.to_string(), kids }
        }
    }

    impl TableItemData for TreeNode {
        fn key(&self) -> String { self.name.clone() }
        fn get_value(&self, field_name: &str) -> Option<String> {
            if field_name.is_empty() || field_name == "value" || field_name == "name" {
                Some(self.name.clone())
            } else {
                None
            }
        }
        fn display_value(&self) -> String { self.name.clone() }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
        fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(self.clone()) }
        fn children(&self) -> Option<Vec<Box<dyn TableItemData>>> {
            if self.kids.is_empty() {
                None
            } else {
                Some(self.kids.iter().map(|k| Box::new(k.clone()) as Box<dyn TableItemData>).collect())
            }
        }
    }

    fn tree_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "名称", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec![
            TreeNode::branch("A", vec![TreeNode::branch("A1", vec![TreeNode::leaf("A1x")]), TreeNode::leaf("A2")]),
            TreeNode::leaf("B"),
        ]);
        t
    }

    #[test]
    fn tree_rows_flatten_by_children_and_toggle_depth() {
        let mut t = tree_fixture();
        assert!(t.tree_enabled, "数据自带 children → 自动进入树形模式");
        assert_eq!(t.data.len(), 2, "默认折叠：只显示顶层两行");
        assert_eq!(t.tree_indent_of(0), 0);
        assert!(!t.toggle_tree_row(1), "叶子行不可切换");

        assert!(t.toggle_tree_row(0));
        assert_eq!(t.data.len(), 4, "展开 A → A / A1 / A2 / B");
        assert_eq!(t.tree_indent_of(1), 1, "子行缩进一层");
        assert!(t.toggle_tree_row(1));
        assert_eq!(t.data.len(), 5, "再展开 A1 → 叶行 A1x");
        assert_eq!(t.tree_indent_of(2), 2, "孙行缩进两层");

        assert!(t.toggle_tree_row(0), "折叠 A 会一并收起其子树");
        assert_eq!(t.data.len(), 2);

        // 关闭树形模式 → 回退为顶层数据（多级子行不再展开）
        t.set_tree(false);
        assert_eq!(t.data.len(), 2);
        assert_eq!(t.tree_indent_of(0), 0);
    }

    #[test]
    fn tree_expand_all_then_collapse_all() {
        let mut t = tree_fixture();
        t.expand_all_tree_rows();
        assert_eq!(t.data.len(), 5, "expand_all 递归展开全部节点");
        t.collapse_all_tree_rows();
        assert_eq!(t.data.len(), 2, "collapse_all 只余顶层");

        // `expand-all: true` 的隐式态下，手动折叠仍应生效（首次切换物化为显式集合）
        let mut t2 = tree_fixture();
        t2.tree_default_expand_all = true;
        t2.expand_all_tree_rows();
        assert_eq!(t2.data.len(), 5);
        assert!(t2.toggle_tree_row(0));
        assert_eq!(t2.data.len(), 2, "默认全展开下也能折叠单个节点");
    }

    /// 模拟 `#[derive(FieldAccessor)]` 生成物的行类型（与示例工程的 `AcTableTreeNode` 一致）：
    /// 只实现 `FieldGettable`，`TableItemData` 全靠 blanket impl，
    /// 因此无需手写 trait —— blanket 会读 `children` 字段（`get_field_any` 返回实际类型）。
    ///
    /// 注：core 内部不能直接用 `#[derive(FieldAccessor)]`（宏生成的是 `huiyu_gui::` 路径），
    /// 故此处手写 `FieldGettable` 以等价验证。
    #[derive(Clone, Debug, Default)]
    struct DerivedNode {
        name: String,
        owner: String,
        children: Vec<DerivedNode>,
    }

    impl DerivedNode {
        fn new(name: &str, owner: &str, children: Vec<DerivedNode>) -> Self {
            Self { name: name.to_string(), owner: owner.to_string(), children }
        }
    }

    impl FieldGettable for DerivedNode {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                "owner" => Some(huiyu_gui_common::Value::String(self.owner.clone())),
                _ => None,
            }
        }
        fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
            match name {
                "children" => Some(Box::new(self.children.clone())),
                _ => None,
            }
        }
    }

    #[test]
    fn derived_children_field_is_auto_detected() {
        // 叶子：children 为空 → 恒为叶子行
        let leaf = DerivedNode::new("前端组", "张三", vec![]);
        assert!(leaf.children().is_none(), "空 children 视为叶子");

        // 父节点：children 非空 → 可展开
        let root = DerivedNode::new(
            "技术中心",
            "李四",
            vec![DerivedNode::new("前端组", "张三", vec![DerivedNode::new("基础平台", "王五", vec![])])],
        );
        let kids = root.children().expect("应自动识别 children 字段");
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].get_value("name").as_deref(), Some("前端组"));
        assert_eq!(kids[0].get_value("owner").as_deref(), Some("张三"));

        // 接入表格后按可见序展平（多级）
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("name", "名称", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec![root, DerivedNode::new("市场中心", "赵六", vec![])]);
        assert!(t.tree_enabled, "派生结构体的 children → 自动进入树形模式");
        assert_eq!(t.data.len(), 2, "默认折叠：只显顶层");
        t.expand_all_tree_rows();
        assert_eq!(t.data.len(), 4, "展开后：技术中心/前端组/基础平台/市场中心");
        assert_eq!(t.tree_indent_of(2), 2, "孙行缩进两层");
    }

    // =====  运行期态自述：排序/勾选/选中/分组/树展开必须跨过整树重建存活 =====

    /// 与 `group_fixture` 同构但 key 互不相同（按 key 寻址需 key 唯一）。
    fn check_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        t
    }

    fn visible(t: &Table) -> Vec<String> {
        t.row_slots.iter().filter_map(|slot| match slot { RowSlot::Data(i) => Some(t.data[*i].display_value()), _ => None }).collect()
    }

    /// 动态列集（SQL 结果集等）：命令式替换列、拖拽列宽与列序后跨整树重建必须原样保留。
    #[test]
    fn runtime_columns_and_widths_survive_rebuild() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.set_columns(vec![
            TableColumn::new("__c0", "id", 120.0),
            TableColumn::new("__c1", "name", 260.0),
        ]);
        t.set_data(vec!["1".to_string(), "2".to_string()]);
        assert!(t.set_column_width(0, 180.0));
        assert!(t.reorder_column_group(1, 0));
        assert_eq!(t.columns().iter().map(|c| c.field.as_str()).collect::<Vec<_>>(), vec!["__c1", "__c0"]);

        let st = t.runtime_state_snapshot(&[]).expect("动态列+行集应交载荷");
        let mut fresh = Table::new(0.0, 0.0, 400.0, 200.0);
        fresh.header_height = 30.0;
        fresh.row_height = 30.0;
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.columns().iter().map(|c| c.field.as_str()).collect::<Vec<_>>(), vec!["__c1", "__c0"]);
        assert_eq!(fresh.column_widths(), vec![260.0, 180.0]);
        assert_eq!(fresh.data.len(), 2);
    }

    /// 排序后的行序与按 key 存活的勾选/选中：下标本身不入库，否则重建后与
    /// 新行序错位（高亮跑到隔壁行上）。
    #[test]
    fn sort_checked_and_selected_survive_roundtrip() {
        let mut t = check_fixture();
        // 命令式灌入的行集本身就是需要搬的态 ⇒ 有行即交载荷（旧口径「无交互态不交」已作废）。
        let st0 = t.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");
        assert_eq!(
            st0.downcast_ref::<TableRuntimeState>().unwrap().rows.as_ref().map(|r| r.len()),
            Some(3),
            "无交互态也要把三行搬过去"
        );
        let mut idle = check_fixture();
        idle.clear_data();
        assert!(idle.runtime_state_snapshot(&[]).is_none(), "空表且无交互态时不交载荷");

        t.sort_by_column(0); // 升序 → a/b/c
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap()); // 视图首行 a 对应源行 1
        t.selected_row = Some(2); // c
        let st = t.runtime_state_snapshot(&[]).expect("排序/勾选/选中任一存在即交载荷");
        let p = st.downcast_ref::<TableRuntimeState>().unwrap();
        assert_eq!(p.sort, Some((0, true)));
        assert_eq!(p.checked_keys, vec!["a".to_string()]);
        assert_eq!(p.selected_key.as_deref(), Some("c"));

        let mut fresh = check_fixture();
        assert_eq!(visible(&fresh), vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["a".to_string(), "b".to_string(), "c".to_string()], "排序应随重建落地");
        assert_eq!(fresh.checked_row_indices(), vec![1], "勾选按 key 找回源下标");
        assert_eq!(fresh.selected_row, Some(2), "选中同理，不会因行序变化错位");
    }

    /// 「已有 `{{}}` 通道者不认领」：`sort-column`/`selected-row` 属绑定宏白名单，
    /// DSL 一旦绑上就由重建时的绑定重放下发模型新值，快照再认领会用重建前的
    /// 旧值盖掉它。勾选集是 `HashSet`（宏 `_ => continue`），无通道，恒认领。
    #[test]
    fn bound_sort_and_selection_are_left_to_the_model() {
        let mut t = check_fixture();
        t.sort_by_column(0);
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap());
        t.selected_row = Some(1);
        let bound = vec!["sort-column".to_string(), "selected-row".to_string()];
        let st = t.runtime_state_snapshot(&bound).unwrap();
        let p = st.downcast_ref::<TableRuntimeState>().unwrap();
        assert!(p.sort.is_none(), "已绑 `sort-column` → 不得认领");
        assert!(p.selected_key.is_none(), "已绑 `selected-row` → 不得认领");
        assert_eq!(p.checked_keys, vec!["a".to_string()], "勾选集无绑定通道，恒认领");
    }

    /// 分组列与折叠组一起搬：`set_group_column` 会重建槽位，故先落列再灌折叠集。
    #[test]
    fn group_column_and_collapsed_groups_survive_roundtrip() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        t.toggle_group_collapsed(0); // 折叠组 a
        let st = t.runtime_state_snapshot(&[]).unwrap();
        {
            let p = st.downcast_ref::<TableRuntimeState>().unwrap();
            assert_eq!(p.group_column, Some(0));
            assert_eq!(p.collapsed_groups, vec!["a".to_string()]);
        }
        let mut fresh = group_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.group_column(), Some(0));
        assert_eq!(fresh.row_slots.len(), 4, "折叠组 a 的成员不应重现");
    }

    /// 树展开集取「快照为准」整体替换：旧实例在 DSL `expand-all: true` 下手动折叠时
    /// 已把隐式全展开物化成显式集合，回注须同时关掉隐式标志，否则被折叠的节点会重新撑开。
    #[test]
    fn tree_expanded_set_replaces_implicit_expand_all() {
        let mut all = tree_fixture();
        all.tree_default_expand_all = true;
        all.expand_all_tree_rows();
        assert_eq!(all.data.len(), 5);
        assert!(all.toggle_tree_row(0), "折叠 A → 物化为显式集合");
        assert_eq!(all.data.len(), 2);
        let st = all.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().tree_expanded,
            vec!["A1".to_string()],
            "只剩未折叠的分支"
        );

        let mut fresh = tree_fixture();
        fresh.tree_default_expand_all = true;
        fresh.expand_all_tree_rows();
        assert_eq!(fresh.data.len(), 5, "重建后的新实例仍是全展开");
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["A".to_string(), "B".to_string()], "A 已折叠 → 其子行不再可见");
        assert!(!fresh.tree_default_expand_all, "隐式全展开标志必须让位于显式集合");
        assert!(!fresh.tree_row_expanded(0), "顶层首行 A 处于折叠态");
        // 再展开 A：被记住的 A1 展开态一并回来（只交显式集不会丢中间层）
        assert!(fresh.toggle_tree_row(0));
        assert_eq!(
            visible(&fresh),
            vec!["A".to_string(), "A1".to_string(), "A1x".to_string(), "A2".to_string(), "B".to_string()],
            "A1 的展开态也被记住"
        );
    }

    /// 同 key 多行不可区分（按 key 寻址的既有口径，与 `tree_expanded`/`collapsed_groups`
    /// 同一约束）：快照去重后只交一个 key，回注只复位到首个匹配行。
    #[test]
    fn duplicate_keys_collapse_to_first_match() {
        let mut t = group_fixture(); // b / a / b
        t.toggle_row_checked(0);
        t.toggle_row_checked(2);
        let st = t.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().checked_keys,
            vec!["b".to_string()],
            "同 key 去重后只交一项，不受 HashSet 迭代序影响"
        );
        let mut fresh = group_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.checked_row_indices(), vec![0]);
    }

    // ===== （真机走查发现）：命令式灌入的行集必须跨过整树重建存活 =====
    //
    // 缺陷原貌：业务在 `on_create` 里经 `with_widget_by_id::<Table, _>` 灌行（DSL 无 `data:` 绑定，
    // 模型里也没这份集合），而动态建窗路径会再走一次整树重建 ⇒ 新实例 `data` 为空、表体全白
    //（真机取证：日志 `feed rows=15 total=20 table=true` 与截图空表同时成立）。

    /// 空表夹具：列结构与 [`check_fixture`] 逐字相同、只是没灌行——模拟整树重建后的新实例。
    fn empty_like_check_fixture() -> Table {
        let mut t = check_fixture();
        t.clear_data();
        t
    }

    /// 行集本身跨重建存活（无任何交互态的普通命令式表，即消息中心那一档）。
    #[test]
    fn imperative_rows_survive_rebuild() {
        let t = check_fixture();
        let st = t.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");
        let mut fresh = empty_like_check_fixture();
        assert!(fresh.data.is_empty(), "重建后的新实例无行");
        fresh.restore_runtime_state(st);
        assert_eq!(
            visible(&fresh),
            vec!["b".to_string(), "a".to_string(), "c".to_string()],
            "行集按原序回来，不得停在空表"
        );
    }

    /// 行集与排序/勾选一起回注：行先落地，按 key 找回下标才有坐标系（空表上回注等于全部落空）。
    #[test]
    fn rows_and_sort_restore_together_into_empty_instance() {
        let mut t = check_fixture();
        t.sort_by_column(0);
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap()); // 视图首行 a 对应源行 1
        let st = t.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = empty_like_check_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(fresh.checked_row_indices(), vec![1], "勾选按 key 找回源下标");
    }

    /// 「已有 `{{}}` 通道者不认领」同样适用于行集；另钉住回注侧的第二道守卫：
    /// 新实例已有模型刚推下的行时，旧行不得盖掉它（本钩子跑在 RE-SYNC 与绑定重放之后）。
    #[test]
    fn bound_rows_are_left_to_the_model() {
        let t = check_fixture();
        assert!(
            t.runtime_state_snapshot(&["data".to_string()]).is_none(),
            "已绑 `data:` ⇒ 行集归模型，不认领"
        );
        let st = t.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = check_fixture();
        fresh.set_data(vec!["新".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["新".to_string()], "模型行优先，重建前的旧行不得覆盖");
    }

    /// 树形表搬**顶层节点**而非扁平可见行：搬后者会把子行重复计入顶层，回注后行数翻倍。
    #[test]
    fn tree_rows_carry_top_level_nodes_not_flattened() {
        let mut all = tree_fixture();
        all.expand_all_tree_rows();
        assert_eq!(all.data.len(), 5);
        let st = all.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().rows.as_ref().map(|r| r.len()),
            Some(2),
            "只搬 A / B 两个顶层节点，不是 5 行扁平可见行"
        );
        let mut fresh = tree_fixture();
        fresh.clear_data();
        fresh.restore_runtime_state(st);
        assert_eq!(
            visible(&fresh),
            vec!["A".to_string(), "A1".to_string(), "A1x".to_string(), "A2".to_string(), "B".to_string()],
            "行集与展开集一起回来，层级不重不丢"
        );
    }
}

// 多级表头合并区的边框像素级回归：几何公式只能证明层数算得对，真正要守的是「合并格四边有线」。
// 混合链长（三层 / 两层 / 一层）下逐层取样列线，并反向断言合并区内部不被补上多余线。
#[cfg(all(test, feature = "tiny-skia"))]
mod merged_header_border_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const PW: usize = 900;
    const PH: usize = 300;

    /// 表头三层 × 单层高 30px：链长 3/3/2/2/2/1，叶子格向下补齐缺的层。
    fn mixed_table() -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 90.0;
        t.row_height = 30.0;
        // 线色取品红，与表头底色 / 正文墨迹都不重色，便于逐像素辨认
        t.border_color = Some("#ff00ff".to_string());
        t.border_width = Some(1.0);
        t.show_column_line = Some(true);
        t.show_row_line = Some(true);
        for (chain, w) in [
            (vec!["基本信息", "身份", "姓名"], 130.0),
            (vec!["基本信息", "身份", "年龄"], 90.0),
            (vec!["基本信息", "部门"], 150.0),
            (vec!["联系方式", "电话"], 170.0),
            (vec!["联系方式", "邮箱"], 240.0),
            (vec!["状态"], 110.0),
        ] {
            let title = chain[chain.len() - 1].to_string();
            let mut col = TableColumn::new("f", &title, w);
            col.header_chain = chain.iter().map(|s| s.to_string()).collect();
            t.push_column(col);
        }
        t
    }

    /// 渲染后取缓冲（0x00RRGGBB）。
    fn pixels(t: &Table) -> Vec<u32> {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        Widget::render(t, &mut render);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    /// 本名列分隔线是否存在：竖线右缘对齐 `right_x`，故取像素列 `right_x - 1`；`bottom_y` 同取上邻行。
    fn has_vline(buf: &[u32], right_x: usize, y: usize) -> bool {
        let v = buf[y * PW + right_x - 1];
        ((v >> 16) & 0xff) > 200 && ((v >> 8) & 0xff) < 80 && (v & 0xff) > 200
    }

    fn has_hline(buf: &[u32], x: usize, bottom_y: usize) -> bool {
        let v = buf[(bottom_y - 1) * PW + x];
        ((v >> 16) & 0xff) > 200 && ((v >> 8) & 0xff) < 80 && (v & 0xff) > 200
    }

    #[test]
    fn merged_header_cells_keep_their_borders() {
        let buf = pixels(&mixed_table());

        // 第 0 层：基本信息（0~370）/ 联系方式（370~780）/ 状态（780~890，整格贯通）
        // 「身份」与「基本信息」之间、以及合并区中间（x=220）不应出现竖线。
        for y in [10usize, 20] {
            assert!(has_vline(&buf, 370, y), "第 0 层基本信息右缘无线");
            assert!(has_vline(&buf, 780, y), "第 0 层联系方式右缘无线");
            assert!(!has_vline(&buf, 220, y), "合并区内部第 0 层不应补线");
        }
        // 层间线：基本信息（370 宽）与联系方式（410 宽）各自底缘
        for x in [100usize, 300, 369, 400, 700] {
            assert!(has_hline(&buf, x, 30), "第 0 层底缘层间线在 x={x} 缺失");
        }

        // 第 1 层：身份(0~220) / 部门(220~370、跨两层) / 电话 / 邮箱
        // x=370 就是旧口径里那片空洞的右缘——当时该列本层整格未绘制，线也跟着消失。
        for y in [40usize, 50] {
            for right_x in [220usize, 370, 540, 780] {
                assert!(has_vline(&buf, right_x, y), "第 1 层 x={right_x} 列线缺失（合并格右缘）");
            }
        }

        // 第 2 层：姓名(0~130) / 年龄(130~220)，部门/电话/邮箱 由上一层的跨层格继续画线
        for y in [65usize, 80] {
            for right_x in [130usize, 220, 370, 540, 780] {
                assert!(has_vline(&buf, right_x, y), "第 2 层 x={right_x} 列线缺失");
            }
        }

        // 跨层合并格内部不得被补上横线：220~370 区间在 y=60 处仍是部门格内部
        for x in [250usize, 300, 360] {
            assert!(!has_hline(&buf, x, 60), "跨层合并格内部被画了横线 x={x}");
        }
        // 但同层的身份格底缘照旧有线
        for x in [50usize, 150, 219] {
            assert!(has_hline(&buf, x, 60), "身份格底缘层间线在 x={x} 缺失");
        }
    }
}

// 五组线（外框 / 表体行线 / 表体列线 / 表头行线 / 表头列线）分族开关、跨族继承、
// 族内配色，以及单行颜色（DSL 直写 + `row-style` 回调）的像素级回归。
// 几何全取整数（表头 30 + 4 行 × 30 = 150 = 画布高）；各族用互不相同的原色，
// 这样「眼前这条线到底由哪一族画的」在像素上可以直接分辨，不至于靠回退链混为一谈。
#[cfg(all(test, feature = "tiny-skia"))]
mod line_family_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const PW: usize = 600;
    const PH: usize = 150;

    /// 三列 × 200（列右缘在 200 / 400 / 600）、四行数据的单层表头表。
    fn fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "B", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("more", "C", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec![
            "u1".to_string(),
            "u2".to_string(),
            "u3".to_string(),
            "u4".to_string(),
        ]);
        t
    }

    /// 渲染后取缓冲（0x00RRGGBB）。
    fn pixels(t: &Table) -> Vec<u32> {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        Widget::render(t, &mut render);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    fn color(buf: &[u32], x: usize, y: usize) -> (u8, u8, u8) {
        let v = buf[y * PW + x];
        (
            ((v >> 16) & 0xff) as u8,
            ((v >> 8) & 0xff) as u8,
            (v & 0xff) as u8,
        )
    }

    const MAGENTA: (u8, u8, u8) = (255, 0, 255);
    const BLUE: (u8, u8, u8) = (0, 0, 255);
    const CYAN: (u8, u8, u8) = (0, 255, 255);
    const GREEN: (u8, u8, u8) = (0, 255, 0);

    /// 采样 x 均避开文字：表头标题居中于 100/300/500，数据文字只占首列（x<40），
    /// 行背景取样固定在末列右侧 x=560。
    #[test]
    fn unset_table_draws_no_line_at_all() {
        let t = fixture();
        // 零回归：一个属性都没写时五组线全部不画（旧口径同样靠 `has_visible_border` 关掉全部）
        assert!(!t.border_visible());
        assert!(!t.row_line_visible());
        assert!(!t.column_line_visible());
        assert!(!t.header_row_line_visible());
        assert!(!t.header_column_line_visible());

        let buf = pixels(&t);
        // 表头底线位（y=29）/ 首行底线位（y=59）/ 首列右缘位（x=199）都与同带无关点同色
        assert_eq!(color(&buf, 250, 29), color(&buf, 250, 24), "默认不该有表头底线");
        assert_eq!(color(&buf, 250, 59), color(&buf, 250, 50), "默认不该有行线");
        assert_eq!(color(&buf, 199, 75), color(&buf, 190, 75), "默认不该有列线");
        assert_eq!(color(&buf, 0, 75), color(&buf, 6, 75), "默认不该有外框");
    }

    #[test]
    fn border_color_switches_the_whole_grid_on() {
        let mut t = fixture();
        t.border_color = Some("#ff00ff".to_string());
        t.show_column_line = Some(true);
        assert!(t.border_visible() && t.row_line_visible() && t.column_line_visible());
        assert!(t.header_row_line_visible() && t.header_column_line_visible());

        let buf = pixels(&t);
        assert_eq!(color(&buf, 0, 75), MAGENTA, "左边外框");
        assert_eq!(color(&buf, 250, 29), MAGENTA, "表头底线");
        assert_eq!(color(&buf, 250, 59), MAGENTA, "表体行线");
        assert_eq!(color(&buf, 199, 75), MAGENTA, "表体列线");
        assert_eq!(color(&buf, 199, 15), MAGENTA, "表头列线");
    }

    /// 典型新需求「只要内线不要外框」：`border: false` + 只点名列线，不应连带关掉别的族。
    #[test]
    fn naming_one_family_draws_it_without_any_frame() {
        let mut t = fixture();
        t.show_border = Some(false);
        t.show_column_line = Some(true);
        t.column_line_color = Some("#ff00ff".to_string());
        assert!(!t.border_visible(), "border: false 只关外框");
        assert!(t.column_line_visible(), "显式写过开关即构成本族意图，不必再配 border-color");
        assert!(t.header_column_line_visible(), "表头列线未单独配置 → 继承表体列线意图");
        assert!(!t.row_line_visible() && !t.header_row_line_visible(), "没被点名的族保持默认");

        let buf = pixels(&t);
        assert_eq!(color(&buf, 199, 75), MAGENTA, "表体列线");
        assert_eq!(color(&buf, 199, 15), MAGENTA, "表头列线（不让竖线在表头与表体之间断开）");
        assert_ne!(color(&buf, 0, 75), MAGENTA, "外框不该被画");
        assert_ne!(color(&buf, 250, 59), MAGENTA, "行线不该被画");
        assert_ne!(color(&buf, 250, 29), MAGENTA, "表头底线不该被画");
    }

    /// 表头两族可单独关掉，不牵连表体同族。
    #[test]
    fn header_families_can_be_switched_off_alone() {
        let mut t = fixture();
        t.border_color = Some("#ff00ff".to_string());
        t.show_column_line = Some(true);
        t.header_column_line = Some(false);
        t.header_row_line = Some(false);
        assert!(t.row_line_visible() && t.column_line_visible());
        assert!(!t.header_column_line_visible() && !t.header_row_line_visible());

        let buf = pixels(&t);
        assert_eq!(color(&buf, 199, 15), color(&buf, 190, 15), "表头列线被单独关掉");
        assert_eq!(color(&buf, 250, 29), color(&buf, 250, 24), "表头底线被单独关掉");
        assert_eq!(color(&buf, 199, 75), MAGENTA, "表体列线不受影响");
        assert_eq!(color(&buf, 250, 59), MAGENTA, "表体行线不受影响");
    }

    /// 各族自己的颜色/宽度生效；表头族未配时逐级继承表体同族 → `border-color` → 主题。
    #[test]
    fn each_family_uses_its_own_color_and_width() {
        let mut t = fixture();
        t.border_color = Some("#ff00ff".to_string()); // 外框 + 表体列线（回退）
        t.show_column_line = Some(true);
        t.row_line_color = Some("#0000ff".to_string()); // 表体行线：蓝、宽 3
        t.row_line_width = Some(3.0);
        t.header_row_line_color = Some("#00ffff".to_string()); // 表头行线：青、宽继承 3
        t.header_column_line_color = Some("#00ff00".to_string()); // 表头列线：绿、宽 5
        t.header_column_line_width = Some(5.0);

        let buf = pixels(&t);
        assert_eq!(color(&buf, 0, 75), MAGENTA, "外框用 border-color");
        assert_eq!(color(&buf, 199, 75), MAGENTA, "表体列线回退 border-color");
        assert_eq!(color(&buf, 250, 59), BLUE, "表体行线用族内色");
        assert_eq!(color(&buf, 250, 57), BLUE, "表体行线宽 3：上沿也在");
        assert_eq!(color(&buf, 250, 56), color(&buf, 250, 50), "宽外不多画");
        assert_eq!(color(&buf, 250, 29), CYAN, "表头行线用族内色");
        assert_eq!(color(&buf, 250, 27), CYAN, "表头行线宽度继承表体行线");
        assert_eq!(color(&buf, 199, 15), GREEN, "表头列线用自己的色");
        assert_eq!(color(&buf, 195, 15), GREEN, "表头列线用自己的宽 5");
        assert_eq!(color(&buf, 194, 15), color(&buf, 190, 15), "表头列线宽外不多画");
    }

    /// DSL 直写单行背景：选择子既可用可见行下标，也可用行 `key()`。
    #[test]
    fn dsl_row_bg_paints_only_the_matched_rows() {
        let mut t = fixture();
        t.set_row_color_map(
            vec![
                ("2".to_string(), "#FFF7E6".to_string()),
                ("u4".to_string(), "#F0F9EB".to_string()),
            ],
            Vec::new(),
        );
        let buf = pixels(&t);
        assert_eq!(color(&buf, 560, 105), (255, 247, 230), "下标选择子未生效");
        assert_eq!(color(&buf, 560, 135), (240, 249, 235), "key 选择子未生效");
        assert_eq!(color(&buf, 560, 45), color(&buf, 560, 75), "未命中的行保持默认底色");
        assert_ne!(color(&buf, 560, 45), (255, 247, 230));
    }

    /// 奇数行走 `row-style` 回调，首行走 DSL 直写：两条通道都要真的落到像素上且互不串扰。
    #[test]
    fn row_bg_from_callback_and_dsl_both_reach_pixels() {
        register_table_row_style("line-family-odd-row", odd_row_style);
        let mut t = fixture();
        t.set_row_style(Some("line-family-odd-row".to_string()));
        t.set_row_color_map(
            vec![("u1".to_string(), "#FFF7E6".to_string())],
            Vec::new(),
        );

        let buf = pixels(&t);
        assert_eq!(color(&buf, 560, 45), (255, 247, 230), "DSL 直写的行背景");
        assert_eq!(color(&buf, 560, 75), (240, 249, 235), "回调给奇数行的背景");
        assert_eq!(color(&buf, 560, 135), (240, 249, 235), "另一奇数行同样走回调");
        let plain = color(&buf, 560, 105);
        assert_ne!(plain, (255, 247, 230), "偶数行不该被 DSL 串色");
        assert_ne!(plain, (240, 249, 235), "偶数行不该被回调串色");
        // 悬停/选中优先级高于单行样式（旧口径不变）
        t.selected_row = Some(0);
        let picked = color(&pixels(&t), 560, 45);
        assert_ne!(picked, (255, 247, 230), "选中行应用选中色而不是单行自定义背景");
    }

    /// 奇数下标行返回背景色（只回背景，文字色沿用默认）。
    fn odd_row_style(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.row_index % 2 == 1 {
            Some(TableRowStyle::new(Some("#F0F9EB"), None))
        } else {
            None
        }
    }

    /// 行间距在像素上就是一条露出底色的空带：行背景与行线仍贴各自的行体，不被 gap 拉长。
    #[test]
    fn row_gap_leaves_a_band_between_rows() {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.row_gap = 10.0;
        t.show_row_line = Some(true);
        t.row_line_color = Some("#ff00ff".to_string());
        t.stripe = true;
        t.stripe_bg_color = Some("#00ff00".to_string());
        t.add_column_fixed("value", "A", PW as f32, false, FixedColumn::None, vec![]);
        t.set_data(vec!["u1".to_string(), "u2".to_string()]);
        assert_eq!(t.content_height(), 70.0, "2×40-10：末行之后不留 gap");

        let buf = pixels(&t);
        // 行体：首行 30..60（默认底色）、第二行 70..100（斑马纹绿）——行高不变
        assert_ne!(color(&buf, 560, 35), GREEN, "首行不受斑马纹影响");
        assert_eq!(color(&buf, 560, 75), GREEN, "第二行背景照旧只铺行高 30");
        // 缝隙 60..70 露出表格底色，不被行背景覆盖
        assert_ne!(color(&buf, 560, 65), GREEN, "行间距不该被行背景铺满");
        assert_eq!(color(&buf, 560, 65), color(&buf, 560, 120), "缝隙露出的是表格底色");
        // 行线仍贴各自行体的底缘（60 / 100），缝隙里没有线
        assert_eq!(color(&buf, 250, 59), MAGENTA, "首行行线仍在行体底缘");
        assert_eq!(color(&buf, 250, 99), MAGENTA, "第二行行线仍在行体底缘");
        assert_ne!(color(&buf, 250, 65), MAGENTA, "缝隙里不该有线");
        assert_ne!(color(&buf, 250, 85), MAGENTA, "第二行体内部不该有线");
    }
}

/// **单元格 Tag 胶囊的 `padding` 写法必须与主引擎同一口径**（ 同类收口）。
///
/// 回归点：旧实现只认单个数字 `padding`，二值/四值简写与 `padding-*` 单边全部静默落回缺省 10。
/// 末三条同时钉住零回归护栏（未声明 / 单值档逐位等于改造前）与「显式 0 不等于未声明」这条分档。
#[cfg(test)]
mod cell_tag_padding_tests {
    use super::*;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn label(attrs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new("Label".to_string());
        for (k, v) in attrs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    #[test]
    fn tag_hpad_reads_every_padding_spelling_like_the_main_engine() {
        // 未声明 ⇒ 历史缺省（既有页面逐像素不变）
        assert_eq!(Table::cell_tag_hpad(&label(&[])), (10.0, 10.0));
        // 单值数字：改造前后同解
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding", px(4.0))])), (4.0, 4.0));
        // 显式 0 是「声明了 0」，不是「没声明」——否则胶囊会凭空加宽 20px
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding", px(0.0))])), (0.0, 0.0));
        // 二值简写 [垂直, 水平] ⇒ 取水平档（旧实现读不到，退成 10/10）
        assert_eq!(
            Table::cell_tag_hpad(&label(&[("padding", AttrValue::Values(vec![px(8.0), px(16.0)]))])),
            (16.0, 16.0)
        );
        // 四值简写 [上, 右, 下, 左] ⇒ 左右可非对称（旧实现只会两侧等宽）
        assert_eq!(
            Table::cell_tag_hpad(&label(&[("padding", AttrValue::Values(vec![px(8.0), px(20.0), px(8.0), px(30.0)]))])),
            (30.0, 20.0)
        );
        // 单边声明只推左
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding-left", px(6.0))])), (6.0, 0.0));
    }
}

// **当前行的对外入口**：命名/越界/清空/绑定四档语义。
// 这里守的是「写法语义」，像素级的「程序化选中 == 点击选中」见 [`selected_row_pixels_tests`]。
#[cfg(test)]
mod selected_row_tests {
    use super::*;

    fn table_with(rows: usize) -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..rows).map(|i| format!("u{i}")).collect::<Vec<String>>());
        t
    }

    /// 三档返回值必须能分辨「没写/乱码」与「写了但表示无选中」——把空串并进 `None`
    /// 会让 `selected-row: {{x}}` 在 x 暂时无值时静默保住上一轮的选中行。
    #[test]
    fn parse_separates_unknown_from_an_explicit_clear() {
        assert_eq!(Table::parse_selected_row(""), Some(None));
        assert_eq!(Table::parse_selected_row("  "), Some(None));
        assert_eq!(Table::parse_selected_row("none"), Some(None));
        assert_eq!(Table::parse_selected_row("OFF"), Some(None));
        assert_eq!(Table::parse_selected_row("false"), Some(None));
        assert_eq!(Table::parse_selected_row("2"), Some(Some(2)));
        assert_eq!(Table::parse_selected_row(" 7 "), Some(Some(7)));
        // 带单位取前导数字（与 `row-bg-color` 选择子同宽容度）
        assert_eq!(Table::parse_selected_row("2px"), Some(Some(2)));
        // 0 是合法行号，不得与「关闭」混为一谈
        assert_eq!(Table::parse_selected_row("0"), Some(Some(0)));
        // 认不出：负数、纯文本、以非数字开头
        assert_eq!(Table::parse_selected_row("-1"), None);
        assert_eq!(Table::parse_selected_row("abc"), None);
        assert_eq!(Table::parse_selected_row("px2"), None);
    }

    /// 绑定/DSL 入口越界**照写**（意图留给后到的行集），命令式入口越界忽略（与
    /// [`List::set_selected_index`](crate::component::widget::list::List::set_selected_index) 对齐）。
    /// 两条时序各有各的理由，这里把差异钉死，避免有人「顺手统一」成夹取或清空。
    #[test]
    fn imperative_bounds_like_list_while_the_dsl_channel_keeps_the_intent() {
        let mut t = table_with(3);
        t.set_selected_row(2);
        assert_eq!(t.selected_row, Some(2), "末行下标 = len-1 应命中");
        // 越界：不夹取、也不清空既有选中
        t.set_selected_row(9);
        assert_eq!(t.selected_row, Some(2), "命令式越界应整条忽略");
        t.clear_selected_row();
        assert_eq!(t.selected_row, None);

        let mut d = Table::new(0.0, 0.0, 400.0, 200.0);
        assert!(d.apply_selected_row("2"), "空表上写 2 仍是状态变化");
        assert_eq!(d.selected_row, Some(2), "构建期数据未到，越界也必须留住意图");
        // 重复下发同值不再报变化（调用方据此决定标脏）
        assert!(!d.apply_selected_row("2"));
        // 认不出 ⇒ 原状
        assert!(!d.apply_selected_row("abc"));
        assert_eq!(d.selected_row, Some(2));
        // 显式清空
        assert!(d.apply_selected_row("none"));
        assert_eq!(d.selected_row, None);
    }

    /// DSL 初值能活过数据下发：`set_data_from_items` 只复位编辑/勾选/划选态，不碰选中行。
    /// 这条时序是「首屏默认选中行天然有底色」成立的前提（另一半）。
    #[test]
    fn dsl_initial_selection_survives_a_late_data_push() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.apply_selected_row("1");
        t.set_data(vec!["u0".to_string(), "u1".to_string(), "u2".to_string()]);
        assert_eq!(t.selected_row, Some(1), "数据推下后 DSL 初值不该被抹掉");

        // 而 `clear_data` 是「整表作废」语义，选中行一并清掉
        t.clear_data();
        assert_eq!(t.selected_row, None, "clear_data 应连带清选中");
    }

    /// `set_attr` 通道真的接上了（此前 Table 完全没覆写该钩子，`{{}}` 绑定被静默吞掉），
    /// 且未识别属性仍走公共几何兜底——覆写不得把 `width`/`height` 弄丢。
    #[test]
    fn set_attr_routes_selected_row_without_shadowing_the_common_fallback() {
        let mut t = table_with(3);
        Widget::set_attr(&mut t, "selected-row", "2");
        assert_eq!(t.selected_row, Some(2));
        Widget::set_attr(&mut t, "selected-row", "none");
        assert_eq!(t.selected_row, None);
        Widget::set_attr(&mut t, "width", "320");
        assert_eq!(Widget::get_size(&t).0, 320.0, "未识别项应继续交 widget_common_attr");
    }

    ///  那条「`selected-row` 有绑定通道者不认领」的注释从此才成立：
    /// 绑过 `{{}}` 时快照必须撒手（由绑定重放下发），没绑时才按 key 认领带走。
    #[test]
    fn runtime_state_claims_the_selection_only_when_unbound() {
        let mut t = table_with(3);
        t.selected_row = Some(1);
        let taken = Widget::runtime_state_snapshot(&t, &[])
            .and_then(|s| s.downcast::<TableRuntimeState>().ok())
            .expect("有选中行就该交载荷");
        assert_eq!(taken.selected_key.as_deref(), Some("u1"));

        let ignored = Widget::runtime_state_snapshot(&t, &["selected-row".to_string()])
            .and_then(|s| s.downcast::<TableRuntimeState>().ok())
            .expect("行集仍归命令式持有，快照照样要搬");
        assert_eq!(ignored.selected_key, None, "已绑 selected-row 时不得用旧值盖掉绑定下发");
    }
}

// **程序化选中必须与点击选中逐像素相同**。
// 业务此前只能自己在行上铺一张 `sel_bar` 图来伪造首屏选中；本模块钉住「同一个渲染分支」，
// 让 `selected-row` / `set_selected_row` 写进去的行天然带选中底色。
#[cfg(all(test, feature = "tiny-skia"))]
mod selected_row_pixels_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const PW: usize = 600;
    const PH: usize = 150;
    /// 选中底色（`:clicked { background-color }` 解析后的值）
    const PICKED: (u8, u8, u8) = (255, 0, 255);

    fn fixture(rows: usize) -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.clicked_bg_color = Some("#ff00ff".to_string());
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "B", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("more", "C", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..rows).map(|i| format!("u{i}")).collect::<Vec<String>>());
        t
    }

    fn pixels(t: &Table) -> Vec<u32> {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        Widget::render(t, &mut render);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    fn color(buf: &[u32], x: usize, y: usize) -> (u8, u8, u8) {
        let v = buf[y * PW + x];
        (
            ((v >> 16) & 0xff) as u8,
            ((v >> 8) & 0xff) as u8,
            (v & 0xff) as u8,
        )
    }

    /// 第 i 行的取样位（避开各列左侧的文字，贴列右缘）。
    fn row_y(i: usize) -> usize {
        30 + i * 30 + 15
    }

    #[test]
    fn programmatic_selection_is_pixel_identical_to_a_click() {
        let mut clicked = fixture(4);
        // 走真实点击链：落到第 2 行第 3 列（x 避开列边界与文字）
        let info = clicked
            .handle_mouse_pressed(500.0, row_y(2) as f32)
            .expect("行体内应命中");
        assert_eq!(info.row_index, 2);
        let a = pixels(&clicked);

        let mut picked = fixture(4);
        picked.set_selected_row(2);
        let b = pixels(&picked);

        // 防空断言：选中行确实与邻行不同色（否则「逐位相等」是恒真式）
        assert_eq!(color(&a, 560, row_y(2)), PICKED, "点击选中行应有底色");
        assert_ne!(color(&a, 560, row_y(1)), PICKED, "未选中行不该被染色");
        // 逐像素相等：`selected_col` 只写不读，不影响画面
        assert_eq!(a, b, "程序化选中与点击选中的渲染必须逐位相同");
        assert_eq!(picked.selected_col, None, "程序化入口不碰列（点击链才会记列）");
    }

    ///  的业务落点：DSL 首屏选中（数据后到）天然有底色，无需业务补图。
    #[test]
    fn initial_selection_lights_up_the_row_without_any_click() {
        let mut t = fixture(0);
        // 模拟工厂臂的时序：先读 `selected-row`，行集稍后才推下来
        t.apply_selected_row("1");
        let empty = pixels(&t);
        assert_ne!(color(&empty, 560, row_y(1)), PICKED, "没有行时一笔选中底色都不该画");

        t.set_data(vec!["u0".to_string(), "u1".to_string(), "u2".to_string()]);
        let buf = pixels(&t);
        assert_eq!(color(&buf, 560, row_y(1)), PICKED, "行集到位后首屏选中行应自动亮起");
        assert_eq!(color(&buf, 560, row_y(0)), color(&buf, 560, row_y(2)), "只染那一行");
    }

    /// 越界下标：不画任何底色，也不丢意图（行集长出来后自动命中）。
    #[test]
    fn out_of_range_index_paints_nothing_yet_keeps_working() {
        let mut t = fixture(3);
        t.apply_selected_row("9");
        assert_eq!(t.selected_row, Some(9));
        let buf = pixels(&t);
        let baseline = pixels(&fixture(3));
        assert_eq!(buf, baseline, "越界选中不得影响画面");

        // 行集长过下标后，同一条选中意图立刻生效——这正是绑定抢跑于数据所需的行为
        t.set_data(vec![
            "u0".to_string(),
            "u1".to_string(),
            "u2".to_string(),
            "u3".to_string(),
        ]);
        assert_eq!(t.selected_row, Some(9), "换绑不该顺手清掉选中意图");
        t.selected_row = Some(2);
        assert_eq!(color(&pixels(&t), 560, row_y(2)), PICKED);
    }
}

// 单元格几何查询的回归。
// 业务侧要能自己算出「第 row 行第 col 列画在哪」才能做悬浮定位、外部遮罩对齐、
// 自动化点击取证——所以这里守的不是某个具体像素值，而是**查询值与渲染链逐位相等**：
// x 必须出自 `col_x`（含锁定带与横向滚动）、y 必须出自 `slot_y`（含表头带、行间距、
// 纵向滚动、分组槽位），合并区尺寸必须与 `render_merged_anchor` 同式。一旦有人另起炉灶
// 再写一套算式，这几条断言会立刻分叉。
#[cfg(test)]
mod cell_geometry_tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    /// 左锁 1 列 + 可滚 3 列（总宽 420 > 中部视口 360，必有横向溢出）+ 右锁 1 列，
    /// 原点非零（10,20）、带 `row-gap`（24+6=30 步进）、4 行数据。
    fn scrolled_fixture() -> Table {
        let mut t = Table::new(10.0, 20.0, 500.0, 260.0);
        t.header_height = 30.0;
        t.row_height = 24.0;
        t.row_gap = 6.0;
        t.add_column_fixed("l0", "L", 80.0, false, FixedColumn::Left, vec![]);
        t.add_column_fixed("s1", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("s2", "B", 120.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("s3", "C", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("r4", "R", 60.0, false, FixedColumn::Right, vec![]);
        t.set_data(vec![
            "r0".to_string(),
            "r1".to_string(),
            "r2".to_string(),
            "r3".to_string(),
        ]);
        t
    }

    #[test]
    fn fixed_column_line_geometry_is_scroll_invariant_and_style_inherits() {
        let mut t = scrolled_fixture();
        // 默认关闭（旧行为零回归）；边界 x 取固定几何：mid_x0 = x+gutter+左锁宽，右缘 = x+width-右锁宽。
        assert!(!t.fixed_column_line_on(), "未写 DSL 时默认关闭");
        assert!(close(t.mid_x0(), 90.0), "左锁带右缘 = 10+80");
        assert!(close(t.x + t.width - t.fixed_right_width(), 450.0), "右锁带左缘 = 10+500-60");

        t.show_fixed_column_line = Some(true);
        t.scroll_offset_x = 99.0;
        assert!(t.fixed_column_line_on());
        // 普通列线跟随可滚列：group_origin_x(None) 随横滚左移；锁带边界线取 mid_x0 不受影响。
        assert!(close(t.group_origin_x(FixedColumn::None), 90.0 - 99.0));
        assert!(close(t.mid_x0(), 90.0), "锁带边界不随横滚移动");
        assert!(close(t.x + t.width - t.fixed_right_width(), 450.0), "右锁带边界不随横滚移动");

        // 样式回退：专属色/宽缺失时继承 column-line 一族。
        t.column_line_color = Some("#ff0000".to_string());
        t.column_line_width = Some(3.0);
        let (w, _) = t.fixed_column_line_attrs();
        assert!(close(w, 3.0), "宽度继承 column-line-width");
        t.fixed_column_line_width = Some(5.0);
        let (w, _) = t.fixed_column_line_attrs();
        assert!(close(w, 5.0), "专属宽度优先");

        // 无锁带的一侧不画：移除右锁列后右锁带宽为 0。
        t.columns[4].fixed = FixedColumn::None;
        assert_eq!(t.fixed_right_width(), 0.0);
    }

    /// 两列 × 三行（键 b/a/b）的分组用表：行高 25、表头 20、原点在 (0,0)。
    fn group_table() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "O", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "b".to_string()]);
        t
    }

    #[test]
    fn cell_rect_reuses_the_render_chain_geometry() {
        let t = scrolled_fixture();
        // 逐格与渲染链出口比对：任何人换算法都会在这里分叉
        for row in 0..4 {
            for col in 0..5 {
                let r = t.cell_rect(row, col).unwrap_or_else(|| panic!("({row},{col}) 应有矩形"));
                assert!(close(r.x, t.col_x(col)), "({row},{col}) x 与 col_x 不一致");
                assert!(close(r.y, t.slot_y(row)), "({row},{col}) y 与 slot_y 不一致");
                assert!(close(r.height, t.row_height), "({row},{col}) 非合并格高应= 行高");
                assert!(close(r.column_width, t.column_width(col).unwrap()));
            }
        }
        // 手算落点：锁定带与可滚带各自的起点
        let a = t.cell_rect(0, 0).unwrap();
        assert!(close(a.x, 10.0) && close(a.y, 50.0) && close(a.width, 80.0), "左锁列起点");
        let b = t.cell_rect(0, 1).unwrap();
        assert!(close(b.x, 90.0), "可滚带首列 = x + 左锁总宽");
        assert!(close(t.cell_rect(0, 2).unwrap().x, 190.0));
        assert!(close(t.cell_rect(0, 3).unwrap().x, 310.0));
        assert!(close(t.cell_rect(0, 4).unwrap().x, 450.0), "右锁列贴右缘");
        // 行步进含 row_gap：第 3 行顶缘 = 表头下 50 + 3×(24+6)
        assert!(close(t.cell_rect(3, 1).unwrap().y, 140.0), "row_gap 必须计入行步进");
        assert!(close(t.row_pitch(), 30.0));
    }

    #[test]
    fn cell_rect_follows_both_scroll_axes_and_keeps_locked_columns() {
        let mut t = scrolled_fixture();
        t.scroll_offset_x = 25.0;
        t.scroll_offset_y = 45.0;
        // 可滚带整体左移、表体整体上移
        assert!(close(t.cell_rect(0, 1).unwrap().x, 65.0), "可滚列应随 scroll_offset_x 左移");
        assert!(close(t.cell_rect(3, 2).unwrap().y, 95.0), "行应随 scroll_offset_y 上移");
        // 锁定列不随横向滚动位移（这正是业务按字面列宽算 x 点不中的原因之一）
        assert!(close(t.cell_rect(0, 0).unwrap().x, 10.0), "左锁列不随横滚位移");
        assert!(close(t.cell_rect(0, 4).unwrap().x, 450.0), "右锁列不随横滚位移");
    }

    #[test]
    fn cell_rect_none_means_not_visible() {
        let t = scrolled_fixture();
        assert!(t.cell_rect(4, 0).is_none(), "行越界");
        assert!(t.cell_rect(0, 5).is_none(), "列越界");

        let mut g = group_table();
        assert!(g.set_group_column(Some(0)));
        // 分组后「数据行号 ≠ 槽位号」：行 0 属组 b，被排到组 a 之后
        // 槽位 = [带, 1, 带, 0, 2] ⇒ 行 0 的顶缘在槽 3
        assert!(close(g.row_y(0).unwrap(), 20.0 + 3.0 * 25.0), "分组态 y 必须按槽位算");
        assert!(close(g.cell_rect(0, 0).unwrap().y, 95.0));
        assert_eq!(g.visible_row_count(), 5, "两条组带行也占槽位");
        // 折叠组 a（下标 0）：成员不入槽 ⇒ 不可见，而不是「坐标为 0」
        g.toggle_group_collapsed(0);
        assert!(g.row_y(1).is_none(), "折叠组成员没有可见矩形");
        assert!(g.cell_rect(1, 0).is_none(), "折叠组成员的 cell_rect 应返回 None");
        assert_eq!(g.visible_row_count(), 4);
        assert!(close(g.row_y(0).unwrap(), 70.0), "折叠后槽位前移，y 随之变化");
    }

    /// DSL `Column width` 是**比例**：列总宽 < 表宽时等比拉伸并逐列 clamp，
    /// 富余不再二次分摊。业务照字面值算命中点必然偏，故把语义钉死在这里。
    #[test]
    fn balance_scales_declared_widths_and_cell_rect_reports_the_effective_ones() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        t.header_height = 30.0;
        t.row_height = 20.0;
        t.add_column_fixed("a", "A", 50.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 150.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        assert!(close(t.cell_rect(0, 0).unwrap().width, 50.0), "未拉伸前列宽照字面");

        t.balance_column_widths(500.0);
        let w = t.column_widths();
        assert!(close(w[0], 50.0 * 5.0 / 3.0) && close(w[1], 100.0 * 5.0 / 3.0) && close(w[2], 250.0),
            "按 avail/total 等比拉伸: {w:?}");
        assert!(close(w.iter().sum::<f32>(), 500.0), "拉伸后恰好铺满表宽");
        // 查询出口给的是拉伸后的实际宽度，累加即第 3 列起点
        let c = t.cell_rect(0, 2).unwrap();
        assert!(close(c.x, w[0] + w[1]) && close(c.width, w[2]), "cell_rect 应反映拉伸结果");
    }

    #[test]
    fn balance_respects_max_width_without_second_pass() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        let mut c3 = TableColumn::new("c", "C", 150.0);
        c3.max_width = Some(200.0);
        t.add_column_fixed("a", "A", 50.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.push_column(c3);
        t.set_data(vec!["r0".to_string()]);

        t.balance_column_widths(500.0);
        let w = t.column_widths();
        assert!(close(w[2], 200.0), "max-width 不得被自适应突破");
        // 单轮分摊：被 clamp 掉的富余不回头补给别的列（当前口径，写进文档以免误解）
        assert!(close(w[0], 50.0 * 5.0 / 3.0) && close(w[1], 100.0 * 5.0 / 3.0));
        assert!(w.iter().sum::<f32>() < 500.0, "夹取后右侧仍留空白，属已知行为");
    }

    /// 选择列 gutter 从可用宽里扣除，且列起点整体右移——业务算命中点时两处都要带上。
    #[test]
    fn selectable_gutter_shrinks_avail_and_shifts_first_column() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        t.set_selectable(true);
        t.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        t.balance_column_widths(500.0);

        let scale = (500.0 - t.gutter()) / 200.0;
        assert!(close(t.column_widths()[0], 100.0 * scale), "拉伸基数应扣掉选择列");
        assert!(close(t.cell_rect(0, 0).unwrap().x, t.gutter()), "首列从 gutter 之后起");
    }

    /// 列总宽 ≥ 表宽时不拉伸，交由横向滚动（否则会把 min-width 挤没、字号挤压）。
    #[test]
    fn balance_leaves_overflowing_columns_to_horizontal_scroll() {
        let mut t = Table::new(0.0, 0.0, 300.0, 300.0);
        t.add_column_fixed("a", "A", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        t.balance_column_widths(300.0);
        assert_eq!(t.column_widths(), vec![200.0, 200.0], "溢出时保持声明值");
        assert!(close(t.max_scroll_x(), 100.0), "溢出部分转为可滚范围");
    }

    /// 锚点 (0,0) 占 2×2；其余格 1×1。
    fn merge_top_left(args: &SpanArgs) -> (usize, usize) {
        if args.row_index == 0 && args.col_index == 0 {
            (2, 2)
        } else {
            (1, 1)
        }
    }

    /// 三列（100/120/140）× 三行、行高 20 + 行间距 5 的合并用表（已挂 span-method）。
    fn span_table() -> Table {
        register_table_span_method("cell-geom-merge-2x2", merge_top_left);
        let mut t = Table::new(0.0, 0.0, 360.0, 300.0);
        t.row_height = 20.0;
        t.row_gap = 5.0;
        t.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 120.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 140.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string(), "r2".to_string()]);
        t.set_span_method(Some("cell-geom-merge-2x2".to_string()));
        t
    }

    #[test]
    fn sorted_merged_cell_edits_source_anchor() {
        let mut t = span_table();
        t.set_data(vec!["z".to_string(), "a".to_string(), "m".to_string()]);
        t.columns[0].editable = true;
        t.columns[0].field = "value".into();
        t.sort_by_column(0);
        assert_eq!(t.slot_to_data(0), Some(1));
        let y = t.y + t.header_height + t.row_pitch() + 5.0;
        t.handle_mouse_dbclick(10.0, y);
        assert_eq!(t.editing_row, Some(1));
        assert_eq!(t.editing_col, Some(0));
        let covered = t.cell_rect(2, 0).unwrap();
        assert!(covered.covered);
        assert_eq!(covered.anchor_row, 1);
        assert_eq!(covered.y, t.y + t.header_height);
        t.editing_text = "edited".into();
        t.commit_edit();
        assert_eq!(t.take_last_committed().unwrap().0, 1);
        assert_eq!(t.cell_text(1, "value", &*t.data[1]), "edited");
        assert_eq!(t.data[0].display_value(), "z");
    }

    /// 合并格的矩形必须等于 `render_merged_anchor` 的算式；被覆盖格回退到锚点矩形并标 `covered`。
    #[test]
    fn cell_rect_matches_merged_anchor_formula_for_spans() {
        let t = span_table();

        let m = t.cell_rect(0, 0).unwrap();
        // 宽 = col_x(0+2) - col_x(0)；高 = rs×pitch - 末尾那段 gap
        assert!(close(m.width, 220.0), "跨 2 列宽 = 前两列之和: {:.1}", m.width);
        assert!(close(m.height, 2.0 * 25.0 - 5.0), "跨 2 行高 = 步进和减 gap");
        assert_eq!((m.row_span, m.col_span, m.anchor_row, m.anchor_col), (2, 2, 0, 0));
        assert!(!m.covered);

        let cov = t.cell_rect(1, 1).unwrap();
        assert!(cov.covered, "(1,1) 被锚点覆盖");
        assert_eq!((cov.anchor_row, cov.anchor_col), (0, 0), "覆盖格回退到锚点坐标");
        assert!(close(cov.x, m.x) && close(cov.y, m.y) && close(cov.width, m.width) && close(cov.height, m.height));

        // 锚点区域之外的普通格保持 1×1
        let plain = t.cell_rect(2, 2).unwrap();
        assert_eq!((plain.row_span, plain.col_span), (1, 1));
        assert!(close(plain.width, 140.0) && close(plain.height, 20.0));

        // 与渲染链同一门控：分组（或树形）激活时不合并，几何退回逐格 1×1
        let mut g = span_table();
        g.set_group_column(Some(0));
        let gated = g.cell_rect(0, 0).unwrap();
        assert_eq!((gated.row_span, gated.col_span), (1, 1), "分组态 span 应失效");
        assert!(close(gated.width, 100.0) && close(gated.height, 20.0));
    }
}

// （用户需求「table 里面的文本数据要能鼠标涂上并复制内容」）：
// 单元格文本划选与 Ctrl+C 复制的常驻门禁。
//
// 文本类断言只依赖「文本左缘 = 第 0 个边界、拖过右缘 = 全选」这类与具体字体度量无关的事实，
// 换字体不会虚报；高亮则走 tiny-skia 离屏缓冲做像素对账（无选区帧 vs 有选区帧）。
#[cfg(all(test, feature = "tiny-skia"))]
mod text_select_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const PW: usize = 400;
    const PH: usize = 200;

    fn new_render() -> TinySkiaRender {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        render
    }

    /// 单列 × N 行：表头 30、行高 30 ⇒ 行 0 文本带 y∈[36,54)，行 1中y=75。
    fn fixture(rows: Vec<&str>, col_w: f32) -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.add_column_fixed("value", "文本", col_w, false, FixedColumn::None, vec![]);
        t.set_data(rows.into_iter().map(|s| s.to_string()).collect());
        t
    }

    /// 按下 + 拖到某 x 的完整划选动作（与 registry 转发序一致：按下起锚、移动扩展选区）。
    fn select(t: &mut Table, press_x: f32, press_y: f32, drag_x: f32) {
        let render = new_render();
        t.handle_mouse_pressed(press_x, press_y);
        t.handle_text_drag(drag_x, &render);
    }

    /// 渲染后取缓冲（0x00RRGGBB）。
    fn pixels(t: &Table) -> Vec<u32> {
        let mut render = new_render();
        Widget::render(t, &mut render);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    /// 按指定缩放比建离屏缓冲（与 `child_coat_tests::page_buf` 同一把高 DPI 口径：
    /// 物理尺寸 = 逻辑尺寸 × scale，绘制吃缩放、命中与选区始终吃逻辑坐标）。
    fn render_at(scale: f32) -> TinySkiaRender {
        let mut render = TinySkiaRender::new((PW as f32 * scale) as u32, (PH as f32 * scale) as u32);
        render.set_scale_factor(scale);
        render
    }

    /// 以 `scale` 渲染后取物理缓冲与其宽高。
    fn pixels_at(t: &Table, scale: f32) -> (Vec<u32>, usize, usize) {
        let mut render = render_at(scale);
        Widget::render(t, &mut render);
        let w = (PW as f32 * scale) as usize;
        let h = (PH as f32 * scale) as usize;
        let mut buf = vec![0u32; w * h];
        render.render_to_buffer(&mut buf);
        (buf, w, h)
    }

    #[test]
    fn drag_across_the_whole_cell_selects_full_text() {
        let mut t = fixture(vec!["ABCDEFGH", "second", "third"], 300.0);
        assert!(!t.is_text_pressing(), "未按下不该有锚点");
        // 首列文本左缘 = 内边距 10；行 0 中心 y = 30 + 15
        select(&mut t, 11.0, 45.0, 299.0);
        assert_eq!(t.get_selected_text().as_deref(), Some("ABCDEFGH"), "整格划选应拿到全文");
        assert!(t.has_text_selection());
        let s = t.text_selection.as_ref().unwrap();
        assert_eq!((s.0, s.1), (0, 0), "选区应记在命中的 (行, 列) 上");
    }

    /// 只拖过半格 → 选中文本应是全文前缀，且随拖拽 x 单调增长：证明逐字命中真的按像素走。
    #[test]
    fn partial_drag_selects_a_prefix_growing_with_x() {
        let mut t = fixture(vec!["ABCDEFGH"], 300.0);
        let render = new_render();
        t.handle_mouse_pressed(11.0, 45.0);
        let short = {
            t.handle_text_drag(18.0, &render);
            t.get_selected_text().unwrap_or_default()
        };
        let long = {
            t.handle_text_drag(280.0, &render);
            t.get_selected_text().unwrap_or_default()
        };
        assert!(!short.is_empty() && short.len() < long.len(), "拖得越远选区应越长: {short} / {long}");
        assert_eq!(long, "ABCDEFGH");
        assert!("ABCDEFGH".starts_with(&short), "半格拖拽应取到全文前缀: {short}");
    }

    /// 省略号截断的格：拖过省略号右缘应把被它盖住的真实尾串一并取回（而不是只拿到 "ABCD…"）。
    #[test]
    fn truncated_cell_still_copies_the_hidden_tail() {
        let long = "ABCDEFGHIJKLMNOP";
        let mut t = fixture(vec![long], 60.0);
        let render = new_render();
        // 前提：本格确实被截断（绘制串 ≠ 全文）
        let avail = (t.columns[0].width - 20.0).max(0.0);
        let display = t.fit_text(&render, long, 13.0, avail);
        assert!(display.ends_with('…') && display != long, "该列应已截断: {display}");

        select(&mut t, 11.0, 45.0, 59.0);
        assert_eq!(t.get_selected_text().as_deref(), Some(long), "省略号格也应能复制全文");
    }

    /// 跳行拖动仍钳制在起始格内（本次范围＝单格划选，不引入矩形选区）。
    #[test]
    fn drag_out_of_the_row_stays_clamped_in_the_anchor_cell() {
        let mut t = fixture(vec!["FIRST_ROW", "SECOND_ROW"], 300.0);
        let render = new_render();
        t.handle_mouse_pressed(11.0, 45.0);
        // 横向拖过整格（拖拽只取 x，纵向移出本行不影响锚点）
        t.handle_text_drag(299.0, &render);
        let s = t.text_selection.as_ref().unwrap();
        assert_eq!((s.0, s.1), (0, 0), "跳行拖动不得移出起始格");
        assert_eq!(s.4, "FIRST_ROW");
    }

    /// 表头、选择列 gutter、模板格、分组带行都不起锚：它们各有自己的拖拽语义，
    /// 划选不得抢走（表头排序、复选框勾选、列宽拖拽、组带折叠）。
    #[test]
    fn header_gutter_template_and_group_band_never_anchor() {
        let mut t = fixture(vec!["ABCDEFGH"], 300.0);
        t.handle_mouse_pressed(50.0, 15.0);
        assert!(!t.is_text_pressing(), "表头按下不起锚");

        let mut t2 = fixture(vec!["ABCDEFGH"], 300.0);
        t2.set_selectable(true);
        t2.handle_mouse_pressed(10.0, 45.0);
        assert!(!t2.is_text_pressing(), "gutter 复选框按下不起锚");

        // 模板格（单元格画的是子件，没有可选文本）
        let mut t3 = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t3.header_height = 30.0;
        t3.row_height = 30.0;
        let col = TableColumn::new("value", "操作", 300.0).with_template(vec![Component::new("Button".to_string())]);
        t3.push_column(col);
        t3.set_data(vec!["r0".to_string()]);
        t3.handle_mouse_pressed(50.0, 45.0);
        assert!(!t3.is_text_pressing(), "模板格不起锚");

        // 分组带行（槽 0 = 组 a 的带行，y 30~60）
        let mut t4 = fixture(vec!["b", "a", "b"], 300.0);
        assert!(t4.set_group_column(Some(0)));
        t4.handle_mouse_pressed(50.0, 35.0);
        assert!(!t4.is_text_pressing(), "分组带行不起锚");

        // 分组态下的数据行（槽 1 = 「a」, y 60~90）照旧可划选
        let mut t5 = fixture(vec!["b", "a", "b"], 300.0);
        assert!(t5.set_group_column(Some(0)));
        t5.handle_mouse_pressed(50.0, 70.0);
        assert!(t5.is_text_pressing(), "分组态数据行应能起锚");
    }

    /// 数据重绑 / 排序 / 分组重建都会作废选区（行号语义已变，残留高亮会指错行）。
    #[test]
    fn rebind_and_sort_and_regroup_invalidate_the_selection() {
        let mut t = fixture(vec!["ABCDEFGH", "zzz"], 300.0);
        select(&mut t, 11.0, 45.0, 299.0);
        assert!(t.has_text_selection());
        t.set_data(vec!["other".to_string(), "second".to_string()]);
        assert!(!t.has_text_selection(), "重新绑定数据后选区应作废");

        let mut t2 = fixture(vec!["ABCDEFGH", "zzz"], 300.0);
        select(&mut t2, 11.0, 45.0, 299.0);
        t2.sort_by_column(0);
        assert!(!t2.has_text_selection(), "排序后选区应作废");

        let mut t3 = fixture(vec!["ABCDEFGH", "zzz"], 300.0);
        select(&mut t3, 11.0, 45.0, 299.0);
        assert!(t3.set_group_column(Some(0)), "应发生分组");
        assert!(!t3.has_text_selection(), "分组后选区应作废");
    }

    /// 抬起：锚点清除、选区保留（松手后还能 Ctrl+C）；再按下别处则选区作废。
    #[test]
    fn release_keeps_selection_but_drops_the_press_anchor() {
        let mut t = fixture(vec!["ABCDEFGH", "zzz"], 300.0);
        select(&mut t, 11.0, 45.0, 299.0);
        t.handle_mouse_released();
        assert!(!t.is_text_pressing(), "抬起必须清锚点（否则松手后悬停移动会继续改选区）");
        assert_eq!(t.get_selected_text().as_deref(), Some("ABCDEFGH"), "抬起后选区仍在");

        t.handle_mouse_pressed(11.0, 75.0);
        assert!(!t.has_text_selection(), "下一次按下应清掉旧选区");
    }

    /// `Ctrl+C` 的门控：无选区时不得消费本次按键（否则表格会拦下其它组件的复制）。
    /// 有选区时走真实剪贴板写入，不在单测里劫持用户剪贴板，故只断言反面。
    #[test]
    fn copy_consumes_the_key_only_when_a_selection_exists() {
        let t = fixture(vec!["ABCDEFGH"], 300.0);
        assert!(!t.copy_selected_text(), "无选区时不应消费 Ctrl+C");
    }

    /// 像素门禁：选区高亮确实画出来了，且不漏出文本行带、不越出本列。
    #[test]
    fn selection_highlight_is_painted_inside_the_text_band() {
        let mut t = fixture(vec!["ABCDEFGH"], 300.0);
        // 基线：先按下（行选中态与第二帧一致），但尚未拖出选区
        t.handle_mouse_pressed(11.0, 45.0);
        let buf0 = pixels(&t);
        let render = new_render();
        t.handle_text_drag(60.0, &render);
        assert!(t.has_text_selection());
        let buf1 = pixels(&t);

        let mut inside = 0usize;
        let mut outside = 0usize;
        for y in 0..PH {
            for x in 0..PW {
                if buf0[y * PW + x] != buf1[y * PW + x] {
                    if (36..54).contains(&y) && x < 300 {
                        inside += 1;
                    } else {
                        outside += 1;
                    }
                }
            }
        }
        assert!(inside > 20, "文本带内应出现高亮像素，实际 {inside}");
        assert_eq!(outside, 0, "高亮不得漏出文本行带 / 本列");
    }

    ///  余项（台账 `[~]`：「真机手验高 DPI（200%）缩放下的贴字精度」）的无头替身：
    /// 本机正好 200%，但观感判定不可复现，改把同一件事钉成像素对账。
    ///
    /// 要量的是两笔：① 逐字边界表在缩放过后的度量下仍能拖到全文（命中吃逻辑坐标、
    /// 度量吃物理像素，一旦两边不同口径，这里先取不到全文）；② 高亮差异像素必须落在
    /// **物理坐标**下的行 0 文本带 [72,108) 与本列 x<600 里 —— 漏出即「高亮不贴字」。
    #[test]
    fn selection_stays_on_the_glyphs_at_200_percent_scale() {
        const S: f32 = 2.0;
        let mut t = fixture(vec!["ABCDEFGH", "second", "third"], 300.0);
        let render = render_at(S);
        // 基线：只按下、未拖出选区（行选中态与第二帧一致）
        t.handle_mouse_pressed(11.0, 45.0);
        let (base, bw, bh) = pixels_at(&t, S);
        t.handle_text_drag(299.0, &render);
        assert_eq!(t.get_selected_text().as_deref(), Some("ABCDEFGH"), "200% 下整格划选仍应取到全文");
        let (now, nw, nh) = pixels_at(&t, S);
        assert_eq!((nw, nh), (bw, bh), "两帧缓冲尺寸应一致");

        let band = (36.0 * S) as usize..(54.0 * S) as usize;
        let col_right = (300.0 * S) as usize;
        let mut inside = 0usize;
        let mut outside = 0usize;
        for y in 0..nh {
            for x in 0..nw {
                if base[y * nw + x] != now[y * nw + x] {
                    if band.contains(&y) && x < col_right {
                        inside += 1;
                    } else {
                        outside += 1;
                    }
                }
            }
        }
        assert!(inside > 40, "200% 下文本带内应出现高亮像素，实际 {inside}");
        assert_eq!(outside, 0, "200% 下高亮不得漏出文本行带 / 本列（这就是「贴字精度」）");
    }

    ///  余项（台账 `[~]`：「嵌套宿主内的表格只验了顶层 registry 与 ScrollView 两条路径」）：
    /// A 通道（DSL `Component {}` 模板）体内挂 Table，由外层 ScrollView 代转按下与拖拽，划选应照旧可用。
    ///
    /// 之所以「预期可用」而不是「等着看」： 的展开发生在 `locate()` **之前**，展开产物就是普通
    /// 内置子树（那是当年「布局/事件/绑定/增量渲染全套机制零改动即识别自定义组件」的设计支点），
    /// 于是宿主拿到的 tag 就是 `Table`、命中走的还是既有 Table 臂。本颗把这个预期钉成常驻门禁 ——
    /// 哪天展开链改为保留自定义 tag、或宿主 Table 臂被绕过，先红在这里，而不是等真机发现。
    #[test]
    fn template_nested_table_is_selectable_through_the_host() {
        use crate::component::widget::scrollview::ScrollView;
        use crate::component::widget::widget_trait::create_widget;
        use crate::ui::component_registry::{
            expand_custom_components, extract_dsl_component_defs, lookup_component_def,
        };
        use huiyu_gui_ui::tree::locate::locate;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // 1) 注册模板：定义体就是一张表
        let mut defs = parse_layout(
            r#"Component { name: "M70NestTbl"; Table { width: 300px; height: 150px } }"#,
        );
        extract_dsl_component_defs(&mut defs);
        assert!(lookup_component_def("M70NestTbl").is_some(), "模板应已注册进 A 通道注册表");

        // 2) 使用处嵌在 ScrollView 内容里 → 命中与派发都由该容器代转
        let mut page = parse_layout(r#"ScrollView { width: 340px; height: 300px; M70NestTbl {} }"#);
        expand_custom_components(&mut page);
        assert_eq!(page[0].children[0].tag, "Table", "A 通道模板应展开为内置 Table 子树");
        let tbl_id = page[0].children[0].id;

        // 3) 与主链路同口径地布局 + 建件
        let layouts = locate(&page);
        let sv_ptr = create_widget(&page[0], &layouts[0], 1.0).expect("顶层 ScrollView 应创建成功");
        let tbl_ptr = {
            let mut g = sv_ptr.lock().unwrap();
            let sv = g
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("顶层节点应为 ScrollView");
            sv.ensure_content_widgets();
            sv.find_widget_by_id(tbl_id).expect("内容区应为模板里的 Table 建件")
        };

        // 4) 给展开出来的表配数据（与 fixture 同一把几何：表头 30 / 行高 30 ⇒ 行 0 文本带 y∈[36,54)）
        {
            let mut tg = tbl_ptr.lock().unwrap();
            let t = tg
                .as_any_mut()
                .downcast_mut::<Table>()
                .expect("内容子件应可 downcast 回 Table");
            t.header_height = 30.0;
            t.row_height = 30.0;
            t.add_column_fixed("value", "文本", 300.0, false, FixedColumn::None, vec![]);
            t.set_data(vec!["ABCDEFGH".to_string()]);
        }
        let (tx, ty) = {
            let w = tbl_ptr.lock().unwrap();
            let (x, y) = w.get_position();
            let (ww, hh) = w.get_size();
            assert!(ww > 0.0 && hh > 0.0, "展开出来的表应拿到非零几何，实得 {ww}x{hh}");
            (x, y)
        };

        // 5) 按下起锚 + 拖拽扩展，全部经由宿主代转（不直接敲 Table 的方法）
        let mut render = new_render();
        let dnd = std::collections::HashSet::new();
        {
            let mut g = sv_ptr.lock().unwrap();
            let sv = g.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            let hit = sv.handle_content_click(tx + 11.0, ty + 45.0, &dnd, &mut render);
            assert!(hit.is_some(), "宿主应把按下转发给模板内的 Table");
            let (dragging, _evs) = sv.handle_content_drag(tx + 299.0, ty + 45.0, &render);
            assert!(dragging, "拖拽应由宿主代转并上报仍在拖");
        }

        let selected = {
            let w = tbl_ptr.lock().unwrap();
            w.as_any()
                .downcast_ref::<Table>()
                .unwrap()
                .get_selected_text()
        };
        assert_eq!(
            selected.as_deref(),
            Some("ABCDEFGH"),
            "A 通道模板里的表格文本应能被宿主代转划选出来"
        );
    }

    /// 一个带具名字段的行数据，用来验证 `$field` / `{{field}}` 两种语法在表单元格都可用。
    #[derive(Clone)]
    struct DollarRow;
    impl TableItemData for DollarRow {
        fn key(&self) -> String { "k".to_string() }
        fn get_value(&self, f: &str) -> Option<String> {
            match f {
                "op1" => Some("判诊".to_string()),
                "count" => Some("3".to_string()),
                "c" => Some("#409EFF".to_string()),
                _ => None,
            }
        }
        fn display_value(&self) -> String { "D".to_string() }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(DollarRow) }
        fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(DollarRow) }
    }

    /// Table 单元格现在同时认 `$field`（与 List/Tree 同语法）与 `{{field}}`；
    ///  判据：散文里的 `$100`、非字段字面文本不得被误当占位符解析。
    #[test]
    fn cell_template_supports_dollar_field_and_braces() {
        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let row = DollarRow;
        // $field 与 {{field}} 均解析到行数据字段值
        assert_eq!(t.resolve_template_with_data("$op1", 0, "k", "D", &row), "判诊");
        assert_eq!(t.resolve_template_with_data("$row.op1", 0, "k", "D", &row), "判诊", "`$row.field` 与 `$field` 等价");
        assert_eq!(t.resolve_template_with_data("{{op1}}", 0, "k", "D", &row), "判诊");
        // 未知字段保留原文
        assert_eq!(t.resolve_template_with_data("$row.nope", 0, "k", "D", &row), "$row.nope");
        // 内置变量仍走原路径
        assert_eq!(t.resolve_template_with_data("$index", 7, "k", "D", &row), "7");
        // 混合文本中的 `$count` 也被替换
        assert_eq!(t.resolve_template_with_data("共 $count 条", 0, "k", "D", &row), "共 3 条");
        // `$100`（数字开头）不是字段，原样保留（不误报、不误替换）
        assert_eq!(t.resolve_template_with_data("价格 $100", 0, "k", "D", &row), "价格 $100");
    }

    /// `color` 三种声明形态都按行解析（2026-11-28 报障：`color: {{field}}` 裸写不生效，
    /// Interpolation 存的是裸字段名、花括号已被词法器吃掉，resolve 只认带花括号原文 ⇒ 回退缺省色）。
    #[test]
    fn cell_label_color_resolves_per_row() {
        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let row = DollarRow;
        let fallback = Color::rgb(96, 98, 102);

        let blue = crate::ui::builder::parse_color("#409EFF").unwrap();

        let mut comp = Component::new("Label".into());
        comp.attributes.insert("color".into(), AttrValue::Color("#409EFF".into()));
        assert_eq!(t.cell_label_color(&comp, 0, "k", "D", &row, fallback), blue);

        let mut comp = Component::new("Label".into());
        comp.attributes.insert("color".into(), AttrValue::String("{{c}}".into()));
        assert_eq!(t.cell_label_color(&comp, 0, "k", "D", &row, fallback), blue,
            "引号串保留 {{}} 原文，resolve 按行解析");

        let mut comp = Component::new("Label".into());
        comp.attributes.insert("color".into(), AttrValue::Interpolation("c".into()));
        assert_eq!(t.cell_label_color(&comp, 0, "k", "D", &row, fallback), blue,
            "裸写 {{field}} 折成裸字段名后要补回花括号再解析");

        // 字段缺失 ⇒ 回退缺省色，不 panic
        let mut comp = Component::new("Label".into());
        comp.attributes.insert("color".into(), AttrValue::Interpolation("nope".into()));
        assert_eq!(t.cell_label_color(&comp, 0, "k", "D", &row, fallback), fallback);
    }

    #[test]
    fn cell_color_tokens_pass_through_when_unset() {
        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        assert_eq!(t.resolve_cell_color_tokens("none"), "none");
        assert_eq!(t.resolve_cell_color_tokens("#c0c4cc"), "#c0c4cc");
    }

    /// 判据：`is_bare_dollar_token` 只对「整串恰为一个 `$ident`」为真，混合文本/数字开头为假。
    #[test]
    fn bare_dollar_token_predicate() {
        assert!(is_bare_dollar_token("$op1"));
        assert!(is_bare_dollar_token("$a_b2"));
        assert!(!is_bare_dollar_token("$100"), "数字开头不是合法标识符");
        assert!(!is_bare_dollar_token("共 $count 条"), "含前后文本不算裸 token");
        assert!(!is_bare_dollar_token(""), "空串");
        assert!(!is_bare_dollar_token("$"), "只有 $ 无字段名");
    }
}

// 单元格多行渲染的回归。
//
// 这组守的不是某个像素值，而是三条口径：
// ① `max-lines` 未声明（0）时仍是一格一行：只画首个硬换行段（渲染层位图高度现已按实际行数
//   算，整串含 `\n` 交下去会溢出到下一行），后段只交给浮层；
// ② 声明后按硬换行分段、逐段各自截断，行数被砍时末行带 `…`；
// ③ 行高被抬到容得下的高度，且「看不全」的判据与真实截断同源。
#[cfg(test)]
mod multiline_cell_tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    /// 定宽渲染器：每字符恒 8px（与字号无关），让换行/截断断言完全确定。
    struct FixedRender;
    impl Render for FixedRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 列宽 100 ⇒ 可用宽 = 100 - 10 - 10 = 80px ⇒ 每行至多 10 个字符。
    fn fixture() -> (Table, TableColumn) {
        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        (t, TableColumn::new("d", "D", 100.0))
    }

    /// ① 未声明 `max-lines`：仍是一个 `display`，且**只画首个 `\n` 段**（渲染层位图高度现已按
    /// 实际行数算，整串含 `\n` 交下去会把后几段真的画出来、越过行带压到下一行），
    /// 被藏的后段由 `truncated` 交给悬停浮层。
    #[test]
    fn undelcared_max_lines_keeps_single_line() {
        let r = FixedRender;
        let (t, col) = fixture();
        assert_eq!(t.max_lines, 0, "默认必须为 0");
        let geo = t.cell_text_geometry_of(&r, "aa\nbb", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines.len(), 1, "未开多行 ⇒ 仍单行绘制");
        assert_eq!(geo.display, "aa\u{2026}", "只画首段，并标出后面还有内容");
        assert_eq!(geo.cell_text, "aa", "划选副本只取看得见的那段");
        assert!(geo.truncated, "被 `\\n` 藏起来的部分算看不全（浮层据此弹出）");
        assert!(close(geo.line_step, 15.6));
        // 垂直落位与旧式逐字相同：y + (row_height - font_size) / 2
        assert!(close(geo.y, (t.row_height - 13.0) / 2.0));
    }

    /// ①b 数据本身没有硬换行时逐字等于旧口径（不补省略号、也不算看不全）。
    #[test]
    fn single_line_without_newline_stays_untouched() {
        let r = FixedRender;
        let (t, col) = fixture();
        let geo = t.cell_text_geometry_of(&r, "hello", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.display, "hello");
        assert_eq!(geo.lines.len(), 1);
        assert!(!geo.truncated, "没超宽也没后段 ⇒ 不算看不全");
    }

    /// ② 声明后按硬换行分段；行高抬到 `max-lines × 行距 + 4`。
    #[test]
    fn max_lines_splits_hard_newlines_and_raises_row_height() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.row_height = 30.0;
        t.set_max_lines(2);
        assert!(close(t.row_height, 2.0 * 13.0 * 1.2 + 4.0), "行高要被抬到容得下两行: {}", t.row_height);

        let geo = t.cell_text_geometry_of(&r, "aa\nbb", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines, vec!["aa".to_string(), "bb".to_string()]);
        assert!(!geo.truncated, "两行都在上限内且未超宽 ⇒ 不算看不全");
        // 逐行步进 = 行距；第二行比第一行低一个 line_step
        assert!(close(geo.line_step, 15.6));
        // 垂直居中：块高 31.2 < 行高 35.2 ⇒ 上下留白均分
        assert!(close(geo.y, (35.2 - 31.2) / 2.0 + (15.6 - 13.0) / 2.0));
    }

    /// ③ 段数超上限：砍尾，且末行补 `…` 告诉用户「下面还有」。
    #[test]
    fn max_lines_truncates_tail_with_ellipsis() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.set_max_lines(2);
        let geo = t.cell_text_geometry_of(&r, "aa\nbb\ncc", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines.len(), 2, "最多画 2 行");
        assert_eq!(geo.lines[1], "bb\u{2026}", "末行要带省略号标出还有内容");
        assert!(geo.truncated, "行数被砍也算看不全（浮层据此弹出）");
    }

    /// ④ 某一段自身超列宽：只截该段（不再把整串当单行截），其余行原样。
    #[test]
    fn max_lines_truncates_each_segment_independently() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.set_max_lines(2);
        let geo = t.cell_text_geometry_of(&r, "0123456789abcdef\nok", &col, 0.0, 0.0, 0.0);
        assert!(geo.lines[0].ends_with('\u{2026}'), "超宽那段要自己截: {:?}", geo.lines[0]);
        assert!(geo.lines[0].chars().count() <= 10, "截后不得超可用宽");
        assert_eq!(geo.lines[1], "ok", "没超宽的段不动");
        assert!(geo.truncated);
    }

    /// ⑤ 多行格不参与划选（选区几何仍是单行口径，硬划会与画面错位）。
    #[test]
    fn multiline_cell_is_not_text_selectable() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.add_column_fixed("d", "D", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["aa\nbb".to_string()]);
        // 未开多行：仍可划选（旧口径）
        assert!(t.text_cell_at(20.0, 30.0).is_some(), "单行格应可划选");
        t.set_max_lines(2);
        assert!(t.text_cell_at(20.0, 30.0).is_none(), "多行格暂不参与划选");
    }

    /// 列级表头配色：`with_header_colors` 落位 + 缺省 None（缺省时渲染回退表级/主题，零回归）。
    /// DSL `Column { header-text-color / header-bg-color }` 经 widget_trait 解析落到这两个字段。
    #[test]
    fn column_header_colors_default_none_and_builder_applies() {
        let plain = TableColumn::new("a", "甲", 100.0);
        assert!(plain.header_text_color.is_none(), "缺省列不得带表头文本色（回退表级配置）");
        assert!(plain.header_bg_color.is_none(), "缺省列不得带表头背景色（回退表级配置）");

        let styled = TableColumn::new("b", "乙", 100.0)
            .with_header_colors(Some("#ff0000".into()), Some("gradient:...".into()));
        assert_eq!(styled.header_text_color.as_deref(), Some("#ff0000"));
        assert!(styled.header_bg_color.is_some());
    }

    /// 「跟随表级」的默认值语义：`inherit` / `auto` / `default` / 空白串在构建期即归一为 `None`，
    /// 渲染层据此回退表级配置——列级不会因为写了个关键字（或复制来的残留值）把表级色打掉。
    #[test]
    fn column_header_colors_inherit_keywords_fall_back_to_table_level() {
        for kw in ["inherit", "INHERIT", "auto", "default", "  ", ""] {
            let col = TableColumn::new("c", "丙", 80.0)
                .with_header_colors(Some(kw.into()), Some(kw.into()));
            assert!(
                col.header_text_color.is_none(),
                "`{kw}` 应归一为 None（跟随表级），实得 {:?}",
                col.header_text_color
            );
            assert!(
                col.header_bg_color.is_none(),
                "`{kw}` 应归一为 None（跟随表级），实得 {:?}",
                col.header_bg_color
            );
        }

        // 非法颜色串不归一（字段保留原样），渲染层靠「解析成功才覆盖」回退表级——
        // 此处钉住解析判定本身：非法串解析不出样式 ⇒ 渲染必走表级分支。
        let bad = TableColumn::new("d", "丁", 80.0)
            .with_header_colors(Some("not-a-color".into()), Some("not-a-color".into()));
        assert!(
            crate::ui::gradient_util::parse_color_style(bad.header_text_color.as_deref().unwrap()).is_none(),
            "非法串不应解析出样式——渲染层据此回退表级而非主题色"
        );
    }
}

/// **hover 增量帧不得擦掉滚动条**：C3 把鼠标悬停的相邻行并集成全宽横带（`x .. x+width`），
/// `render_hover_rows_only` 用底色铺满该带再重画行，但滚动条竖带正落在表格右缘 `width-8..width`
/// 之内。若增量帧不补画滚动条，鼠标划过滑块所在行时滑块被行底色整段抹掉，表现为「表格把
/// 滚动条遮住 / 滚动条时隐时现」，也是用户想去拖滚动条时先划过数据行、滑块先消失的根因。
/// 钉住：整帧画出的滑块像素，在只重绘覆盖它的 hover 行带后必须逐像素保留。
#[cfg(all(test, feature = "tiny-skia"))]
mod scrollbar_hover_preserve_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const PW: usize = 400;
    const PH: usize = 200;

    fn fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..20).map(|i| format!("r{i}")).collect::<Vec<_>>());
        t
    }

    fn render_full(t: &Table) -> Vec<u32> {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        Widget::render(t, &mut render);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    /// 模拟一次 hover 增量帧：在整帧缓冲之上，只重绘覆盖滑块的那条行带。
    fn render_hover_band(t: &Table, band: (f32, f32, f32, f32)) -> Vec<u32> {
        let mut render = TinySkiaRender::new(PW as u32, PH as u32);
        render.set_scale_factor(1.0);
        // 先把整帧铺进同一渲染器，模拟真实持久画布上「上一帧完整、本帧只补一条带」。
        Widget::render(t, &mut render);
        t.render_hover_rows_only(&mut render, band);
        let mut buf = vec![0u32; PW * PH];
        render.render_to_buffer(&mut buf);
        buf
    }

    fn color(buf: &[u32], x: usize, y: usize) -> u32 {
        buf[y * PW + x]
    }

    #[test]
    fn hover_row_band_keeps_scrollbar_thumb() {
        let t = fixture();
        let (sx, sy, sh) = t.scrollbar_y_rect().expect("20 行数据应溢出并画滑块");
        let sx = sx as usize;
        let sy = sy as usize;
        let sh = sh as usize;

        let full = render_full(&t);
        // 滑块中段一个像素：整帧下应是滑块色（非表底色）。
        let mid_y = sy + sh / 2;
        let px_full = color(&full, sx + 3, mid_y);
        let bg = color(&full, sx - 20, mid_y); // 同一行、滑块左侧的数据区底色
        assert_ne!(px_full, bg, "滑块像素应与数据区底色不同（前置事实）");

        // 覆盖滑块中段的相邻行带（全宽 = 表宽），正是 C3 hover_damage_rect 的形状。
        let band = (t.x, sy as f32 - 1.0, t.width, (sh + 2) as f32);
        let hover = render_hover_band(&t, band);
        let px_hover = color(&hover, sx + 3, mid_y);
        assert_eq!(px_hover, px_full, "hover 增量帧重绘覆盖行带后，滑块像素必须保留");
    }

    /// 病例收藏页（`case_collect.ui`）的场景：末尾「操作」列 `fixed: "right"`，
    /// 前面多列可横滚，行数据 20 条触发竖滚。锁定带边界线与竖滚滑块同处表格右缘，
    /// 都会被 hover 行带底色铺掉——钉住两者在增量帧里都恢复。
    fn fixed_right_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, PW as f32, PH as f32);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        // 打开锁定带边界线：它默认关闭，打开后才能真正验证「补画固定列分界线」。
        t.show_fixed_column_line = Some(true);
        // 两列可横滚 + 末尾操作列固定右侧，对齐病例收藏表的列结构。
        t.add_column_fixed("value", "值", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("reason", "原因", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("operation", "操作", 100.0, false, FixedColumn::Right, vec![]);
        t.set_data((0..20).map(|i| format!("r{i}")).collect::<Vec<_>>());
        t
    }

    #[test]
    fn hover_band_keeps_scrollbar_and_fixed_right_border() {
        let t = fixed_right_fixture();
        let (sx, sy, sh) = t.scrollbar_y_rect().expect("20 行数据应溢出并画滑块");
        let sx = sx as usize;
        let sy = sy as usize;
        let sh = sh as usize;
        let mid_y = sy + sh / 2;

        let full = render_full(&t);
        // `fill_vline` 把线的右缘对齐到边界 x，线宽 1px 落在 x-1 上。
        let boundary_x = (t.x + t.width - t.fixed_right_width()) as usize - 1;
        let border_full = color(&full, boundary_x, mid_y);
        let neighbor_full = color(&full, boundary_x + 3, mid_y);
        assert_ne!(
            border_full, neighbor_full,
            "前置事实：锁定带边界线应与相邻单元格底色不同"
        );
        let thumb_full = color(&full, sx + 3, mid_y);
        let bg_full = color(&full, sx - 20, mid_y);
        assert_ne!(thumb_full, bg_full, "前置事实：滑块像素应与数据区底色不同");

        // 覆盖滑块中段、从表左缘铺到右缘的整条行带 = C3 hover_damage_rect 的形状。
        let band = (t.x, sy as f32 - 1.0, t.width, (sh + 2) as f32);
        let hover = render_hover_band(&t, band);

        assert_eq!(
            color(&hover, sx + 3, mid_y),
            thumb_full,
            "hover 增量帧：竖滚滑块像素必须保留"
        );
        assert_eq!(
            color(&hover, boundary_x, mid_y),
            border_full,
            "hover 增量帧：右锁带边界线像素必须保留"
        );

        // 全量帧 parity：被本次重绘覆盖的整条带内，增量帧应与整帧逐像素一致。
        // 这样即便以后在右缘新增装饰（新列线、角标等），只要增量帧漏画就会被抓住。
        let x0 = t.x as usize;
        let y0 = sy.saturating_sub(1);
        let x1 = (t.x + t.width) as usize;
        let y1 = (sy + sh + 1).min(PH - 1);
        for y in y0..y1 {
            for x in x0..x1 {
                assert_eq!(
                    color(&hover, x, y),
                    color(&full, x, y),
                    "hover 增量帧与整帧在覆盖带内应逐像素一致 @ ({x},{y})"
                );
            }
        }
    }
}
