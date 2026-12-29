/// `render_label_at` 的参数包，避免长参数列表。
struct RenderLabelAtArgs<'a> {
    render: &'a mut dyn Render,
    component: &'a Component,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    index: usize,
}

struct RenderNestedHlayoutArgs<'a> {
    render: &'a mut dyn Render,
    layout: &'a Component,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    index: usize,
}

pub struct RenderImageAtArgs<'a> {
    pub render: &'a mut dyn Render,
    pub component: &'a Component,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub index: usize,
}
pub struct RenderButtonAtArgs<'a> {
    pub render: &'a mut dyn Render,
    pub component: &'a Component,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub index: usize,
    pub is_hovered: bool,
}

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

use crate::component::widget::layout_util;
use crate::component::virtual_view::{
    compose_orders, content_extent, filter_order_by_predicate, sort_order_by_key,
    text_contains_ignore_case, visible_range, RowProxy, RowWindow, SortOrder, VirtualStats, VisibleRange,
};
use crate::component::widget::widget_trait::{Widget, Clickable, DndAuto, dnd_mapped_index,
    row_text_width, row_label_text_x, row_button_text_x};
use crate::component::widget::scrollview::{
    ScrollAnim, scroll_now_ms, SCROLL_MODE_FOLLOW, SCROLL_MODE_IDLE, SCROLL_FOLLOW_TAU,
    SCROLL_FLING_TAU, SCROLL_FLING_MIN_VEL, SCROLL_FLING_MAX_VEL, SCROLL_SETTLE_EPS,
    SCROLL_VEL_SAMPLE_MIN_MS, SCROLL_WHEEL_NOTCH_STEP,
};
use crate::operation::hoverable::Hoverable;

/// List 数据项的统一访问接口
/// 支持基础类型、String、以及实现了 get_field(&self, &str) -> Option&lt;Value&gt; 的结构体
pub trait ListItemData: Send + Sync + 'static {
    /// 按字段名获取值，返回字符串表示
    fn get_value(&self, field_name: &str) -> Option<String>;
    /// 获取默认显示值（当模板中未指定字段名时使用）
    fn display_value(&self) -> String;
    /// 将自身 clone 为 Box&lt;dyn Any&gt;，用于回调传参时 downcast 为具体类型
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync>;
    /// 克隆为保留具体类型的 `Box<dyn ListItemData>`。
    /// 用于 list_data_cache（存 `Arc<dyn ListItemData>`）在重建后回填 List：
    /// 若改用 `AnyListItemData::new(clone_any())` 会把具体类型（如 impl FieldGettable
    /// 的结构体）擦除成 `Box<dyn Any>`，导致 `display_value` 无法读取字段、
    /// 退化为 `format!("{:?}", &dyn Any)` 而显示 "Any { .. }"。
    fn clone_box(&self) -> Box<dyn ListItemData>;
    /// 按字段名把某个 `Vec<T>` 字段取为子列表数据项，供嵌套 Repeater 就地读取
    /// 「外层当前项」的子列表。默认 `None`（基础类型 / String / 无子列表字段的项）。
    fn get_field_items(&self, _name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
        None
    }
    /// 字段名列表（advice #33）：供 `Tab { pages: {{field}} }` 枚举逐页 header_vars。默认空。
    fn get_field_names(&self) -> Vec<String> {
        Vec::new()
    }
}

// 基础类型的 ListItemData 实现：字段名为空或 "value" 时返回自身字符串值
macro_rules! impl_list_item_for_primitive {
    ($($t:ty),*) => {
        $(
            impl ListItemData for $t {
                fn get_value(&self, field_name: &str) -> Option<String> {
                    if field_name.is_empty() || field_name == "value" {
                        Some(self.to_string())
                    } else {
                        None
                    }
                }
                fn display_value(&self) -> String { self.to_string() }
                fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
                fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.clone()) }
            }
        )*
    };
}

impl_list_item_for_primitive!(bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char);

impl ListItemData for str {
    fn get_value(&self, field_name: &str) -> Option<String> {
        if field_name.is_empty() || field_name == "value" {
            Some(self.to_string())
        } else {
            None
        }
    }
    fn display_value(&self) -> String { self.to_string() }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.to_string()) }
    fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.to_string()) }
}

impl ListItemData for String {
    fn get_value(&self, field_name: &str) -> Option<String> {
        if field_name.is_empty() || field_name == "value" {
            Some(self.clone())
        } else {
            None
        }
    }
    fn display_value(&self) -> String { self.clone() }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
    fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.clone()) }
}

/// 为实现了 get_field(&self, &str) -> Option&lt;Value&gt; 的类型提供 blanket impl
/// 覆盖 FieldAccessor derive 宏生成的 get_field 方法
pub trait FieldGettable {
    fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value>;

    /// 按字段名获取字段的类型擦除值（用于 Tree 等组件访问 children 等非基础类型字段）
    fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        let _ = name;
        None
    }

    /// 按字段名把某个 `Vec<T>` 字段取为子列表数据项，供嵌套 Repeater 读取「外层当前项」
    /// 的子列表。由 `#[derive(FieldAccessor)]` 对 `Vec<T>` 字段生成；默认 `None`。
    fn get_field_items(&self, _name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
        None
    }

    /// 本数据项的全部字段名（advice #33）：供 `Tab { pages: {{field}} }` 等声明式
    /// 数据通道逐项枚举 `get_value` 生成逐页 `header_vars`。由 `#[derive(FieldAccessor)]`
    /// 生成；默认空。
    fn get_field_names(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<T> ListItemData for T
where
    T: FieldGettable + Send + Sync + Clone + 'static,
{
    fn get_value(&self, field_name: &str) -> Option<String> {
        self.get_field_value(field_name).map(|v: huiyu_gui_common::Value| v.to_string())
    }
    fn display_value(&self) -> String {
        self.get_field_value("value")
            .or_else(|| self.get_field_value(""))
            .map(|v: huiyu_gui_common::Value| v.to_string())
            .unwrap_or_default()
    }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
    fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.clone()) }
    // 转发到 `FieldGettable::get_field_items`（完全限定以避开与 `ListItemData` 同名方法的歧义）。
    fn get_field_items(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
        FieldGettable::get_field_items(self, name)
    }
    // advice #33：转发字段名集，供 Tab 声明式页集合枚举逐页 header_vars。
    fn get_field_names(&self) -> Vec<String> {
        <T as FieldGettable>::get_field_names(self)
    }
}

/// `demo-when-empty` 打开时兜底画出的演示行数（改造前这是**无条件**行为）。
/// 只在这条显式开关下生效，见 [`List::demo_when_empty`]。
const DEMO_EMPTY_ROWS: usize = 5;

/// 选择模式枚举
/// 定义列表的选择行为模式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionMode {
    /// 不可选择
    None,
    /// 单选模式
    Single,
    /// 多选模式
    Multiple,
}

/// 列表控件结构体
/// 支持数据绑定、模板化渲染、滚动和选择的复杂列表组件
pub struct List {
    /// DSL 字符串 id：供 `WidgetFactory::with_list_by_id` 命令式定位（如按索引高亮选中项）。
    pub id: String,
    /// 列表的x坐标位置
    pub x: f32,
    /// 列表的y坐标位置
    pub y: f32,
    /// 列表的宽度
    pub width: f32,
    /// 列表的高度
    pub height: f32,

    /// 列表项总数
    pub item_count: usize,
    /// 每个列表项的高度
    pub item_height: f32,
    /// 行间距（DSL `row-gap`，px）：相邻两行之间额外留出的垂直空白，默认 0。
    ///
    /// 只加宽行与行之间的**缝隙**，行本身的高度不变：行背景、行内容、行分隔线仍按
    /// `row_height` 绘制，缝隙露出 List 底色；末行之后不再补 gap。
    /// 因此内容总高 = 行数 × (行高 + gap) - gap，行步进（pitch）= 行高 + gap，
    /// 渲染 / 命中 / 悬停 / 行拖拽全部按 pitch 推进。
    pub row_gap: f32,
    /// 列表项的布局模板（可选）
    item_layout_template: Option<Component>,

    /// 绑定的数据项，支持基础类型、String、impl FieldGettable
    data: Vec<Box<dyn ListItemData>>,

    /// 选择模式
    pub selection_mode: SelectionMode,
    /// 当前选中项的索引（可选）。
    ///
    /// **口径（写死，Roadmap 判据 3 的前半）**：这里存的是**源数据下标**，不是屏幕行号。
    /// 排序 / 过滤代理生效时，同一条数据的视图行号会变，而选中必须跟着数据走 —— 若按视图行号存，
    /// 点一下列头重排就会让高亮跳到「原来那个位置上的另一条数据」上。渲染侧比较时经
    /// [`RowProxy::view_to_source`] 折算（见 `render` 内的 `is_selected`），对外 API
    /// [`List::get_selected_index`] / [`List::set_selected_index`] 与 @click 回调也一律报源下标。
    ///
    /// 与之相对，[`List::hovered_index`] 按**视图行号**存：它是鼠标位置的投影而非数据身份，
    /// 代理参数一变就作废（见 [`List::on_proxy_params_changed`]）。
    selected_index: Option<usize>,

    /// 垂直滚动偏移量
    pub scroll_offset: f32,
    /// 列表是否获得焦点
    pub is_focused: bool,
    /// 当前悬停的项索引（可选）。按**视图行号**编址（鼠标位置的投影），与按源下标编址的
    /// [`List::selected_index`] 刻意不同，理由见该字段的口径注释。
    hovered_index: Option<usize>,

    // 滚动条拖动状态
    /// 是否正在拖拽滚动条
    is_dragging_scrollbar: bool,
    /// 拖拽开始时的鼠标y坐标
    scrollbar_drag_start_y: f32,
    /// 拖拽开始时的滚动偏移量
    scrollbar_drag_start_offset: f32,

    /// 抬起提交用的「待选中」暂存：按下命中某项时记录 `(索引, 按下点 cx, 按下点 cy)`，
    /// **不在按下时刻就改选中/派发 @click**。真正的选中 + @click 延迟到抬起后的
    /// `MouseClickEvent` 才提交（见 `WidgetRegistry::commit_pending_list_clicks`）。
    /// 触屏「按下即拖动滚动」不会产生 `MouseClickEvent`（Android backend 仅在总位移
    /// 小于轻点阈值时才发）→ 不提交，滚动不再误触点击；桌面按下即发 `MouseClickEvent`
    /// 提交时机与旧的「按下即选中」等效，行为不变。cx/cy 用按下时坐标系（独立 List 为
    /// 窗口坐标、嵌套 ScrollView 为内容坐标）保存，供提交时行模板子件 @click 命中复用。
    pending_press: Option<(usize, f32, f32)>,

    /// 纵向滚动动画状态（渐进曲线 + 惯性），与 ScrollView 共用 ScrollAnim 状态机语义。
    /// 由帧驱动 `advance_scroll_anim` 逐帧推进；`Cell` 承载以兼容 `&self` 探测与
    /// `&mut self` 推进两条访问路径（List 无横向滚动，仅单轴）。
    y_anim: Cell<ScrollAnim>,
    /// 渐进曲线开关（默认开）：滚轮/触屏合成滚轮逐格补间追及目标。
    /// 关闭时回到旧的即时落位语义。由 DSL `scroll-easing="off"` 关闭。
    pub smooth_enabled: bool,
    /// 惯性(momentum)开关（默认开）：连续滚动后按末速度指数衰减滑行。
    /// 由 DSL `scroll-inertia="off"` 关闭。
    pub inertia_enabled: bool,

    /// 背景颜色（可选）
    pub background_color: Option<ColorStyle>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持颜色字符串解析）
    pub border_color: Option<String>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 悬停状态下列表项的背景颜色（可选）
    pub hover_bg_color: Option<String>,
    /// 点击锁定（选中）状态下列表项的背景颜色（可选，来自 `:clicked`）；
    /// 未配置时选中色回退到主题的 `list_item_bg_selected`。
    pub clicked_bg_color: Option<String>,
    /// 外框显式开关（DSL `border: false` / `border: true`）。`None` 时沿用旧口径——List 一直
    /// 默认带一圈主题色边框，故不随 Table「默认不画」的口径改，避免既有界面掉框。
    /// 只影响外框本身：关掉外框不波及行分隔线。
    pub show_border: Option<bool>,
    /// 是否绘制行分隔线（相邻列表项之间的横线）。`None`=未写 DSL。
    ///
    /// List 旧行为没有行线，故**未写任何行线属性时保持不画**（零回归）；显式写
    /// `row-line: true`，或写了 `row-line-width` / `row-line-color` 任一，即构成画线意图。
    pub show_row_line: Option<bool>,
    /// 行分隔线宽度（px）；`None` 时默认 1。
    pub row_line_width: Option<f32>,
    /// 行分隔线颜色（CSS 颜色串，支持渐变）；`None` 时回退 `border-color` → 主题 `border_color`。
    pub row_line_color: Option<String>,
    /// 模板 `Image` 子件的图标位图缓存：路径 → 已解码 RGBA。
    /// 列表项每次重绘都会走模板渲染，若无缓存则每帧每行重复解码图片（严重卡顿）。
    /// 用 `RefCell` 承载内部可变性：`Box<dyn Widget>` 仅需 `Send`（无需 `Sync`），
    /// 与 `Image` 组件自身的 `scaled_cache` 同理。
    icon_cache: RefCell<HashMap<String, Arc<crate::common::asset_image::DecodedRgba>>>,

    /// 行标签文本省略号方向：`start`/`middle`/`end`；空串=不截断（行标签按原宽绘制）。
    /// 与 Label/Button/Tab/Table 同口径，统一走 `text_overflow::wrap_and_elide`。
    pub elide: String,
    /// 行标签最大行数：行标签为单行文本，此项与其余文本件统一存在；`>0` 时按宽度截断。
    pub max_lines: usize,
    /// 空态提示文案（DSL `empty-text: "暂无数据"`）：默认空串 = 空数据时什么都不画。
    ///
    /// 只在**行数为 0** 时生效，画一行居中占位色文字。
    /// 有了它，业务不再需要往列表里灌一行假数据来顶空态。
    pub empty_text: String,
    /// 空数据时是否兜底画 `DEMO_EMPTY_ROWS` 行模板内容（DSL `demo-when-empty: true`）。
    ///
    /// 改造前这是无条件行为：无数据 + 有行模板 ⇒ 画 5 行，而 `resolve_template` 在
    /// `data` 为空时整段跳过字段插值 ⇒ 屏幕上画的是模板字面量 `$info　$time` 本身
    /// 文档示例里这种预览有用，真机数据驱动下等于把模板源码给用户看。
    /// 现在默认关（空数据画 0 行，与 Table / Tree 的空态口径一致），需要预览才显式打开。
    pub demo_when_empty: bool,

    // ==========  排序 / 过滤代理 ==========

    /// 排序键字段名（DSL `sort-by: "name"`）：空串 = 不排序。取不到该字段时回落 `display_value()`
    /// （与模板 `$field` 插值同一条查找口径，避免「过滤能匹配上、排序却不生效」的分裂体验）。
    pub sort_by: String,
    /// 排序方向（DSL `sort-order: "desc"`）：词表走基座 [`SortOrder::from_text`]，不可识别回落升序。
    pub sort_order: SortOrder,
    /// 过滤目标字段名（DSL `filter-by: "info"`）：空串 = 按 `display_value()` 匹配。
    pub filter_by: String,
    /// 过滤关键词（DSL `filter-text: {{kw}}`，通常绑定）：空串 = **不过滤**（清空搜索框不能白屏）。
    pub filter_text: String,
    /// 视图行号 → 源数据下标的映射表（[`RowProxy`]）。未写上述任一属性时即 `identity`
    /// ⇒ [`List::effective_row_count`] 与全部取值口原样透传，一行额外代码都不多跑（零回归的前提）。
    proxy: RowProxy,
}

impl List {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            x, y, width, height,
            item_count: 0,
            item_height: 50.0,
            row_gap: 0.0,
            item_layout_template: None,
            data: Vec::new(),
            selection_mode: SelectionMode::Single,
            selected_index: None,
            scroll_offset: 0.0,
            is_focused: false,
            hovered_index: None,
            is_dragging_scrollbar: false,
            scrollbar_drag_start_y: 0.0,
            scrollbar_drag_start_offset: 0.0,
            pending_press: None,
            y_anim: Cell::new(ScrollAnim::idle()),
            smooth_enabled: true,
            inertia_enabled: true,
            background_color: None,
            border_width: None,
            border_color: None,
            border_radius: 0.0,
            hover_bg_color: None,
            clicked_bg_color: None,
            show_border: None,
            show_row_line: None,
            row_line_width: None,
            row_line_color: None,
            icon_cache: RefCell::new(HashMap::new()),
            elide: String::new(),
            max_lines: 0,
            empty_text: String::new(),
            demo_when_empty: false,
            sort_by: String::new(),
            sort_order: SortOrder::Ascending,
            filter_by: String::new(),
            filter_text: String::new(),
            proxy: RowProxy::identity(0),
        }
    }

    /// 设置 List 数据，支持 Vec<基础类型/String/impl FieldGettable>
    /// 基础类型和 String 通过 value 字段访问，FieldGettable 通过字段名访问
    pub fn set_data<T: ListItemData + 'static>(&mut self, items: Vec<T>) {
        let old_len = self.item_count;
        self.item_count = items.len();
        self.data = items.into_iter().map(|item| Box::new(item) as Box<dyn ListItemData>).collect();
        self.sync_row_state_after_reload(old_len);
    }

    /// 清空数据
    pub fn clear_data(&mut self) {
        let old_len = self.item_count;
        self.item_count = 0;
        self.data.clear();
        self.sync_row_state_after_reload(old_len);
    }

    /// 直接设置已装箱的数据（用于 set_list_data_any 内部调用）
    pub fn set_data_boxed(&mut self, items: Vec<Box<dyn ListItemData>>) {
        let old_len = self.item_count;
        self.item_count = items.len();
        self.data = items;
        self.sync_row_state_after_reload(old_len);
    }

    /// 数据换源后同步行级状态（选中 / 悬停 / 待提交 / 滚动位置）。
    ///
    /// 行级状态里的索引只对旧数据集有意义：行数一变，同一个索引就指向了另一项，
    /// 旧实现原样保留 `selected_index`，表现为「切数据/切分类后高亮串到别的行」。
    /// 故行数变化时选中与悬停一并作废；行数不变视为原地刷新，保留高亮但防越界。
    fn sync_row_state_after_reload(&mut self, old_len: usize) {
        // 数据换源后旧映射表已按上一个数据集编址（排序键与过滤判据都取自 data），必须重建。
        // 这里只重建表、不额外清选中：`selected_index` 按源下标存，行数变化时下面的分支照常作废它。
        self.rebuild_proxy();
        let new_len = self.item_count;
        if new_len != old_len {
            self.selected_index = None;
            self.hovered_index = None;
            // 待提交记录的是旧序的行索引，换源后提交会落到错误的行（选中串行的又一条路径）。
            // 行数不变时不丢弃：同值数据重放期间抬起仍应照常提交本次点击。
            self.pending_press = None;
        } else {
            if self.selected_index.is_some_and(|i| i >= new_len) {
                self.selected_index = None;
            }
            if self.hovered_index.is_some_and(|i| i >= new_len) {
                self.hovered_index = None;
            }
        }
        // 数据变少后旧偏移可能越过新内容底部：既露出空白，也让命中行整体错位。
        let max = self.get_max_scroll_offset();
        if self.scroll_offset > max {
            self.restore_scroll_offset(max);
        }
    }

    ///  把第 `from` 行移到扁平插入位 `insert`（**移除前**语义，即「插在第几行之前」）之间，
    /// 返回移动后的新行索引。
    ///
    /// 行数不变，故 `item_count` 无需改动；选中与悬停索引按同一移动映射位移，使高亮跟手；
    /// 抬起待提交的 `pending_press` 记录的是按下时的行索引，换序后即失效，直接清空以免拖拽后误提交旧行的 @click。
    /// 越界或位置未变（含拖回原位）返回 `None`，数据不动。
    pub fn reorder_row(&mut self, from: usize, insert: usize) -> Option<usize> {
        // 代理生效时**不接管换序**（与 Tree 的 `dnd_auto_drop` 在过滤态直接 Ignored 同口径）：
        // 入参是视图行号，而下面 remove/insert 动的是 data 的源下标，两者已不同源；
        // 且排序开启时行序本就由 `sort-by` 决定，拖出来的次序下一帧就被排序覆盖——
        // 与其返回一个必然被冲掉的结果，不如明确不响应（交回应用侧 @drop 自行处理）。
        if !self.proxy.is_identity() {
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
        self.selected_index = self.selected_index.map(|i| dnd_mapped_index(i, from, to));
        self.hovered_index = self.hovered_index.map(|i| dnd_mapped_index(i, from, to));
        self.pending_press = None;
        Some(to)
    }

    // 三个属性读取器统一委托 layout_util：单位换算/权重/填充口径与其它自绘容器
    // 同源，避免各处各写一份实现后悄悄漂移。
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
    /// 行模板 `v-align` > 行模板简写 > `default_align`」，取值与算式走主引擎同一出口
    /// （[`layout_util::v_shift`]）——此前只读逐轴 `v-align`，行模板上写
    /// `gravity: center` 属「写了不响」。
    /// 绘制与命中（`get_clicked_child`）必须共用本方法，否则小高度子件（如 28px 按钮落在
    /// 40px 行内）会「画在中间、点在上边」。无任何声明时保持旧行为：
    /// 叶子组件贴顶、嵌套布局行内居中。
    fn child_y_in_row(
        &self,
        layout: &Component,
        child: &Component,
        top: f32,
        area_height: f32,
        child_height: f32,
        default_align: &str,
    ) -> f32 {
        top + layout_util::v_shift(child, layout, default_align, area_height, child_height)
    }

    pub fn set_item_layout_template(&mut self, template: Component) {
        // 行高必须与绘制几何一致：render 用模板自身的 height 属性（如 ListItemLayout 内层
        // HLayout height:44px）作为行高，而 get_clicked_item_index / 滞轮 / 滚动条范围计算
        // 均用 self.item_height。若两者不一致（默认 item_height=50 vs 模板 44），点击索引
        // 会被压缩，表现为“点下面的、上面的选中”（串一个身位）。这里把 item_height 同步为
        // 模板实际高度，使所有基于 item_height 的计算与 render 对齐。模板未显式高度时保留原值。
        let resolved = self
            .get_attr_px(&template, "height")
            .or_else(|| template.children.first().and_then(|c| self.get_attr_px(c, "height")));
        if let Some(h) = resolved {
            self.item_height = h;
        }
        self.item_layout_template = Some(template);
    }

    pub fn set_item_count(&mut self, count: usize) {
        // 绑定重放会按同值反复下发：行数没变就不触碰行级状态，避免把按键/按下中途的交互清掉。
        if count == self.item_count {
            return;
        }
        self.item_count = count;
        // 行数变了要按新长度重编映射表（旧表可能留着越界源下标），但不走 on_proxy_params_changed：
        // 那是「用户改了排序/过滤参数」的善后，会清悬停与待提交，而换行数下面已各自处理。
        self.rebuild_proxy();
        // 行数收缩后旧索引已越界：立即作废，否则行数再次增长时旧高亮会「复活」到新数据的同号行；
        // 行数变化同样令按下时记录的行索引不可信。
        if self.selected_index.is_some_and(|i| i >= count) {
            self.selected_index = None;
        }
        if self.hovered_index.is_some_and(|i| i >= count) {
            self.hovered_index = None;
        }
        self.pending_press = None;
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    // ==========  排序 / 过滤代理的接线 ==========

    /// 视图行号 → 源数据下标（**全部取值口的唯一折算点**）。恒等档即「行号 == 下标」，
    /// 由 [`RowProxy::view_to_source`] 一并判掉，此处不必特判。
    ///
    /// 返 `None` = 「这一行在视图里不存在」（被过滤掉的源行没有视图行号，越界的旧行号同理）。
    /// 这里**禁止**写成 `unwrap_or(view)` 透传：那会让「筛剩 3 行」的列表照样答得出第 4 行的
    /// 数据（源表同号那行漏进视图），表现为幽灵行——点得着、@click 也发，但屏幕上没有它。
    #[inline]
    fn source_index(&self, view: usize) -> Option<usize> {
        self.proxy.view_to_source(view)
    }

    /// 源数据下标 → 视图行号（被滤掉的行返 `None`）。供命令式定位与金标对账使用。
    #[inline]
    pub fn view_index_of(&self, source: usize) -> Option<usize> {
        self.proxy.source_to_view(source)
    }

    /// 排序键：`sort-by` 指定的字段值；取不到该字段（非 `FieldGettable` 数据、字段名写错）
    /// 回落 `display_value()` —— 与模板 `$field` / `{{field}}` 插值同一条查找口径，
    /// 避免出现「过滤能匹配上、排序却整列不动」的分裂体验。
    fn sort_key(&self, source: usize) -> String {
        let Some(item) = self.data.get(source) else { return String::new() };
        let field = self.sort_by.trim();
        if field.is_empty() {
            return item.display_value();
        }
        item.get_value(field).unwrap_or_else(|| item.display_value())
    }

    /// 过滤判据：大小写不敏感的「包含」，词法走基座 [`text_contains_ignore_case`] 唯一出口
    /// （空关键词恒真 ⇒ 调用方须先用 `filtering` 判过，这里不重复该语义）。
    fn matches_filter(&self, source: usize) -> bool {
        let Some(item) = self.data.get(source) else { return false };
        let field = self.filter_by.trim();
        let hay = if field.is_empty() {
            item.display_value()
        } else {
            item.get_value(field).unwrap_or_else(|| item.display_value())
        };
        text_contains_ignore_case(&hay, self.filter_text.trim())
    }

    /// 重建映射表。次序**定死为先排序、后过滤**：过滤的语义是「从排好的视图里挑出
    /// 要看的」，反过来会让命中项在结果里重新乱序，用户看到的就是「搜一下顺序又变了」。
    ///
    /// 三项参数都不写 ⇒ 传空表给 [`RowProxy::from_order`]，它回落 `identity` 档且**不分配**
    /// `Vec<usize>` ⇒ 既有列表（未用本特性）一行额外代码都不多跑，这是零回归的前提。
    fn rebuild_proxy(&mut self) {
        let count = self.item_count;
        let sorting = !self.sort_by.trim().is_empty();
        let filtering = !self.filter_text.trim().is_empty();
        let order = if !sorting && !filtering {
            Vec::new()
        } else {
            let sorted = if sorting {
                sort_order_by_key(count, self.sort_order == SortOrder::Descending, |i| self.sort_key(i))
            } else {
                Vec::new()
            };
            if filtering {
                if sorting {
                    // keep 收集的是**排序后视图位**（不是源下标），交给 compose_orders 组合成视图→源表。
                    let keep: Vec<usize> = sorted
                        .iter()
                        .enumerate()
                        .filter(|(_, source)| self.matches_filter(**source))
                        .map(|(pos, _)| pos)
                        .collect();
                    compose_orders(&sorted, &keep)
                } else {
                    // 只过滤不排序：过滤腿本身就是「源下标的递增子序列」，不必再绕恒等排列。
                    filter_order_by_predicate(count, |i| self.matches_filter(i))
                }
            } else {
                sorted
            }
        };
        self.proxy = RowProxy::from_order(order, count);
    }

    /// 代理参数变化后的统一善后：重建表 → 清掉按**视图行号**编址的瞬时态 → 按新内容高钳制滚动。
    ///
    /// `selected_index` **不在清理之列**：判据 3 的口径在本批写死为「选中按源数据下标存」
    /// （见 [`List::selected_index`]），换序 / 过滤后它仍指向同一条数据；而 `hovered_index`
    /// 与 `pending_press` 是鼠标位置的投影，行号一变就指向另一条数据，必须作废，
    /// 否则表现为「排序后原位置那行还留着悬停色」。
    fn on_proxy_params_changed(&mut self) {
        self.rebuild_proxy();
        self.hovered_index = None;
        self.pending_press = None;
        let max = self.get_max_scroll_offset();
        if self.scroll_offset > max {
            self.restore_scroll_offset(max);
        }
    }

    /// 设置排序（DSL `sort-by` / `sort-order`）。空 `field` = 取消排序。
    /// 同值重放直接早退：绑定每帧都会重新下发，无条件重建会把悬停态与滚动位置一并清掉。
    pub fn set_sort(&mut self, field: &str, order: &str) {
        let parsed = SortOrder::from_text(order);
        if self.sort_by == field && self.sort_order == parsed {
            return;
        }
        self.sort_by = field.to_string();
        self.sort_order = parsed;
        self.on_proxy_params_changed();
    }

    /// 设置过滤（DSL `filter-by` / `filter-text`）。空 `text` = 取消过滤（回到全量，不是白屏）。
    pub fn set_filter(&mut self, field: &str, text: &str) {
        if self.filter_by == field && self.filter_text == text {
            return;
        }
        self.filter_by = field.to_string();
        self.filter_text = text.to_string();
        self.on_proxy_params_changed();
    }

    /// 命令式设置当前选中项（供 `with_list_by_id` 通道调用，如总览页跳转后同步高亮左侧菜单）。
    /// `index` 是**源数据下标**（与 [`List::get_selected_index`] 对称， 口径）：代理生效时
    /// 它会自动落到该项当前所在的那一行上。越界时忽略，避免渲染/命中错位。
    pub fn set_selected_index(&mut self, index: usize) {
        if index < self.item_count {
            self.selected_index = Some(index);
        }
    }

    /// 解析模板文本中的变量插值（**解析顺序**是 §64 的语义核心）：
    /// - `$index` / `{{index}}` → 当前项索引（先于一切，预览行也认）
    /// - `{{field_name}}` / `$field_name` → 数据项的**真实字段值**（优先，同名 `name` 字段从此可见）
    /// - `$name` / `{{name}}` → 数据项显示值（`display_value()`）——**仅在数据项没有 `name` 字段时**
    ///   作兜底；`Vec<String>` / 基础类型数据仍走这条旧语义，带 `name` 字段的行结构体则命中上一档。
    ///   ⚠ `Tree` 的 `$name` 是节点标签、`Table` 单元格又是另一套口径，四类行模板语义不同，见
    ///   `documents/zh/list.md`。
    fn resolve_template(&self, text: &str, index: usize) -> String {
        // 行模板里写 `{{...}}` 时告警一次（不改写文本，保持兼容），引导改用 `$field`/`$row.field`。
        warn_braces_in_row_template(&self.id, text);
        let mut result = text.to_string();
        // 替换索引变量。口径（写死）：`$index` 说的是「屏幕第几行」⇒ 保留**视图行号**，
        // 过滤后序号仍从 1 连排；报源下标会画出 1、3、7 这种跳号，正是表格类界面最容易被
        // 当成 bug 的观感。而 @click 回调与 `selected_index` 报的是**源下标**（见字段注释）。
        result = result.replace("$index", &index.to_string());
        result = result.replace("{{index}}", &index.to_string());
        // 取数据前先折成源下标（恒等档由映射表一并判越界，逐位等价）。折不出 ⇒ 这一行在视图里
        // 没有对应数据（空数据的 demo 预览行、被过滤掉的旧行号）⇒ 只留 `$index`，字段插值整段跳过。
        let Some(source) = self.source_index(index) else { return result };
        // 逐字段解析先行（`{{field}}` / `$field`），让**真实同名字段**优先于保留 token。
        //
        // 背景（advice §64）：此前 `$name` / `{{name}}` 在逐字段解析**之前**就被换成
        // `display_value()`，行结构体恰好带 `name` 字段时永远取不到自己（blanket impl 的
        // `display_value()` 兜底空串），且全程静默——病例管理「收藏夹」列表整列空白即此。
        // 顺序调整对 `Vec<String>` / 基础类型数据逐位等价：`String` 没有 `name` 字段
        // ⇒ 逐字段解析不命中、保留原文，下面的显示值兜底照旧接管（旧语义零回归）。
        if !self.data.is_empty() {
            result = Self::resolve_field_vars(&result, source, &self.data);
            result = Self::resolve_dollar_fields(&result, source, &self.data);
        }
        // 显示值兜底：仅当数据项**确实没有** `name` 字段时才把 `$name` / `{{name}}` 换成
        // `display_value()`。有同名字段时逐字段解析已经接管，不再让保留 token 截胡（advice §64）。
        if let Some(item) = self.data.get(source)
            && item.get_value("name").is_none() {
                let display = item.display_value();
                if display.is_empty() {
                    Self::warn_shadowed_name_token(&self.id, text);
                }
                result = result.replace("$name", &display);
                result = result.replace("{{name}}", &display);
            }
        result
    }

    /// `$name` / `{{name}}` 画出来必是空串时的一次性告警（advice §64 建议 2）。
    ///
    /// 触发面收窄到「模板用了保留 token + 数据项无 `name` 字段 + `display_value()` 为空」——
    /// 正是「屏上什么都没有、日志里也没有」的那种静默。按 `列表 id + 模板` 去重，勿逐帧刷。
    fn warn_shadowed_name_token(list_id: &str, template: &str) {
        if !template.contains("$name") && !template.contains("{{name}}") {
            return;
        }
        use std::collections::HashSet;
        use std::sync::{Mutex, OnceLock};
        static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
        let key = format!("{list_id}\u{1}{template}");
        let seen = WARNED.get_or_init(|| Mutex::new(HashSet::new()));
        let mut guard = match seen.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if guard.insert(key) {
            tracing::warn!(
                "List `{}`: `$name`/`{{{{name}}}}` resolved to an empty display value — \
                 the row type has no `name` field and no `value`/default field; \
                 rename the token to a real field (e.g. `$folder_name`) or add a `value` field",
                if list_id.is_empty() { "<unnamed>" } else { list_id }
            );
        }
    }

    /// 把模板中的 `$字段名`（及等价的 `$row.字段名`）标记替换为数据项对应字段值（仅当字段存在时）。
    ///
    /// `pub(crate)`：GridView 的单元委托走同一套插值，两份 `$字段` 解析迟早分叉。
    /// 背景：`{{field}}` 双花括号在烤入期会被视图级属性绑定消费（模板内字段名往往
    /// 不是视图模型字段，会被替换成空），行模板只剩 `$name`/`$index` 可用。本方法补齐
    /// `$field` / `$row.field` 形态的逐字段插值；字段查找失败（get_value 返 None）时保留原文，
    /// 不影响 `$100`、`$price` 等非字段字面文本。扫描器本体在
    /// [`resolve_dollar_fields_with`]（List/Table 共用）。
    pub(crate) fn resolve_dollar_fields(text: &str, index: usize, data: &[Box<dyn ListItemData>]) -> String {
        let Some(item) = data.get(index) else {
            return text.to_string();
        };
        resolve_dollar_fields_with(text, |name| item.get_value(name))
    }

    /// 手动解析 {{field_name}} 模式并替换为数据值
    /// （`pub(crate)` 的理由同 [`List::resolve_dollar_fields`]）。
    pub(crate) fn resolve_field_vars(text: &str, index: usize, data: &[Box<dyn ListItemData>]) -> String {
        let mut result = String::with_capacity(text.len());
        let mut chars = text.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '{' && chars.peek() == Some(&'{') {
                // 开始匹配 {{...}}
                chars.next(); // consume second '{'
                let mut field_name = String::new();
                let mut found_end = false;
                while let Some(c) = chars.next() {
                    if c == '}' && chars.peek() == Some(&'}') {
                        chars.next(); // consume second '}'
                        found_end = true;
                        break;
                    }
                    field_name.push(c);
                }
                if found_end && !field_name.is_empty() {
                    if let Some(item) = data.get(index)
                        && let Some(value) = item.get_value(&field_name) {
                            result.push_str(&value);
                            continue;
                        }
                    // 未找到数据，保留原始文本
                    result.push_str("{{");
                    result.push_str(&field_name);
                    result.push('}');
                    result.push('}');
                } else {
                    result.push('{');
                    result.push('{');
                    result.push_str(&field_name);
                }
            } else {
                result.push(c);
            }
        }
        result
    }

    /// 估算子组件占用的水平宽度（用于 `calc_hlayout_child_positions` 的固定宽档）。
    /// 优先显式像素宽度；否则对 `wrap_content`/未指定者按内容粗估：
    /// - `Label`/`Text`：字符数 × font-size × 0.6，再补 20px 左右内边距；
    /// - 嵌套 `HLayout`/`BoxLayout`：子件宽度之和 + 自身 padding + 间距 space；
    /// - 其余默认 80px。
    ///   注意：带 weight / match_parent 的子件不走此估算（由剩余宽度分配）。
    fn estimate_child_width(&self, child: &Component, index: usize) -> f32 {
        if let Some(w) = self.get_attr_px(child, "width") {
            return w;
        }
        match child.tag.as_str() {
            "Label" | "Text" => {
                let raw = child
                    .attributes
                    .get("text")
                    .and_then(|v| match v {
                        AttrValue::String(s) | AttrValue::Interpolation(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                // 解析模板变量得到实际文本，按真实长度估算宽度（中文按字宽 ~1.0 补偿）。
                let resolved = self.resolve_template(&raw, index);
                let chars = resolved.chars().count() as f32;
                let cjk = resolved.chars().filter(|c| *c as u32 > 0x2e80).count() as f32;
                let font_size = self.get_attr_px(child, "font-size").unwrap_or(14.0);
                let text_w = (chars - cjk) * font_size * 0.6 + cjk * font_size * 1.0;
                text_w + 20.0
            }
            "HLayout" | "BoxLayout" | "VLayout" => {
                let space = layout_util::attr_px(child, "space").unwrap_or(0.0);
                let (pl, _pt, pr, _pb) = layout_util::padding(child);
                // hidden 子件不占位也不占 gap；间距只按 n-1 个 gap 计（此前每个子件后
                // 都补一段 space，估算宽度比实际宽出正好一个 space）。
                let grandchildren = layout_util::visible_children(child);
                let mut w = pl + pr;
                for gc in &grandchildren {
                    if self.is_match_parent(gc, "width") || self.get_attr_weight(gc, "weight").is_some() {
                        continue;
                    }
                    w += self.estimate_child_width(gc, index);
                }
                (w + layout_util::gap_total(space, grandchildren.len())).max(24.0)
            }
            _ => 80.0,
        }
    }

    /// 计算HLayout中每个子组件的水平位置和宽度
    fn calc_hlayout_child_positions<'a>(&self, layout: &'a Component, _item_y: f32, _item_height: f32, index: usize) -> Vec<(f32, f32, &'a Component)> {
        // (x, width, component)
        let mut positions = Vec::new();
        let total_width = self.width;
        // 与其它自绘容器同口径：`padding-*` 收缩可用宽，`space` 只在相邻可见子件之间插入。
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let (padding_left, _padding_top, padding_right, _padding_bottom) = layout_util::padding(layout);
        let inner_start = padding_left;
        let mut match_parent_count = 0usize;
        let mut total_weight = 0.0f32;

        // hidden 子件不参与水平流（不占位、不占 gap）。
        let children = layout_util::visible_children(layout);
        // 第一遍：统计固定宽度(含估算)、match_parent数量和weight总和。
        // 间距按「可见子件共 n-1 个 gap」一次预留，不能只在固定宽子件后面累加：
        // 漏算弹性子件两侧的 gap 会把那几段间距当成弹性空间分配出去，行内容比 List 宽
        // 出一截，行末按钮右端被自身裁剪切掉（list_tree.ui 行末按钮实测少 8px）。
        let gap_total = layout_util::gap_total(space, children.len());
        let mut fixed_total = 0.0f32;
        for child in &children {
            if self.is_match_parent(child, "width") {
                match_parent_count += 1;
            } else if let Some(_weight) = self.get_attr_weight(child, "weight") {
                total_weight += _weight;
            } else {
                fixed_total += self.estimate_child_width(child, index);
            }
        }

        // match_parent / weight 的子组件平分剩余宽度
        let remaining_width =
            (total_width - inner_start - fixed_total - gap_total - padding_right).max(0.0);
        let match_parent_width = if match_parent_count > 0 {
            remaining_width / match_parent_count as f32
        } else {
            0.0
        };

        // `justify-content`：只有「剩余宽度没人分」时才算主轴余量——有 match_parent
        // 子件时它已被上面平分掉，再当余量分布等于把同一段空间算两次（主引擎那边对应
        // 「与 weight 互斥」的同一条边界）。`start`／未声明 ⇒ (0, 0)，既有行模板逐位不变。
        let main_slack = if match_parent_count > 0 { 0.0 } else { remaining_width };
        let (lead, extra_gap) =
            layout_util::justify(layout, main_slack, children.len(), total_weight > 0.0);

        // 第二遍：计算每个子组件的位置
        let mut x_offset = inner_start + lead;
        for (placed, child) in children.iter().enumerate() {
            let w = if self.is_match_parent(child, "width") {
                match_parent_width
            } else if let Some(weight) = self.get_attr_weight(child, "weight") {
                if total_weight > 0.0 { remaining_width * weight / total_weight } else { 0.0 }
            } else {
                self.estimate_child_width(child, index)
            };

            // 相邻子件之间插入 space（首个不插，与预留的 n-1 个 gap 对齐）；
            // `justify-content` 追加的那段余量与 space 同处累加，第 k 件即 lead + gap×k。
            if placed > 0 {
                x_offset += space + extra_gap;
            }
            positions.push((self.x + x_offset, w, *child));
            x_offset += w;
        }
        positions
    }


    fn render_hlayout_item(&self, render: &mut dyn Render, layout: &Component, item_y: f32, index: usize) {
        let item_height = self.get_attr_px(layout, "height").unwrap_or(self.item_height);

        // 渲染HLayout背景
        let bg_color = layout.attributes.get("background-color")
            .or(layout.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));

        if let Some(color) = bg_color {
            let rect = Rectangle::new(self.x as i32, item_y as i32, self.width as i32, item_height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        // 计算子组件位置并渲染
        let child_positions = self.calc_hlayout_child_positions(layout, item_y, item_height, index);
        for (child_x, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_height)
            };

            let tag = child.tag.as_str();
            // 行内交叉轴对齐：子件 v-align 优先，行模板 v-align 兜底；两者都未声明时
            // 叶子贴顶、嵌套布局居中，保持既有渲染结果不变。
            let default_align = if matches!(tag, "HLayout" | "BoxLayout" | "VLayout") { "center" } else { "top" };
            let child_y = self.child_y_in_row(layout, child, item_y, item_height, child_height, default_align);
            match tag {
                "Label" | "Text" => {
                    self.render_label_at(RenderLabelAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index });
                }
                "Image" => {
                    self.render_image_at(RenderImageAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index });
                }
                "Button" => {
                    let is_hovered = self.hovered_index == Some(index);
                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: child_x, y: child_y, width: child_width, height: child_height, index, is_hovered });
                }
                "HLayout" | "BoxLayout" | "VLayout" => {
                    // 嵌套子布局（如类型芯片）：按上面的对齐结果定位后递归渲染。
                    self.render_nested_hlayout(RenderNestedHlayoutArgs { render, layout: child, x: child_x, y: child_y, width: child_width, height: child_height, index });
                }
                _ => {}
            }
        }
    }

    /// 渲染嵌套子布局（如最近项目行的类型芯片 `HLayout { Label { text: $tag } }`）。
    /// 先画自身背景矩形，再在其内框（扣除 padding-left/right）水平排列直接子件，
    /// 子件支持 Label/Image/Button 及更深一层的 HLayout（递归）。文本插值复用 `resolve_template`。
    fn render_nested_hlayout(&self, args: RenderNestedHlayoutArgs<'_>) {
    let RenderNestedHlayoutArgs { render, layout, x, y, width, height, index } = args;
        // 背景
        let bg_color = layout
            .attributes
            .get("background-color")
            .or(layout.attributes.get("background"))
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c));
        if let Some(color) = bg_color {
            let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }

        // 子件水平排列
        let space = layout_util::attr_px(layout, "space").unwrap_or(0.0);
        let (padding_left, _pt, padding_right, _pb) = layout_util::padding(layout);
        // hidden 子件不参与水平流（不占位、不占 gap）。
        let children = layout_util::visible_children(layout);
        // 嵌套盒的主轴同样是水平方向 ⇒ `justify-content` 在此也要生效。
        // 余量口径与外层 `calc_hlayout_child_positions` 一致：有吃掉剩余宽的弹性子件
        // （`match_parent`/`weight`，即下面 `cw` 走「剩余全给它」那一档）时不再分布。
        let flex_present = children
            .iter()
            .any(|ch| self.is_match_parent(ch, "width") || self.get_attr_weight(ch, "weight").is_some());
        let nested_fixed: f32 = children
            .iter()
            .filter(|ch| !self.is_match_parent(ch, "width") && self.get_attr_weight(ch, "weight").is_none())
            .map(|ch| self.estimate_child_width(ch, index))
            .sum();
        let nested_slack = ((width - padding_left - padding_right)
            - layout_util::gap_total(space, children.len())
            - nested_fixed)
            .max(0.0);
        let (lead, extra_gap) = layout_util::justify(layout, nested_slack, children.len(), flex_present);
        let mut cx = x + padding_left + lead;
        for (placed, child) in children.iter().enumerate() {
            let cw = if self.is_match_parent(child, "width") || self.get_attr_weight(child, "weight").is_some() {
                (x + width - padding_right - cx).max(0.0)
            } else {
                self.estimate_child_width(child, index)
            };
            let ch = if self.is_match_parent(child, "height") {
                height
            } else {
                self.get_attr_px(child, "height").unwrap_or(height)
            };
            // 嵌套盒内同样遵循 v-align（子件 → 盒 → 默认居中），与行内口径一致。
            let cy = self.child_y_in_row(layout, child, y, height, ch, "center");
            match child.tag.as_str() {
                "Label" | "Text" => self.render_label_at(RenderLabelAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index }),
                "Image" => self.render_image_at(RenderImageAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index }),
                "Button" => {
                    let is_hovered = self.hovered_index == Some(index);
                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: cx, y: cy, width: cw, height: ch, index, is_hovered });
                }
                "HLayout" | "BoxLayout" | "VLayout" => {
                    self.render_nested_hlayout(RenderNestedHlayoutArgs { render, layout: child, x: cx, y: cy, width: cw, height: ch, index })
                }
                _ => {}
            }
            if placed > 0 {
                cx += space + extra_gap;
            }
            cx += cw;
        }
    }

    /// 渲染模板内的 `Image` 子件（如左侧菜单项的图标图片）。
    /// `src` 支持 `{{field}}` 插值（如 `{{icon}}` 绑定数据项的图片路径）。
    /// 位图经 `icon_cache` 缓存，避免每帧每行重复解码。按 Contain 等比缩放并在槽内居中，
    /// 四周留 6px 内边距。
    fn render_image_at(&self, args: RenderImageAtArgs<'_>) {
    let RenderImageAtArgs { render, component, x, y, width, height, index } = args;
        let raw_src = component.attributes.get("src")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let path = self.resolve_template(&raw_src, index);
        if path.is_empty() {
            return;
        }

        // 命中缓存则直接克隆 Arc 引用；否则解码一次并入缓存（失败缓存为空占位亦不重复解码——
        // 这里对失败路径不做负缓存，缺失图片通常是配置问题、行数有限，重解码代价可忽略）。
        let decoded = {
            let mut cache = self.icon_cache.borrow_mut();
            if let Some(d) = cache.get(&path) {
                Some(Arc::clone(d))
            } else {
                crate::common::asset_image::load_rgba(&path).map(|d| {
                    let arc = Arc::new(d);
                    cache.insert(path.clone(), Arc::clone(&arc));
                    arc
                })
            }
        };
        let decoded = match decoded {
            Some(d) => d,
            None => return,
        };

        // Contain 等比缩放：在扣除内边距后的子框内铺满较短边，剩余空间居中。
        let pad = 6.0f32;
        let box_w = (width - pad * 2.0).max(1.0);
        let box_h = (height - pad * 2.0).max(1.0);
        let iw = decoded.width as f32;
        let ih = decoded.height as f32;
        if iw <= 0.0 || ih <= 0.0 {
            return;
        }
        let scale = (box_w / iw).min(box_h / ih);
        let dw = iw * scale;
        let dh = ih * scale;
        let dx = x + pad + (box_w - dw) / 2.0;
        let dy = y + pad + (box_h - dh) / 2.0;
        let img = ImageData::new(Arc::clone(&decoded.data), decoded.width, decoded.height, dx, dy, dw, dh);
        render.draw_shape(Shape::Image(img));
    }

    /// 按声明的 `elide`/`max-lines` 折算行标签的显示文本。
    /// 未声明（elide 为空且 max_lines==0）时原样返回（零回归）；否则以 `avail_w` 为可用宽度、
    /// 行标签为单行、走 `text_overflow::wrap_and_elide`（与 Label 同口径）。
    fn elide_row_text(&self, render: &dyn Render, text: &str, font_size: f32, avail_w: f32) -> String {
        use crate::component::widget::text_overflow::{self, Elide};
        let mode = Elide::from_dsl(&self.elide);
        if !mode.is_active() && self.max_lines == 0 {
            return text.to_string();
        }
        text_overflow::wrap_and_elide(render, text, font_size, avail_w.max(1.0), Some(1), mode)
            .into_iter()
            .next()
            .unwrap_or_else(|| text.to_string())
    }

    fn render_label_at(&self, args: RenderLabelAtArgs<'_>) {
    let RenderLabelAtArgs { render, component, x, y, width, height, index } = args;
        let theme = crate::theme::get_theme();
        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = self.resolve_template(&raw_text, index);

        let font_size = self.get_attr_px(component, "font-size").unwrap_or(14.0);

        let color = component.attributes.get("color")
            .and_then(|v| match v {
                AttrValue::Color(c) => Some(c.clone()),
                _ => None,
            })
            .and_then(|c| crate::component::widget::widget_trait::parse_color(&c))
            .unwrap_or(theme.list_item_text_color);

        // 文字对齐取自主引擎同一出口（[`layout_util::self_h_align`]）：此前裸读
        // `h-align` 字面量，行模板里写 `gravity` 简写属「写了不响」。缺省传 `"left"`，
        // 与 `row_label_text_x` 未声明档的左内缩逐像素等值 ⇒ 既有页面零变化。
        let h_align = layout_util::self_h_align(component, "left");

        // 声明了 elide/max-lines 时按行宽统一省略行标签（未声明原样，零回归）。
        let text = self.elide_row_text(render, &text, font_size, width);
        let text_width = row_text_width(render, &text, font_size);
        let text_x = row_label_text_x(text_width, x, width, Some(h_align.as_str()));

        let text_y = y + (height - font_size) / 2.0;

        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn render_button_at(&self, args: RenderButtonAtArgs<'_>) {
    let RenderButtonAtArgs { render, component, x, y, width, height, index, is_hovered } = args;
        let theme = crate::theme::get_theme();

        let raw_text = component.attributes.get("text")
            .and_then(|v| match v {
                AttrValue::String(s) => Some(s.clone()),
                AttrValue::Interpolation(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let text = self.resolve_template(&raw_text, index);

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

        // 按钮背景
        let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 按钮文本：默认水平居中；`h-align: left/right`（或 `gravity` 简写）贴内缘。
        // 取值同样走 [`layout_util::self_h_align`]，缺省传 `"center"` 与旧「未声明即居中」档等值。
        let h_align = layout_util::self_h_align(component, "center");
        let text_width = row_text_width(render, &text, font_size);
        let text_x = row_button_text_x(text_width, x, width, Some(h_align.as_str()));
        let text_y = y + (height - font_size) / 2.0;
        let text_obj = Text::new(text_x as i32, text_y as i32, text)
            .with_font(Font::new(theme.font_family.clone(), font_size));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }

    fn draw_item_background(&self, render: &mut dyn Render, y: f32, item_h: f32, is_hovered: bool, is_selected: bool) {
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
            ColorStyle::Color(theme.list_item_bg_normal)
        };

        let radius = self.border_radius.min(self.width.min(item_h) / 2.0);
        if radius > 0.0 {
            let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
            let rect = Rectangle::new_with_radius(self.x as i32, y as i32, self.width as i32, item_h as i32, rounded_radius);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            let rect = Rectangle::new(self.x as i32, y as i32, self.width as i32, item_h as i32);
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 行线这一族是否被点名过：显式写过 `row-line` 开关，或配过该族颜色/宽度，任一即算。
    fn row_line_intent(&self) -> bool {
        self.show_row_line.is_some() || self.row_line_color.is_some() || self.row_line_width.is_some()
    }

    /// 行分隔线是否绘制：`row-line: false` 优先关闭；否则须「点名过这一族」才画。
    ///
    /// 与 Table 的差别在默认值——Table 旧行为自带行线故默认开，List 旧行为没有行线，
    /// 未写任何行线属性时保持不画，既有界面零变化。
    pub fn row_line_visible(&self) -> bool {
        self.show_row_line.unwrap_or(true) && self.row_line_intent()
    }

    /// 行分隔线的（宽度, 画笔）：专属色优先 → `border-color` → 主题 `border_color`，
    /// 与表级边框同一套回退链。
    fn row_line_attrs(&self) -> (f32, ColorStyle) {
        let paint = crate::ui::gradient_util::resolve_paint(
            self.row_line_color.as_ref().or(self.border_color.as_ref()),
            crate::theme::get_theme().border_color,
        );
        (self.row_line_width.unwrap_or(1.0).max(1.0), paint)
    }

    /// 行线开关与样式一次性解析：`None` = 不画。供行循环外算一次、逐行复用
    /// （逐行重算会每行跑一次 `resolve_paint`）。
    fn row_line_paint(&self) -> Option<(f32, ColorStyle)> {
        self.row_line_visible().then(|| self.row_line_attrs())
    }

    /// 在 `[x, x + span_w]` 内画一条横线，下缘对齐 `bottom_y`。
    fn fill_hline(render: &mut dyn Render, x: f32, span_w: f32, bottom_y: f32, w: f32, style: ColorStyle) {
        let rect = Rectangle::new(x as i32, (bottom_y - w) as i32, span_w as i32, w as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    fn draw_border(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // `border: false` 只关掉四周一圈；未写时沿用旧口径（恒画主题色边框）。
        if self.show_border == Some(false) {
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

    fn get_max_scroll_offset(&self) -> f32 {
        let total_height = self.content_height();
        if total_height > self.height {
            total_height - self.height
        } else {
            0.0
        }
    }

    pub fn scroll_by(&mut self, delta: f32) {
        // 语义：delta 正值 = 向上滚（scroll_offset 减小），与 Tree/Table 一致。
        if !self.smooth_enabled && !self.inertia_enabled {
            // 两开关均关：回到旧的即时落位语义（零回归）。
            let max_offset = self.get_max_scroll_offset();
            self.scroll_offset = (self.scroll_offset - delta).max(0.0).min(max_offset);
            return;
        }
        self.feed_scroll_input(-delta);
    }

    /// 采捕一次滚动输入（step 正值 = 向下/增大 offset），更新 Follow 动画目标与惯性速度。
    /// base 取「上一帧动画目标（仍在动）」或「当前 offset（从静止接续）」；速度按窗口采样
    /// （见 SCROLL_VEL_SAMPLE_MIN_MS，与 ScrollView::feed_scroll_input 同构），快滑高频输入下
    /// 不再被单事件碎间隔带出震荡的 fling 初速（松手瞬间滚动条“抖一下”）。
    fn feed_scroll_input(&mut self, step: f32) {
        let now = scroll_now_ms();
        let max = self.get_max_scroll_offset();
        let cur = self.scroll_offset;
        let mut a = self.y_anim.get();
        let base = if a.mode == SCROLL_MODE_FOLLOW { a.target } else { cur };
        let new_target = (base + step).clamp(0.0, max);
        // 离散滚轮格（见 SCROLL_WHEEL_NOTCH_STEP）：清惯性并重置采样窗，只靠渐进追及平滑落位。
        if step.abs() >= SCROLL_WHEEL_NOTCH_STEP {
            a.vel = 0.0;
            a.smp_from = new_target;
            a.smp_ms = now;
        } else {
            // 进入连续 Follow 时重建采样窗口；孤立单格滚轮窗口未满不产生样本，不误触发惯性。
            if a.mode != SCROLL_MODE_FOLLOW {
                a.smp_from = base;
                a.smp_ms = now;
            }
            let elapsed = now.saturating_sub(a.smp_ms) as f32;
            if elapsed >= SCROLL_VEL_SAMPLE_MIN_MS {
                let v_inst = (new_target - a.smp_from) / elapsed;
                // 方向反转直接替换 EMA：旧方向残速会把 target 先往错方向顶一下再折回。
                a.vel = if v_inst * a.vel < 0.0 {
                    v_inst
                } else {
                    a.vel * 0.45 + v_inst * 0.55
                }
                .clamp(-SCROLL_FLING_MAX_VEL, SCROLL_FLING_MAX_VEL);
                a.smp_from = new_target;
                a.smp_ms = now;
            }
        }
        a.target = new_target;
        a.mode = SCROLL_MODE_FOLLOW;
        a.last_ms = now;
        self.y_anim.set(a);
        // 渐进关、仅惯性开：offset 直接贴 target（惯性由后续 tick 推 target）。
        if !self.smooth_enabled {
            self.scroll_offset = new_target;
        }
    }

    /// 每帧推进滚动动画（由 registry/宿主在 LoadingTick 内以 `&mut` 调用）。
    /// 返回 true 表示本帧有动画推进（需重绘），false 表示空闲（不产生空转重绘）。
    pub fn advance_scroll_anim(&mut self) -> bool {
        let a = self.y_anim.get();
        if a.mode == SCROLL_MODE_IDLE {
            return false;
        }
        let now = scroll_now_ms();
        let max = self.get_max_scroll_offset();
        let na = self.step_scroll_anim(a, max, now);
        self.y_anim.set(na);
        true
    }

    /// 推进单轴一帧：先按惯性推 target（若开惯性）再让 offset 追及（渐进开=指数
    /// 平滑，关=直接贴 target）。与 ScrollView::step_scroll_anim 纵向分支同构，但 List
    /// 无轨道点击/程序化跳转，不含 TWEEN 分支；offset 写入即裸字段赋值（无网格吸附副作用）。
    fn step_scroll_anim(&mut self, mut a: ScrollAnim, max: f32, now: u64) -> ScrollAnim {
        let dt = if now > a.last_ms { (now - a.last_ms) as f32 } else { 1.0 };
        let dt = dt.min(64.0); // 帧被拉长（后台/掉帧）时钳 dt，避免一步跳飞
        a.last_ms = now;
        let cur = self.scroll_offset;

        // SCROLL_MODE_FOLLOW：先按惯性速度推进 target（若开惯性）
        let mut moved = false;
        if self.inertia_enabled && a.vel.abs() > SCROLL_FLING_MIN_VEL {
            let ns = (a.target + a.vel * dt).clamp(0.0, max);
            if (ns - a.target).abs() < 0.01 {
                a.vel = 0.0; // 撞到边界，速度清零（不反弹）
            } else {
                moved = true;
            }
            a.target = ns;
            a.vel *= (-dt / SCROLL_FLING_TAU).exp();
            if a.vel.abs() <= SCROLL_FLING_MIN_VEL {
                a.vel = 0.0;
            }
        }
        // offset 追及 target
        let diff = a.target - cur;
        if !moved && diff.abs() <= SCROLL_SETTLE_EPS {
            // 收敛：吸附到 target 并转 Idle
            self.scroll_offset = a.target;
            a.mode = SCROLL_MODE_IDLE;
            a.vel = 0.0;
            a.target = self.scroll_offset;
            return a;
        }
        if self.smooth_enabled {
            let k = 1.0 - (-dt / SCROLL_FOLLOW_TAU).exp();
            self.scroll_offset = cur + diff * k;
        } else {
            self.scroll_offset = a.target;
        }
        a
    }

    /// 是否有滚动动画在跑（供 has_animation 判定是否需保持 LoadingTick 逐帧驱动）。
    pub fn scroll_anim_active(&self) -> bool {
        self.y_anim.get().mode != SCROLL_MODE_IDLE
    }

    /// 取消滚动动画（用户直接拖拽滑块时调用，避免动画与拖拽 1:1 落位互相拉扯）。
    fn cancel_scroll_anim(&mut self) {
        self.y_anim.set(ScrollAnim { mode: SCROLL_MODE_IDLE, ..self.y_anim.get() });
    }

    /// 重建（resize/reload）后恢复滚动位置：按新高度下的可滚范围钳制，避免越界露出空白。
    /// 属瞬时定位语义：同步复位动画，避免旧 target 在新 offset 基础上被继续追及。
    pub fn restore_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset = offset.clamp(0.0, self.get_max_scroll_offset());
        self.y_anim.set(ScrollAnim::idle());
    }

    fn scrollbar_rect(&self) -> Option<(f32, f32, f32)> {
        // 返回 (scrollbar_x, scrollbar_y, scrollbar_height)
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

    fn is_point_on_scrollbar(&self, mx: f32, my: f32) -> bool {
        if let Some((sx, sy, sh)) = self.scrollbar_rect() {
            mx >= sx && mx <= sx + 6.0 && my >= sy && my <= sy + sh
        } else {
            false
        }
    }

    pub fn handle_mouse_pressed(&mut self, mx: f32, my: f32) {
        if self.is_point_on_scrollbar(mx, my) {
            self.is_dragging_scrollbar = true;
            // 拖滑块为 1:1 直接落位语义：取消进行中的渐进/惯性动画，并以当前视觉位置
            // 为拖拽基准，否则动画与拖拽互相拉扯（表现为滑块跳跃/漂移）。
            self.cancel_scroll_anim();
            self.scrollbar_drag_start_y = my;
            self.scrollbar_drag_start_offset = self.scroll_offset;
            // 按在自身滚动条上：进入 1:1 拖拽，取消任何待提交点击（不选中）。
            self.pending_press = None;
            self.hovered_index = None;
        } else {
            // 命中某项只暂存为待提交，不即时改选中/派发——选中 + @click 延迟到抬起后的
            // MouseClickEvent（见 build_pending_click_events）。触屏滚动不产生该事件→不误触。
            let clicked = self.get_clicked_item_index(mx, my);
            self.pending_press = clicked.map(|index| (index, mx, my));
            // 行级悬停钉到按下行：滚轮/惯性/程序化滚动只移动内容、不产生 MouseMoveEvent，
            // `hovered_index` 可能仍停在滚动前的旧行；不校正就会与提交后的选中行叠加成
            // 「点 A 亮 A、另一行也亮」的双高亮（见 draw_item_background）。
            self.hovered_index = clicked;
        }
    }

    /// 行数口径：空数据默认就是 **0 行**，与 Table / Tree 一致。
    /// 只有显式写了 `demo-when-empty: true` 才兜底画 `DEMO_EMPTY_ROWS` 行模板预览。
    ///
    /// 命中/悬停/内容总高必须与本口径同源，否则会出现「点到不存在的行」或「可悬停行漏响应」；
    /// 旧的无条件 5 行兜底还会让空列表响应点击（选中一行根本不存在的数据）。
    ///
    /// `pub`：代理生效时它返回的是**视图行数**（≤ 源条数），是「过滤后还剩几行」的
    /// 唯一权威读口——业务侧用它做「共 N 条 / 命中 M 条」的回显，不必自己重算一遍匹配逻辑
    /// （两份判据迟早分叉）。恒等档下它就等于 `item_count`。
    pub fn effective_row_count(&self) -> usize {
        if self.item_count == 0 && self.demo_when_empty && self.item_layout_template.is_some() {
            DEMO_EMPTY_ROWS
        } else if !self.proxy.is_identity() {
            // 代理生效时「有多少行可画 / 可命中 / 可滚」一律以**视图行数**为准——
            // 被过滤掉的源行没有视图行号，不该再占一段滚动空间（否则搜完还剩一段空白拖得动）。
            self.proxy.view_count()
        } else {
            self.item_count
        }
    }

    /// 行高口径：`render` 按行模板自身的 height 绘制，故命中/悬停/滚动范围也必须用同一值。
    /// 两套口径（模板高度 vs `item_height`）一旦不一致，就表现为「点这行、亮的是另一行」。
    fn row_height(&self) -> f32 {
        self.item_layout_template
            .as_ref()
            .and_then(|t| self.get_attr_px(t, "height"))
            .unwrap_or(self.item_height)
    }

    /// 行步进（pitch）= 行高 + 行间距：相邻两行顶缘之间的距离。
    /// 行间距只落在这段缝隙里，行本身仍占 `row_height`；渲染、命中、悬停、拖拽换行
    /// 必须统一按本值推进，否则配了 `row-gap` 后会「点这行、亮的是上一行」。
    fn row_pitch(&self) -> f32 {
        self.row_height() + self.row_gap.max(0.0)
    }

    /// 内容总高 = 行数 × 行步进 - 行间距（末行之后不留 gap），与 `render` 同一口径。
    /// 滚动范围、滚动条滑块长度/落位、拖滑块换算全部以它为准：只要这里和绘制口径分叉，
    /// 滑块比例与内容就会错峰，拖拽落位也会整体偏移（命中到相邻行）。
    ///
    /// 算式一律走基座 [`content_extent`](crate::component::virtual_view::content_extent)：
    /// 本函数原先自己写 `count × pitch - gap`，与基座那份迟早分叉（基座多一道「不为负」的钳制，
    /// 且与 `visible_range` 共用同一对 `count`/`pitch` 输入 ⇒ 滚动条、可滚上限、绘制区间恒自洽）。
    fn content_height(&self) -> f32 {
        content_extent(self.effective_row_count(), self.row_pitch(), self.row_gap)
    }

    /// 本帧**真正要遍历的行下标区间**：一律向 [`virtual_view`](crate::component::virtual_view)
    /// 基座要，不再自写 `if item_y + h < top || item_y > bottom { continue; }` 式裁剪。
    ///
    /// 两者不是一回事：`continue` 只省下**绘制**，一万行照样跑一万次循环（逐行算位、逐行取模板
    /// 文本、逐行比对悬停/选中）；区间裁剪把循环上界本身收窄到「可视行数 + 缓冲」，这才是判据 1
    /// 在本仓的可测形态（见 `virtual_view` 模块头「行委托回收在本仓的实际形态」）。
    ///
    /// 口径：
    /// - `count` 走 [`List::effective_row_count`]（含 `demo-when-empty` 兜底行），与命中/悬停/滚动同源；
    /// - `extent` 取组件自身高度：List 没有表头带，视口 = 自身矩形（Table 传的是扣头后的可用高）；
    /// - 缓冲 1 行：兜住 `row-gap = 0` 时「上一行底缘恰好压在视口顶」的那条行线（旧裁剪会画它），
    ///   以及惯性滚动的过冲；多出来的行落在 `push_clip` 之外，不产生任何可见像素 ⇒ 观感逐位不变。
    pub(crate) fn visible_row_range(&self) -> VisibleRange {
        visible_range(&RowWindow::new(self.effective_row_count(), self.row_pitch(), self.height, self.scroll_offset).with_overscan(1))
    }

    /// 虚拟化**结构读数**：把上面那条唯一算式的结果对外回显一份
    /// （「一万行本帧只走几行」= [`VirtualStats::walked`]，见 [`VirtualStats`] 的存在理由）。
    ///
    /// 刻意**只组装、不算**：四个入参全部取自本组件既有私有出口（行数 / 区间 / 偏移 / 总高），
    /// 与 `render` 逐字同源 ⇒ 读数与画面不会分叉。业务侧要看这个数字请调本函数，
    /// **不要**按 `height / item-height` 自估：那份估算不跟 `row-gap`、缓冲、代理档收窄同步。
    /// 只读，不改任何状态。
    pub fn virtual_stats(&self) -> VirtualStats {
        let range = self.visible_row_range();
        VirtualStats::new(self.effective_row_count(), &range, self.scroll_offset, self.get_max_scroll_offset(), self.content_height())
    }

    /// 根据鼠标坐标计算点击了哪个列表项（返回项索引）
    pub fn get_clicked_item_index(&self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }
        let count = self.effective_row_count();
        if count == 0 { return None; }
        let pitch = self.row_pitch();
        if pitch <= 0.0 { return None; }

        let relative_y = my - self.y;
        // 按 pitch 向下取整：行间距算作上一行的延伸（落在缝隙里仍命中上一行）。
        let index = ((relative_y + self.scroll_offset) / pitch).floor() as usize;
        if index < count { Some(index) } else { None }
    }

    /// 获取指定索引数据项的 display_value。
    /// `index` 是**视图行号**（命中/绘制那套行号），内部折成源下标再取数据。
    pub fn get_item_display_value(&self, index: usize) -> Option<String> {
        self.data.get(self.source_index(index)?).map(|item| item.display_value())
    }

    /// 获取指定索引数据项的 clone（作为 Box&lt;dyn Any&gt;），用于回调传参
    pub fn get_item_cloned_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.data.get(self.source_index(index)?).map(|item| item.clone_any())
    }

    /// 检测点击了指定 item 内的哪个子组件，返回 (@click handler name, child_x, child_y, child_w, child_h)
    /// 用于 List 模板中 Button 等子组件的点击事件
    pub fn get_clicked_child(&self, mx: f32, my: f32, item_index: usize) -> Option<(String, f32, f32, f32, f32)> {
        let template = self.item_layout_template.as_ref()?;
        // 行高只决定行内子件的占位/居中线，行的落位步进是 pitch（含行间距）。
        let item_height = self.row_height();
        let item_y = self.y - self.scroll_offset + item_index as f32 * self.row_pitch();

        if super::row_template::has_stack(template) {
            return super::row_template::hit(template, (self.x, item_y, self.width, item_height), &|raw| self.resolve_template(raw, item_index), mx, my);
        }

        // 复用 calc_hlayout_child_positions 的逻辑计算子组件位置
        let child_positions = self.calc_hlayout_child_positions(template, item_y, item_height, item_index);
        for (child_x, child_width, child) in child_positions {
            let child_height = if self.is_match_parent(child, "height") {
                item_height
            } else {
                self.get_attr_px(child, "height").unwrap_or(item_height)
            };

            // 命中区与绘制同口径：同样按 v-align 求子件的行内 y，否则居中后按钮的下半截点不动、
            // 行顶空白反而可点（28px 按钮落在 40px 行内偏移 6px 时即可复现）。
            let tag = child.tag.as_str();
            let default_align = if matches!(tag, "HLayout" | "BoxLayout" | "VLayout") { "center" } else { "top" };
            let child_y = self.child_y_in_row(template, child, item_y, item_height, child_height, default_align);

            // 检查点击是否落在该子组件区域内
            if mx >= child_x && mx <= child_x + child_width
                && my >= child_y && my <= child_y + child_height
            {
                // 查找 @click handler
                if let Some(AttrValue::String(handler)) = child.attributes.get("@click") {
                    return Some((handler.clone(), child_x, child_y, child_width, child_height));
                }
            }
        }
        None
    }

    pub fn handle_mouse_released(&mut self) {
        self.is_dragging_scrollbar = false;
    }

    /// 抬起提交：若本次按下命中了某项（`pending_press` 有值），落定选中并生成该行的
    /// @click（含行模板子件 @click，如 ListItemLayout 内 Button）。由 backend 在抬起后的
    /// `MouseClickEvent`（触屏仅轻点触发、桌面按下即触发）经 registry/容器调用。
    /// 返回构造好的事件；无待提交项时返回空。
    pub fn build_pending_click_events(&mut self, id: u64) -> Vec<crate::event::event::Event> {
        use crate::event::event::{Event, EventType};
        let (index, cx, cy) = match self.pending_press.take() {
            Some(p) => p,
            None => return Vec::new(),
        };
        // `pending_press` 存的是命中算出的**视图行号**；选中按**源数据下标**落定，
        // @click 回调的 index 同步报源下标 ⇒ 业务侧拿到的 index 恒等于数据表里的位置
        // （Roadmap 判据 5 的「点击过滤集第 3 行取到的确为源第 N 项」即断这条）。
        // 折不出源下标 ⇒ 这一行没有数据可提交：只可能是 `demo-when-empty` 的预览行（空数据）
        // 或参数已变的中途行号，此时不派发 @click、也不把选中钉到一条不存在的数据上
        // （与 「空列表不该响应选中」同口径，属如实登记的行为收敛而非回归）。
        let Some(source) = self.source_index(index) else { return Vec::new() };
        self.selected_index = Some(source);
        // 选中与悬停归一：按下之后可能又发生滚动/移动，提交时再钉一次，保证重绘只有
        // 一行高亮（陈旧 hovered_index 会额外点亮一行）。悬停按视图行号——鼠标就在那一行上。
        self.hovered_index = Some(index);
        let data_str = self.get_item_display_value(index).unwrap_or_default();
        let mut events = Vec::new();
        let mut event = Event::new(EventType::Click, id).with_item(source, data_str.clone());
        if let Some(any) = self.get_item_cloned_any(index) {
            event = event.with_item_any(any);
        }
        events.push(event);
        if let Some((handler_name, _, _, _, _)) = self.get_clicked_child(cx, cy, index) {
            let mut child_event = Event::new(EventType::Click, id)
                .with_item(source, data_str)
                .with_value(handler_name);
            if let Some(any) = self.get_item_cloned_any(index) {
                child_event = child_event.with_item_any(any);
            }
            events.push(child_event);
        }
        events
    }

    /// 是否存在待提交的按下命中项（供抬起提交时快速过滤）。
    pub fn has_pending_press(&self) -> bool {
        self.pending_press.is_some()
    }

    /// 清除待提交命中项：每次新按下前由 registry 统一复位所有 List，避免上一次手势
    /// （如拖动滚动未产生点击）残留的 pending 被后续无关轻点误提交。
    pub fn cancel_pending_press(&mut self) {
        self.pending_press = None;
    }

    pub fn is_scrolling(&self) -> bool {
        self.is_dragging_scrollbar
    }

    pub fn handle_mouse_drag(&mut self, my: f32) {
        if self.is_dragging_scrollbar {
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

    fn draw_scrollbar(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();
        let total_height = self.content_height();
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

    /// 空态提示：在内容区水平/垂直居中画一行 `empty_text`。
    ///
    /// 字号取 14（与无模板时的行文字同口径），颜色取 `input_placeholder_color`：
    /// 提示不是数据，不该抢正文的视觉权重（与 Input 的 placeholder 同族语义）。
    /// 居中按**真实字宽**反算（与 Table 的 `measure_width` 同一条测量出口），旧的
    /// `字数 × 字号` 估算对 CJK 失真，会让提示看着偏右。
    fn draw_empty_hint(&self, render: &mut dyn Render, text: &str) {
        let theme = crate::theme::get_theme();
        let font_size = 14.0;
        let family = theme.font_family.clone();
        let text_w = render.get_text_width_font(text, font_size, &family, false, false);
        let x = self.x + ((self.width - text_w) / 2.0).max(0.0);
        let y = self.y + ((self.height - font_size) / 2.0).max(0.0);
        let text_obj = Text::new(x as i32, y as i32, text.to_string())
            .with_font(Font::new(family, font_size));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.input_placeholder_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));
    }
}

/// （真机走查发现）：List 的运行期态快照载荷。
///
/// 只搬**命令式灌入的行集**：业务经 `with_widget_by_id::<List, _>(id, |l| l.set_data(rows))`
/// 灌的行只活在组件实例里（DSL 无 `data:` 绑定、模型里也没这份集合），整树重建后新实例
/// `data` 为空 ⇒ 列表整块空白（消息抽屉那一档）。选中/悬停不搬：它们按行下标存，而
/// `List::sync_row_state_after_reload` 对「行数变化」的既有口径就是作废，搬过去反而会把高亮串到别的行。
pub struct ListRuntimeState {
    /// 命令式灌入的行集（`data` 无 `{{}}` 绑定且非空时才认领）。
    pub rows: Vec<Box<dyn ListItemData>>,
}

impl Widget for List {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 换肤重放经 `set_widget_attr` 下发伪类运行期键（见 style::PSEUDO_STYLE_PROPS）；
        // 不接这两臂会让列表的 hover/clicked 底色停在首次建件时的旧皮肤色。
        match attr_name {
            "hover-bg-color" => self.hover_bg_color = Some(value.to_string()),
            "clicked-bg-color" => self.clicked_bg_color = Some(value.to_string()),
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }

    // =====  运行期态自述：命令式行集跨整树重建存活 =====

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // 「已有 `{{}}` 通道者不认领」：绑定了 `data:` 的列表归模型所有，重建路径会从 view_ref
        // 重读推下来，快照再搬一份旧行就可能盖掉模型刚推的新数据。空列表也不搬。
        if bound_attrs.iter().any(|a| a == "data") || self.data.is_empty() {
            return None;
        }
        Some(Box::new(ListRuntimeState {
            rows: self.data.iter().map(|item| item.clone_box()).collect(),
        }))
    }

    fn restore_runtime_state(
        &mut self,
        state: crate::component::widget::widget_trait::RuntimeState,
    ) {
        let Ok(st) = state.downcast::<ListRuntimeState>() else { return };
        // 仅在新实例**仍无行**时回灌：本钩子跑在数据 RE-SYNC 与 `{{}}` 绑定重放**之后**，
        // 绑定列表此刻已由模型推下新行，不得用重建前的旧行盖掉（与 Table 同口径）。
        if self.data.is_empty() && !st.rows.is_empty() {
            self.set_data_boxed(st.rows);
        }
    }

    // =====  A3 拖拽行级能力：List 是行级拖拽源 + 行级落点 =====
    fn hit_drag_item(&self, x: f32, y: f32) -> Option<(usize, String, (f32, f32, f32, f32))> {
        let idx = self.get_clicked_item_index(x, y)?;
        let text = self.get_item_display_value(idx).unwrap_or_default();
        // 与命中/绘制同行高口径：用 item_height 会在模板行高不同时把拖动行框画偏一行。
        // 行框高度仍是行高（不含行间距），只是行首 y 按 pitch 递进。
        let row_h = self.row_height();
        let item_y = self.y + idx as f32 * self.row_pitch() - self.scroll_offset;
        Some((idx, text, (self.x, item_y, self.width, row_h)))
    }
    fn drag_item_any(&self, index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        self.get_item_cloned_any(index)
    }
    fn drop_index_at(&self, x: f32, y: f32) -> Option<usize> {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return None;
        }
        if self.item_count == 0 || self.row_pitch() <= 0.0 {
            return Some(0);
        }
        // 插入位与绘制同一 pitch 口径：落在行间距内视为「该行之后」，与插入线的落位一致。
        let rel = (y - self.y + self.scroll_offset) / self.row_pitch();
        let idx = rel.floor().max(0.0) as usize;
        Some(idx.min(self.item_count))
    }
    fn drag_insert_rect(&self, index: usize) -> Option<(f32, f32, f32, f32)> {
        let y = self.y + index as f32 * self.row_pitch() - self.scroll_offset;
        Some((self.x, y - 1.0, self.width, 2.0))
    }
    fn drag_edge_scroll(&mut self, x: f32, y: f32) -> bool {
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        let edge = 24.0;
        let before = self.scroll_offset;
        self.cancel_scroll_anim();
        // 边缘自动滚动一次推进一行，行距必须与绘制步进一致（否则滚过一整行仍停在同一行）。
        let row_h = self.row_pitch();
        if y < self.y + edge {
            self.scroll_offset = (self.scroll_offset - row_h).max(0.0);
        } else if y > self.y + self.height - edge {
            let max = self.get_max_scroll_offset();
            self.scroll_offset = (self.scroll_offset + row_h).min(max);
        } else {
            return false;
        }
        (self.scroll_offset - before).abs() > 0.01
    }

    // =====  框架自动接管同源行重排：DSL 只写 `draggable: true` 即可拖动换序 =====
    fn dnd_self_target_default(&self) -> bool {
        true
    }

    fn dnd_auto_drop(&mut self, src_index: Option<usize>, x: f32, y: f32) -> DndAuto {
        let Some(from) = src_index else {
            return DndAuto::Ignored;
        };
        // 落点插入位与幽灵/插入线同一口径（drop_index_at），保证「线在哪就落在哪」。
        let Some(insert) = self.drop_index_at(x, y) else {
            return DndAuto::Ignored;
        };
        match self.reorder_row(from, insert) {
            Some(to) => DndAuto::Reordered { from, to },
            None => DndAuto::Ignored,
        }
    }

    fn render(&self, render: &mut dyn Render) {
        let theme = crate::theme::get_theme();

        // 行数口径与命中/悬停同源：旧的「无数据但模板就兜底 5 行」已改为显式开关。
        let effective_count = self.effective_row_count();
        // 空态提示只在真的没有行时参与；非空时写了 `empty-text` 也不该多画一笔。
        let empty_hint: Option<&str> = if effective_count == 0 {
            let hint = self.empty_text.trim();
            (!hint.is_empty()).then_some(hint)
        } else {
            None
        };

        if effective_count == 0 && self.item_layout_template.is_none() && empty_hint.is_none() {
            return;
        }

        self.draw_border(render);

        // 裁剪内容区域，防止滚动时渲染超出 List 边界覆盖兄弟节点
        render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);

        // 先用不透明底色铺满整个内容区，再逐行绘制。选中行背景 list_item_bg_selected 是
        // 半透明色（rgba alpha=40），若直接叠在增量渲染保留的上一帧像素上盖不住旧字形，
        // 滚动时透出旧文字形成重影。铺底后所有行背景都叠在干净底色上（与 Tree 一致）。
        {
            let base_style = self
                .background_color
                .clone()
                .unwrap_or_else(|| ColorStyle::Color(crate::theme::get_theme().list_item_bg_normal));
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(base_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));
        }

        // 零行：外框与底色照旧（界面不应因空数据掉框），只补一行居中提示就收尾。
        // 不跑滚动条：`content_height()` 此时为 0，本来也不该出现滑块。
        if effective_count == 0 {
            if let Some(hint) = empty_hint {
                self.draw_empty_hint(render, hint);
            }
            render.pop_clip();
            return;
        }

        // 行分隔线：开关与画笔在行循环外解析一次，循环内逐行复用（见 row_line_paint）。
        // 横线贴每行底缘、随 scroll_offset 一起滚动，并被上方 push_clip 裁在 List 边界内；
        // 每行都画在整行内容之后（见循环尾部），避免被铺满行高的模板子件底纹盖掉。
        let row_line = self.row_line_paint();
        // 行步进（行高 + 行间距）在循环外算一次：行依旧占满行高，缝隙露出 List 底色。
        let row_pitch = self.row_pitch();
        // 行循环的上界来自虚拟化基座，区间外的行**一次都不遍历**（旧写法遍历全部行、
        // 只在循环体里 `continue`，一万行仍付一万次算位）。区间已含 1 行缓冲，故不必再逐行判可见。
        let rows = self.visible_row_range();

        if let Some(ref template) = self.item_layout_template {
            let template_height = self.row_height();

            for i in &rows {
                let item_y = self.y + (i as f32) * row_pitch - self.scroll_offset;

                let is_hovered = self.hovered_index == Some(i);
                // 选中按**源下标**存⇒ 比较前把当前视图行号折一次；恒等档即 `Some(i)`，
                // 与改前逐位相同。被过滤掉的行拿不到视图行号，自然也不会误高亮。
                let is_selected = self.selected_index == self.proxy.view_to_source(i);
                self.draw_item_background(render, item_y, template_height, is_hovered, is_selected);

                if super::row_template::has_stack(template) {
                    super::row_template::render(render, template, (self.x, item_y, self.width, template_height), &|raw| self.resolve_template(raw, i));
                } else {
                let tag = template.tag.as_str();
                match tag {
                    "HLayout" | "BoxLayout" => {
                        self.render_hlayout_item(render, template, item_y, i);
                    }
                    "VLayout" => {
                        // VLayout: 子组件垂直排列
                        let mut child_y = item_y;
                        for child in &template.children {
                            let child_height = if self.is_match_parent(child, "height") {
                                template_height
                            } else {
                                self.get_attr_px(child, "height").unwrap_or(template_height)
                            };
                            let tag = child.tag.as_str();
                            match tag {
                                "Label" | "Text" => {
                                    self.render_label_at(RenderLabelAtArgs { render, component: child, x: self.x, y: child_y, width: self.width, height: child_height, index: i });
                                }
                                "Button" => {
                                    let is_hovered = self.hovered_index == Some(i);
                                    self.render_button_at(RenderButtonAtArgs { render, component: child, x: self.x, y: child_y, width: self.width, height: child_height, index: i, is_hovered });
                                }
                                _ => {}
                            }
                            child_y += child_height;
                        }
                    }
                    _ => {
                        // 单个组件作为模板
                        match tag {
                            "Label" | "Text" => {
                                self.render_label_at(RenderLabelAtArgs { render, component: template, x: self.x, y: item_y, width: self.width, height: template_height, index: i });
                            }
                            "Button" => {
                                let is_hovered = self.hovered_index == Some(i);
                                self.render_button_at(RenderButtonAtArgs { render, component: template, x: self.x, y: item_y, width: self.width, height: template_height, index: i, is_hovered });
                            }
                            _ => {}
                        }
                    }
                }

                }

                // 行线画在整行内容之后：模板子件若铺满行高（如 `height: match_parent`），
                // 先画会被不透明底盖掉；后画则线恒在行底缘可见（与 Table 单元格同口径）。
                if let Some((w, paint)) = &row_line {
                    Self::fill_hline(render, self.x, self.width, item_y + template_height, *w, paint.clone());
                }
            }
        } else {
            // 无模板时的默认渲染（同样只遍历基座算出的区间）
            for i in &rows {
                let item_y = self.y + (i as f32) * row_pitch - self.scroll_offset;

                let is_hovered = self.hovered_index == Some(i);
                // 选中按**源下标**存⇒ 比较前把当前视图行号折一次；恒等档即 `Some(i)`，
                // 与改前逐位相同。被过滤掉的行拿不到视图行号，自然也不会误高亮。
                let is_selected = self.selected_index == self.proxy.view_to_source(i);
                self.draw_item_background(render, item_y, self.item_height, is_hovered, is_selected);

                let text_obj = Text::new(
                    (self.x + 10.0) as i32,
                    (item_y + (self.item_height - 14.0) / 2.0) as i32,
                    i.to_string(),
                ).with_font(Font::new(theme.font_family.clone(), 14.0));
                let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.on_surface_color)));
                render.draw_shape(Shape::Text(ShapeAttr(text_obj, draw_attr)));

                if let Some((w, paint)) = &row_line {
                    Self::fill_hline(render, self.x, self.width, item_y + self.item_height, *w, paint.clone());
                }
            }
        }

        self.draw_scrollbar(render);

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

impl Clickable for List {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

impl Hoverable for List {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hovered_index = None;
            return;
        }

        // 与命中/绘制同一行高与行数口径：口径不一致时悬停行会与光标实际所在行错开。
        let row_h = self.row_pitch();
        if row_h <= 0.0 {
            self.hovered_index = None;
            return;
        }
        let relative_y = my - self.y + self.scroll_offset;
        let item_index = (relative_y / row_h) as usize;

        if item_index < self.effective_row_count() {
            self.hovered_index = Some(item_index);
        } else {
            self.hovered_index = None;
        }
    }

    fn is_hovered(&self) -> bool {
        self.hovered_index.is_some()
    }
}

impl List {
    pub fn get_hovered_index(&self) -> Option<usize> {
        self.hovered_index
    }

    /// 清除悬停状态
    pub fn clear_hover(&mut self) {
        self.hovered_index = None;
    }
}

/// `$field` / `$row.field` 字段插值扫描器（唯一实现，List/Table/GridView 共用）。
///
/// `lookup` 返回 `Some` 时替换，返回 `None` 时**保留原文**（`$100`、未知 `$price` 等字面文本
/// 不受影响）。`$row.field` 与 `$field` 等价：显式行作用域前缀，避免与视图级变量撞名。
pub(crate) fn resolve_dollar_fields_with<F>(text: &str, mut lookup: F) -> String
where
    F: FnMut(&str) -> Option<String>,
{
    let bytes = text.as_bytes();
    let mut result = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            // 收集紧随其后的标识符字符（字母/数字/下划线），ASCII 字节边界安全
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let head = &text[i + 1..j];
            // `$row.field`：跳过 `row.` 前缀取真实字段名（与 `$field` 等价）
            let (name, end) = if head == "row" && j < bytes.len() && bytes[j] == b'.' {
                let mut k = j + 1;
                while k < bytes.len() && (bytes[k].is_ascii_alphanumeric() || bytes[k] == b'_') {
                    k += 1;
                }
                if k > j + 1 {
                    (&text[j + 1..k], k)
                } else {
                    (head, j)
                }
            } else {
                (head, j)
            };
            if !name.is_empty()
                && let Some(value) = lookup(name) {
                    result.push_str(&value);
                    i = end;
                    continue;
                }
        }
        // 按字符推进，避免多字节 UTF-8 切分 panic
        let ch = text[i..].chars().next().unwrap();
        result.push(ch);
        i += ch.len_utf8();
    }
    result
}

/// 只替换 `$row.field` 形式（保留其它 `$field` 原文），供 Tree 这类只认显式作用域前缀的宿主使用。
pub(crate) fn resolve_row_prefixed_fields<F>(text: &str, mut lookup: F) -> String
where
    F: FnMut(&str) -> Option<String>,
{
    let bytes = text.as_bytes();
    let mut result = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' && text[i..].starts_with("$row.") {
            let mut k = i + 5;
            if k < bytes.len() && (bytes[k].is_ascii_alphabetic() || bytes[k] == b'_') {
                while k < bytes.len() && (bytes[k].is_ascii_alphanumeric() || bytes[k] == b'_') {
                    k += 1;
                }
                let name = &text[i + 5..k];
                if let Some(value) = lookup(name) {
                    result.push_str(&value);
                    i = k;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        result.push(ch);
        i += ch.len_utf8();
    }
    result
}

/// 已告警过的 `{{...}}` 行模板键（`作用域\u{1}模板`），独立成模块级静态是为了让常驻单测
/// 能直接断言「同模板只警示一次」而无需日志捕获工装。
static ROW_TEMPLATE_BRACES_WARNED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

/// 行模板中出现 `{{...}}` 时的一次性告警（按 作用域 + 模板 去重，避免逐帧刷屏）。
///
/// 行模板里的 `{{字段}}` 在烤入期可能被视图级属性绑定消费掉（字段名不属视图模型时被替换成
/// 空串），推荐改写为 `$field` / `$row.field`。本函数**只告警、不改写任何文本**，既有
/// `{{}}` 行为保持兼容。
pub(crate) fn warn_braces_in_row_template(scope: &str, template: &str) {
    if !template.contains("{{") {
        return;
    }
    let key = format!("{scope}\u{1}{template}");
    let seen = ROW_TEMPLATE_BRACES_WARNED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
    let mut guard = match seen.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if guard.insert(key) {
        tracing::warn!(
            "行模板 `{}` 中出现 `{{{{...}}}}` 插值：构建期可能被视图级绑定消费掉（字段名不属视图模型时\
             会被替换为空）；行数据取值请改用 `$field` 或 `$row.field`（原文={:?}）",
            if scope.is_empty() { "<unnamed>" } else { scope },
            template,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn text(s: &str) -> AttrValue {
        AttrValue::String(s.to_string())
    }

    /// 复刻 `list_tree.ui` 的行模板：40px HLayout 内放 28px「查看」按钮。
    fn row_template(child_v_align: Option<&str>, row_v_align: Option<&str>) -> Component {
        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), text("查看"));
        button.attributes.insert("width".to_string(), px(60.0));
        button.attributes.insert("height".to_string(), px(28.0));
        button.attributes.insert("@click".to_string(), text("click_list_item"));
        if let Some(a) = child_v_align {
            button.attributes.insert("v-align".to_string(), text(a));
        }

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        if let Some(a) = row_v_align {
            row.attributes.insert("v-align".to_string(), text(a));
        }
        row.children.push(button);
        row
    }

    fn list_with_row(row: Component) -> List {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row);
        list.set_item_count(3);
        list
    }

    /// 交叉轴对齐：28px 子件落在 40px 行内，center 偏移 6、bottom 偏移 12、top 与未声明为 0；
    /// 子件自身 v-align 覆盖行模板，行模板覆盖默认值。
    #[test]
    fn child_y_follows_child_then_row_v_align() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);

        let row = row_template(Some("center"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 106.0);
        let row = row_template(Some("bottom"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 112.0);
        let row = row_template(Some("top"), Some("center"));
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "center"), 100.0,
                   "子件显式 top 应覆盖行模板的 center");

        // 子件不声明 → 继承行模板
        let row = row_template(None, Some("center"));
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 106.0);
        // 两处都不声明 → 保持旧的叶子贴顶
        let row = row_template(None, None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 100.0);
        // 等高子件无论对齐都不会产生偏移
        let row = row_template(Some("center"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 40.0, "top"), 100.0);
    }

    ///  金标·List：行模板写双轴简写 `gravity: center` 必须与逐轴 `v-align: center`
    /// 等价。简写只有主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉——
    /// 「同一份声明在顶层生效、在行模板里静默无效」正是本项要消灭的缺陷类。
    #[test]
    fn row_gravity_shorthand_shifts_child_cross_axis() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);

        // 行模板 gravity: center ⇒ 28px 子件在 40px 行内偏 6px
        let mut row = row_template(None, None);
        row.attributes.insert("gravity".to_string(), text("center"));
        assert_eq!(
            list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"),
            106.0,
            "行模板 gravity: center 应把 28px 子件垂直居中"
        );

        // 子件自己的简写优先于行模板声明
        let mut kid = row.children[0].clone();
        kid.attributes.insert("gravity".to_string(), text("bottom"));
        assert_eq!(list.child_y_in_row(&row, &kid, 100.0, 40.0, 28.0, "top"), 112.0);

        // 两处都没声明 ⇒ 贴行顶，逐像素不变（零回归基线）
        let bare = row_template(None, None);
        assert_eq!(list.child_y_in_row(&bare, &bare.children[0], 100.0, 40.0, 28.0, "top"), 100.0);
    }

    ///  金标·List（主轴档）：行模板的 `justify-content` 与主引擎 G1 是**同一道算题**——
    /// 400px 行 + 三枚 100px 子件 + 无 `space` ⇒ 余量恒 100px，落位数字可与 `locate.rs` 的
    /// `justify_content_distributes_main_axis_free_space` 逐位对照，容器侧不另立算式。
    /// 另钉「互斥」这条边界在容器里同样成立：有 `weight` 子件时余量已被它吃满，
    /// 再分布等于把同一段空间算两次。
    #[test]
    fn row_justify_content_distributes_main_axis_slack() {
        fn row_justifying(justify: &str, weighted: bool) -> Component {
            let mut row = Component::new("HLayout".to_string());
            row.attributes.insert("width".to_string(), AttrValue::MatchParent);
            row.attributes.insert("height".to_string(), px(40.0));
            row.attributes.insert("space".to_string(), px(0.0));
            row.attributes.insert("justify-content".to_string(), text(justify));
            for i in 0..3 {
                let mut kid = Component::new("Label".to_string());
                if weighted && i == 2 {
                    kid.attributes.insert("width".to_string(), px(0.0));
                    kid.attributes.insert("weight".to_string(), AttrValue::Weight(1));
                } else {
                    kid.attributes.insert("width".to_string(), px(100.0));
                }
                row.children.push(kid);
            }
            row
        }

        let list = List::new(0.0, 0.0, 400.0, 200.0);
        let xs = |row: &Component| {
            list.calc_hlayout_child_positions(row, 0.0, 40.0, 0)
                .into_iter()
                .map(|(x, _, _)| x)
                .collect::<Vec<f32>>()
        };

        // center ⇒ 前置 50、间距维持顺序流的 100；space-between ⇒ 前置 0、每缝追加 50
        assert_eq!(xs(&row_justifying("center", false)), [50.0, 150.0, 250.0]);
        assert_eq!(xs(&row_justifying("space-between", false)), [0.0, 150.0, 300.0]);
        // 互斥：末位换成 weight 子件 ⇒ 200px 余量归它，三件一律不位移
        assert_eq!(xs(&row_justifying("center", true)), [0.0, 100.0, 200.0]);
        // 未声明 ⇒ (0, 0)，行模板逐像素等于改造前
        let mut bare = row_justifying("center", false);
        bare.attributes.remove("justify-content");
        assert_eq!(xs(&bare), [0.0, 100.0, 200.0]);
    }

    /// 命中区与绘制同口径：按钮本体落在行内 6..34，行顶 0..6 与底部留白不再可点，
    /// 行索引按行高平移。
    #[test]
    fn centered_button_click_hit_area_follows_v_align() {
        let list = list_with_row(row_template(Some("center"), None));
        assert_eq!(list.row_height(), 40.0, "行高取自模板 height");

        assert!(list.get_clicked_child(10.0, 20.0, 0).is_some(), "按钮中部（行内 y=20）应命中");
        assert!(list.get_clicked_child(10.0, 8.0, 0).is_some(), "按钮上沿（行内 y=6 起）应命中");
        assert!(list.get_clicked_child(10.0, 2.0, 0).is_none(), "按钮上方的行顶留白不应命中");
        assert!(list.get_clicked_child(10.0, 36.0, 0).is_none(), "按钮下方留白不应命中");
        assert!(list.get_clicked_child(10.0, 60.0, 1).is_some(), "第二行按钮中部（40+20）应命中");
    }

    /// 复刻 `list_tree.ui` 行模板的水平分配：`padding-left: 8` + `space: 8` 下
    /// 「序号 30 / 名称 weight / 按钮 60」应刚好铺满 List 宽度，行末按钮不再被裁 8px。
    ///
    /// 旧实现只在固定宽子件后面累加 space，收尾又只减一次，漏算了 weight 子件两侧的两个
    /// gap → 剩余宽度多出 16px，整行内容越界，按钮右端被 List 自身裁剪切掉。
    #[test]
    fn row_template_spaces_fit_inside_list_width() {
        let mut idx = Component::new("Label".to_string());
        idx.attributes.insert("text".to_string(), text("{{index}}"));
        idx.attributes.insert("width".to_string(), px(30.0));

        let mut name = Component::new("Label".to_string());
        name.attributes.insert("text".to_string(), text("$name"));
        name.attributes.insert("width".to_string(), px(0.0));
        name.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), text("查看"));
        button.attributes.insert("width".to_string(), px(60.0));
        button.attributes.insert("height".to_string(), px(28.0));
        button.attributes.insert("@click".to_string(), text("click_list_item"));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.attributes.insert("space".to_string(), px(8.0));
        row.attributes.insert("padding-left".to_string(), px(8.0));
        row.children.push(idx);
        row.children.push(name);
        row.children.push(button);

        let mut list = List::new(0.0, 0.0, 794.0, 200.0);
        list.set_item_layout_template(row);
        let row = list.item_layout_template.clone().expect("行模板应已装入");
        let pos = list.calc_hlayout_child_positions(&row, 0.0, 40.0, 0);

        assert_eq!(pos.len(), 3);
        assert_eq!((pos[0].0, pos[0].1), (8.0, 30.0), "首个子件从 padding-left 起、宽 30");
        assert_eq!((pos[1].0, pos[1].1), (46.0, 680.0), "weight 子件宽 = 794-8-90(固定)-16(两个 gap)");
        assert_eq!((pos[2].0, pos[2].1), (734.0, 60.0));
        assert_eq!(pos[2].0 + pos[2].1, list.width, "行末按钮右端应与 List 右边界齐平");

        // 命中区同口径：按钮覆盖 734..794，越过右边界不再命中
        assert!(list.get_clicked_child(793.0, 20.0, 0).is_some());
        assert!(list.get_clicked_child(795.0, 20.0, 0).is_none());
    }

    /// 行线默认不画（List 旧行为即无行线）：任何一族属性被点名后开启，`row-line: false` 优先关闭。
    #[test]
    fn row_line_opens_only_when_named() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        assert!(!list.row_line_visible(), "未写任何行线属性 → 保持旧行为（不画）");
        assert!(list.row_line_paint().is_none());

        list.row_line_color = Some("#ebeef5".to_string());
        assert!(list.row_line_visible(), "只配颜色也构成画线意图");
        assert_eq!(list.row_line_paint().map(|(w, _)| w), Some(1.0), "宽度默认 1px");

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.row_line_width = Some(2.0);
        assert!(list.row_line_visible(), "只配宽度也构成画线意图");
        assert_eq!(list.row_line_attrs().0, 2.0);

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.show_row_line = Some(true);
        assert!(list.row_line_visible(), "显式 row-line: true 开启");

        // 开关显式 false 优先：配了颜色/宽度也不画
        list.row_line_color = Some("#ebeef5".to_string());
        list.row_line_width = Some(2.0);
        list.show_row_line = Some(false);
        assert!(!list.row_line_visible());
    }

    /// 渲染探针：记录所有矩形 `(x, y, w, h)` 与文本 `(x, y, 内容)`，
    /// 用于验证行线/外框/空态提示真的落到绘制指令上。
    struct RectProbe {
        rects: Vec<(i32, i32, i32, i32)>,
        texts: Vec<(i32, i32, String)>,
    }

    impl RectProbe {
        fn new() -> Self {
            Self { rects: Vec::new(), texts: Vec::new() }
        }

        /// 是否画过 `$字段` 形态的文字（模板源码泄漏到界面的判据）。
        fn leaks_field_source(&self) -> bool {
            self.texts.iter().any(|(_, _, t)| {
                let bytes = t.as_bytes();
                bytes
                    .iter()
                    .enumerate()
                    .any(|(i, b)| *b == b'$' && matches!(bytes.get(i + 1), Some(c) if c.is_ascii_alphabetic()))
            })
        }

        /// 是否存在一条「横向铺满 `x..x+w`、高 `h`、下缘落在 `bottom_y`」的横线。
        fn has_hline(&self, x: i32, w: i32, bottom_y: i32, h: i32) -> bool {
            self.rects.iter().any(|&(rx, ry, rw, rh)| rx == x && rw == w && rh == h && ry + rh == bottom_y)
        }

        fn has_rect(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
            self.rects.contains(&(x, y, w, h))
        }
    }

    impl huiyu_gui_graphics::render::Render for RectProbe {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(ShapeAttr(rect, _)) => {
                    self.rects.push((rect.x, rect.y, rect.width, rect.height));
                }
                Shape::Text(ShapeAttr(text, _)) => self.texts.push((text.x, text.y, text.content)),
                _ => {}
            }
        }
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

    /// 行线落到绘制指令上：未点名不画；点名后每行底缘一条；宽度/颜色可改；关外框不连带关行线。
    #[test]
    fn render_draws_row_lines_only_when_enabled() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.set_item_count(4);

        // 旧行为：没有行线属性 → 不画行线（只有行背景与四周外框）
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(!probe.has_hline(0, 300, 50, 1), "未点名行线时不应出现行分隔线");
        assert!(probe.has_rect(0, 0, 1, 200), "默认仍画左侧外框（旧口径）");

        // `row-line: true` → 每行底缘一条 1px 横线，铺满 List 宽度
        list.show_row_line = Some(true);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        for row in 1..=3 {
            assert!(
                probe.has_hline(0, 300, 50 * row, 1),
                "第 {row} 行底缘应有一条 1px 行线"
            );
        }

        // 自定义宽度：下缘仍对齐行底，线宽变 2
        list.row_line_width = Some(2.0);
        list.row_line_color = Some("#ebeef5".to_string());
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_hline(0, 300, 100, 2), "row-line-width 应改变线宽");

        // `border: false` 只关四周一圈，行线照旧
        list.show_border = Some(false);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_hline(0, 300, 100, 2), "关外框不应连带关掉行线");
        assert!(!probe.has_rect(0, 0, 1, 200), "`border: false` 应去掉左侧外框");
        assert!(!probe.has_rect(0, 0, 300, 1), "`border: false` 应去掉上外框");
    }

    /// 走一遍完整链路（DSL → 工厂臂 → List 实例），验证属性真的落到字段上。
    fn list_from_dsl(src: &str) -> List {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("List 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let list = guard.as_any_mut().downcast_mut::<List>().expect("应为 List");
        std::mem::replace(list, List::new(0.0, 0.0, 0.0, 0.0))
    }

    /// DSL 端到端：`row-line*` 与 `border`（开关 / `1px solid #x` 简写）经工厂臂落到 List 字段。
    #[test]
    fn dsl_row_line_and_border_attrs_reach_fields() {
        let list = list_from_dsl(
            r#"List { width: 300px height: 200px item-count: 4
                      row-line: true row-line-width: 2px row-line-color: #ebeef5
                      border: false }"#,
        );
        assert_eq!(list.show_row_line, Some(true));
        assert_eq!(list.row_line_width, Some(2.0));
        assert_eq!(list.row_line_color.as_deref(), Some("#ebeef5"));
        assert_eq!(list.show_border, Some(false), "`border: false` 应关掉外框");
        assert!(list.row_line_visible());

        // `border: 1px solid #ccc` 简写填宽度与颜色（List 默认画框，故开关保持开启）
        let list = list_from_dsl(r#"List { width: 300px height: 100px border: 1px solid #cccccc }"#);
        assert_eq!(list.border_width, Some(1.0));
        assert_eq!(list.border_color.as_deref(), Some("#cccccc"));
        assert_eq!(list.show_border, Some(true));

        // 什么都没写：行线不画、外框沿用旧口径（恒画）
        let list = list_from_dsl(r#"List { width: 300px height: 100px }"#);
        assert_eq!(list.show_row_line, None);
        assert_eq!(list.show_border, None);
        assert!(!list.row_line_visible());
    }

    /// 行间距只加宽行与行之间的**缝隙**：行高不变、行步进 = 行高 + gap、
    /// 内容总高 = 行数 × 步进 - gap（末行之后不留），命中按步进反算。
    #[test]
    fn row_gap_offsets_rows_without_growing_them() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.row_gap = 10.0;
        list.set_item_count(3);

        assert_eq!(list.row_height(), 50.0, "行高不受行间距影响");
        assert_eq!(list.row_pitch(), 60.0);
        assert_eq!(list.content_height(), 170.0, "3×60-10：末行之后不再补 gap");

        // 命中按步进反算：落在这 10px 缝隙里仍归上一行
        assert_eq!(list.get_clicked_item_index(10.0, 49.0), Some(0));
        assert_eq!(list.get_clicked_item_index(10.0, 55.0), Some(0), "缝隙算作上一行的延伸");
        assert_eq!(list.get_clicked_item_index(10.0, 60.0), Some(1), "第二行顶缘在 60");
        assert_eq!(list.get_clicked_item_index(10.0, 125.0), Some(2));
        assert_eq!(list.get_clicked_item_index(10.0, 180.0), None, "越过内容底部不再命中");

        // 零间距时回到逐行紧贴的旧口径
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.set_item_count(3);
        assert_eq!(list.content_height(), 150.0);
        assert_eq!(list.get_clicked_item_index(10.0, 50.0), Some(1));
    }

    /// 绘制同样按步进推进：行背景仍高 = 行高（缝隙露出 List 底色），行线也仍贴行底缘。
    #[test]
    fn render_steps_rows_by_pitch_with_row_gap() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.row_gap = 10.0;
        list.show_row_line = Some(true);
        list.set_item_count(3);

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        for i in 0..3 {
            let y = 60 * i;
            assert!(probe.has_rect(0, y, 300, 50), "第 {i} 行背景应从 {y} 起、高仍是行高 50");
            assert!(
                probe.has_hline(0, 300, y + 50, 1),
                "第 {i} 行行线贴行底缘（{})，不随 gap 下移",
                y + 50
            );
        }
        assert!(!probe.has_rect(0, 50, 300, 50), "行间距内不应被行背景覆盖");
    }

    /// 行内子件的绘制/命中同一口径：整行（含子件）随步进下移，缝隙不属于任何行内容。
    #[test]
    fn row_gap_shifts_child_hit_area() {
        let mut list = list_with_row(row_template(Some("center"), None));
        list.row_gap = 8.0;
        assert_eq!(list.row_height(), 40.0);
        assert_eq!(list.row_pitch(), 48.0);

        assert!(list.get_clicked_child(10.0, 20.0, 0).is_some(), "第一行按钮未受影响");
        // 第二行从 48 起，行内居中的 28px 按钮落 54..82
        assert!(list.get_clicked_child(10.0, 60.0, 1).is_some(), "第二行按钮随整行下移一个 gap");
        assert!(list.get_clicked_child(10.0, 44.0, 1).is_none(), "行间距不属于行内容");
    }

    /// DSL 端到端：`row-gap` 经工厂臂落到字段；负值会把行压盖并破坏命中反算，直接忽略。
    #[test]
    fn dsl_row_gap_reaches_field_and_ignores_negative() {
        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 row-gap: 12px }"#);
        assert_eq!(list.row_gap, 12.0);
        assert_eq!(list.row_pitch(), list.row_height() + 12.0);

        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 }"#);
        assert_eq!(list.row_gap, 0.0, "未写 row-gap 时保持零间距");

        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 row-gap: -8px }"#);
        assert_eq!(list.row_gap, 0.0, "负间距应被忽略");
    }

    /// 空数据默认画 **0 行**，且绝不把行模板里的 `$字段` 原文画上屏。
    ///
    /// 改造前是**无条件**兜底 5 行：无数据 + 有行模板 ⇒ `resolve_template` 在 `data` 为空时
    /// 整段跳过字段插值，屏上出现 5 行「`$info　$time`」，带行线与悬停高亮，
    /// 看着像乱码、也像开发残留，用户会当成真消息。
    #[test]
    fn empty_data_draws_no_rows_and_never_leaks_template_source() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), text("$info $time"));
        label.attributes.insert("width".to_string(), px(120.0));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.children.push(label);

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row);

        assert_eq!(list.effective_row_count(), 0, "空数据默认 0 行（与 Table / Tree 同口径）");
        assert_eq!(list.content_height(), 0.0, "无内容 ⇒ 不出现滑块");
        assert_eq!(
            list.get_clicked_item_index(10.0, 20.0),
            None,
            "空列表不得再命中一行根本不存在的数据"
        );

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.texts.is_empty(), "无数据 + 有行模板不应画任何模板文字");
        assert!(!probe.leaks_field_source(), "模板源码 `$字段` 不得泄漏到界面");
        assert!(!probe.has_rect(0, 0, 300, 40), "不应出现行背景");
        assert!(probe.has_rect(0, 0, 300, 200), "空态仍铺底 + 保外框，界面不因空数据掉框");
    }

    /// `demo-when-empty: true` 是旧的 5 行预览唯一的保留通道（文档示例用），
    /// 行高/命中/绘制的口径必须同步跟上，否则开关本身又是一个新 bug。
    #[test]
    fn demo_when_empty_restores_preview_rows_only_when_asked() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row_template(None, None));

        assert_eq!(list.effective_row_count(), 0, "未开开关时保持新的 0 行口径");
        list.demo_when_empty = true;
        assert_eq!(list.effective_row_count(), DEMO_EMPTY_ROWS);
        assert_eq!(list.content_height(), 40.0 * DEMO_EMPTY_ROWS as f32, "5 行 × 行高 40");
        assert_eq!(list.get_clicked_item_index(10.0, 15.0), Some(0), "预览行可命中（与绘制同口径）");
        assert_eq!(list.get_clicked_item_index(10.0, 199.0), Some(4), "第 5 行底缘仍在内容范围内");

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_rect(0, 0, 300, 40), "开了开关才画预览行背景");
        assert!(probe.has_rect(0, 160, 300, 40), "第 5 行从 160 起");
    }

    /// `empty-text`：空态画**一行居中**提示（水平按真实字宽、垂直按字号）；有数据时一笔不画。
    ///
    /// 探针的字宽口径是 `字符数 × 8` ⇒ 「暂无数据」= 32px，居中 x = (300-32)/2 = 134；
    /// y = (200-14)/2 = 93。
    #[test]
    fn empty_text_draws_one_centered_hint_only_for_empty_data() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.empty_text = "暂无数据".to_string();

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert_eq!(
            probe.texts,
            vec![(134, 93, "暂无数据".to_string())],
            "空态只画一行居中提示"
        );
        assert!(probe.has_rect(0, 0, 300, 200), "铺底照旧，提示叠在底色上");

        // 有数据：提示退场，不影响行绘制
        list.set_item_count(2);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(
            probe.texts.iter().all(|(_, _, t)| t != "暂无数据"),
            "非空数据不得再画空态提示"
        );

        // 纯空白等同于未声明（不画框外的隐形文字）
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.empty_text = "   ".to_string();
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.texts.is_empty(), "空白串不构成空态文案");
        assert!(!probe.has_rect(0, 0, 300, 200), "既无行又无提示 ⇒ 回到旧的提前退场（不铺底不画框）");
    }

    /// DSL 端到端：`empty-text` / `demo-when-empty` 经工厂臂落到字段，且不写时保持新默认口径。
    #[test]
    fn dsl_empty_state_attrs_reach_fields() {
        let list = list_from_dsl(
            r#"List { width: 300px height: 200px empty-text: "暂无数据" demo-when-empty: true }"#,
        );
        assert_eq!(list.empty_text, "暂无数据");
        assert!(list.demo_when_empty, "demo-when-empty: true 应开启预览行");

        let list = list_from_dsl(r#"List { width: 300px height: 200px }"#);
        assert!(list.empty_text.is_empty(), "未写 empty-text 时不画提示");
        assert!(
            !list.demo_when_empty,
            "默认关：旧的无条件 5 行兜底正是模板源码泄漏的源头"
        );

        let list = list_from_dsl(r#"List { width: 300px height: 200px demo-when-empty: false }"#);
        assert!(!list.demo_when_empty, "显式 false 优先");
    }

    // ---- （真机走查发现）：命令式灌入的行集必须跨过整树重建存活 ----
    //
    // 缺陷原貌：消息抽屉的行经 `with_widget_by_id_in_view::<List, _>` 命令式灌入（DSL 无 `data:`
    // 绑定、模型里也没这份集合），而 resize / 动态建窗都会再走一次整树重建 ⇒ 新实例零行、抽屉整块空白。

    fn row_texts(list: &List) -> Vec<String> {
        list.data.iter().map(|d| d.display_value()).collect()
    }

    #[test]
    fn imperative_rows_survive_rebuild() {
        let mut old = List::new(0.0, 0.0, 300.0, 200.0);
        old.set_data(vec!["甲".to_string(), "乙".to_string()]);
        let st = old.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");

        let mut fresh = List::new(0.0, 0.0, 300.0, 200.0);
        assert_eq!(fresh.item_count, 0, "重建后的新实例无行");
        fresh.restore_runtime_state(st);
        assert_eq!(row_texts(&fresh), vec!["甲".to_string(), "乙".to_string()], "行集按原序回来");
        assert_eq!(fresh.item_count, 2, "行数口径与行集同源，命中/滚动条才不会错位");
    }

    #[test]
    fn bound_rows_are_left_to_the_model() {
        let mut old = List::new(0.0, 0.0, 300.0, 200.0);
        old.set_data(vec!["旧".to_string()]);
        assert!(
            old.runtime_state_snapshot(&["data".to_string()]).is_none(),
            "已绑 `data:` ⇒ 行集归模型，不认领"
        );
        // 回注侧的第二道守卫：新实例已有模型刚推下的行时，旧行不得盖掉它。
        let st = old.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = List::new(0.0, 0.0, 300.0, 200.0);
        fresh.set_data(vec!["新".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(row_texts(&fresh), vec!["新".to_string()], "模型行优先");
    }

    #[test]
    fn empty_list_hands_over_nothing() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);
        assert!(list.runtime_state_snapshot(&[]).is_none(), "空列表无态可搬，不多一次回注与标脏");
    }

    // ===== ：行循环上界改由 `virtual_view` 基座给出（判据 1 / 判据 2 的组件侧读数）=====

    /// 判据 1（本仓形态）：一万行、视口 400、行步进 50 ⇒ 真正遍历并落进绘制指令的行数只有
    /// 「可视行数 + 缓冲」，不是 10000。旧的 `for i in 0..count { if 越界 { continue } }` 只省绘制、
    /// 不省循环，本例同时钉住「区间」与「绘制行数 == 区间行数」两层（后者才证明上界真的收窄了）。
    #[test]
    fn ten_thousand_rows_only_walk_the_visible_range() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.set_item_count(10_000);

        // 顶部：露 8 行 + 末行露头 1 行；上缓冲 1 行在第一行处被 count 钳掉 ⇒ 9 行。
        let top = list.visible_row_range();
        assert_eq!((top.start, top.end), (0, 9), "offset=0 时首行之上没有可缓冲的行");

        // 深滚到中段：区间随 offset 平移，行数仍是「可视 + 缓冲」量级。
        list.scroll_offset = 5_000.0;
        let mid = list.visible_row_range();
        assert_eq!((mid.start, mid.end), (99, 109), "第 100 行顶到视口上缘：上缓冲 1 行、下露头 1 行");
        assert!(mid.len() <= (400.0 / 50.0) as usize + 3, "区间行数失控：{}", mid.len());

        // 落到绘制指令上的行数 == 区间行数（行背景矩形是唯一 `w=300 && h=50` 的一族）。
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        let painted = probe.rects.iter().filter(|&&(_, _, w, h)| w == 300 && h == 50).count();
        assert_eq!(painted, mid.len(), "绘制行数应逐行等于基座区间行数");
        assert!(painted < 20, "全量遍历没被消掉：{painted} 行");
    }

    /// 零回归金标：基座区间必须**覆盖**旧 `continue` 判据会画的所有行——少一行就表现为滚动时
    /// 丢一条行线/丢一格行背景（`gap = 0` 时上一行的底缘线恰好压在视口顶，正是最容易漏的形状）。
    /// 扫一片几何组合（行高 / 行间距 / 视口 / 滚动偏移），只要求「旧画 ⇒ 新在」，不要求等价：
    /// 区间允许多出裁剪区外的行（它们被 `push_clip` 吃掉，逐像素不可见），换取不需要逐行判可见。
    #[test]
    fn visible_range_covers_every_row_the_old_clip_drew() {
        for &gap in &[0.0f32, 10.0] {
            for &h in &[24.0f32, 40.0, 50.0] {
                for &extent in &[100.0f32, 200.0, 400.0] {
                    for &offset in &[0.0f32, 1.0, 7.5, 137.0, 1_000.0] {
                        let mut list = List::new(0.0, 0.0, 300.0, extent);
                        list.item_height = h;
                        list.row_gap = gap;
                        list.set_item_count(60);
                        list.scroll_offset = offset;
                        let pitch = list.row_pitch();
                        let range = list.visible_row_range();
                        assert!(range.end <= 60 && range.start <= range.end, "区间越出数据边界：{range:?}");
                        for i in 0..60usize {
                            let item_y = list.y + i as f32 * pitch - offset;
                            let old_drew = !(item_y + h < list.y || item_y > list.y + extent);
                            assert!(
                                !old_drew || range.contains(i),
                                "gap={gap} h={h} extent={extent} offset={offset}：旧判据会画第 {i} 行（y={item_y}），新区间漏了"
                            );
                        }
                    }
                }
            }
        }
    }

    /// 内容总高与基座同源：滚动条滑块长度、可滚上限、绘制区间共用一条算式，
    /// 分叉的代价是「快滑时整体错峰（命中到相邻行）」。
    #[test]
    fn content_height_matches_the_base_content_extent() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 40.0;
        list.row_gap = 8.0;
        list.set_item_count(7);
        assert_eq!(list.content_height(), crate::component::virtual_view::content_extent(7, list.row_pitch(), list.row_gap));
        list.set_item_count(0);
        assert_eq!(list.content_height(), crate::component::virtual_view::content_extent(0, list.row_pitch(), list.row_gap));
    }

    ///  的**对外读数口**：`virtual_stats()` 必须与上面那条唯一算式逐字段相等。
    /// 断的不是「值等于几」而是「是否同源」——演示页 / 业务侧拿它写「万行本帧只走 N 行」，
    /// 只要它与 `render` 分叉，就等于把裁剪算式抄了第二份（硬约束在消费侧的那一半）。
    #[test]
    fn virtual_stats_mirror_the_single_visible_range_formula() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.row_gap = 4.0;
        list.set_item_count(10_000);

        let top = list.virtual_stats();
        let range = list.visible_row_range();
        assert_eq!((top.total, top.walked, top.first), (10_000, range.len(), range.start), "读数应与基座区间逐字段同源");
        assert_eq!(top.extent, list.content_height());
        assert_eq!(top.max_offset, list.get_max_scroll_offset());
        assert_eq!(top.offset, 0.0);
        assert!(top.walk_ratio() < 0.001, "万行只走九行 ⇒ 比值应在 1e-3 量级，实得 {}", top.walk_ratio());

        // 深滚：区间起点随 offset 平移、行数仍是常数级（判据 1 的「常数」那一半就在这两条上）。
        list.restore_scroll_offset(5_000.0);
        let deep = list.virtual_stats();
        let deep_range = list.visible_row_range();
        assert_eq!((deep.first, deep.walked), (deep_range.start, deep_range.len()));
        assert!(deep.first > top.first, "深滚后区间起点应平移");
        assert!(deep.walked <= 12, "深滚后行数失控：{}", deep.walked);
        assert_eq!(deep.offset, list.scroll_offset);
        assert!(deep.first + deep.walked <= deep.total, "区间不得越出视图行数");

        // 空表：比值是 0 而不是 NaN（`total == 0` 是「该走 0 行」，不是「比值无定义」）。
        let mut empty = List::new(0.0, 0.0, 300.0, 400.0);
        empty.item_height = 40.0;
        assert_eq!((empty.virtual_stats().total, empty.virtual_stats().walked), (0, 0));
        assert_eq!(empty.virtual_stats().walk_ratio(), 0.0);
    }

    // ===== ：排序 / 过滤代理接线（判据 3 的状态口径 + 判据 5 的映射折算）=====

    /// 乱序样本，同时踩到基座 [`SortKey`] 的两档：`"9"` / `"10"` 走数值档（按文本比会反），
    /// `"Bob"` / `"alice"` 走文本档（`String::cmp` 大小写敏感，`B` 段排在 `a` 前）。
    fn proxy_list() -> List {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 40.0;
        list.set_data(vec![
            "charlie".to_string(),
            "alice".to_string(),
            "Bob".to_string(),
            "9".to_string(),
            "10".to_string(),
            "dave".to_string(),
        ]);
        list
    }

    /// 视图序（第 0..n 行分别显示哪条数据）。
    fn view_order(list: &List) -> Vec<String> {
        (0..list.effective_row_count())
            .map(|i| list.get_item_display_value(i).unwrap_or_default())
            .collect()
    }

    /// `Vec<String>` 侧的字面量帮手（`row_texts` 返回的是 owned 串）。
    fn strs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    /// 零回归前提：不写 `sort-by` / `filter-text` ⇒ 代理恒等、**不分配映射表**、行数与取值逐位不变；
    /// 且清空参数必须退回恒等档（而不是留一张已过期的表继续生效）。
    #[test]
    fn proxy_stays_identity_until_asked_and_releases_the_table() {
        let list = proxy_list();
        assert!(list.proxy.is_identity(), "未写排序/过滤属性时不得建表");
        assert!(list.proxy.order().is_empty(), "恒等档不应分配 Vec<usize>");
        assert_eq!(list.effective_row_count(), 6);
        assert_eq!(list.get_item_display_value(2).as_deref(), Some("Bob"));

        let mut list = proxy_list();
        list.set_sort("value", "asc");
        assert!(!list.proxy.is_identity(), "写了 sort-by 就该建表");
        list.set_sort("", "");
        assert!(list.proxy.is_identity(), "清空 sort-by 须退回恒等，否则旧表继续改写行序");
        assert_eq!(view_order(&list), vec!["charlie", "alice", "Bob", "9", "10", "dave"]);
    }

    /// 排序腿：映射表要真的作用到「第 N 行取的是哪条数据」，且**数据本身一行都不动**
    /// （Roadmap 的分工线：重排数据会与  的整表 clone 叠加，这里只付一张 `Vec<usize>`）。
    #[test]
    fn sort_by_maps_view_rows_without_touching_the_data() {
        let mut list = proxy_list();
        list.set_sort("value", "asc");
        assert_eq!(
            view_order(&list),
            vec!["9", "10", "Bob", "alice", "charlie", "dave"],
            "数值档整体排在文本档前，文本档按 String::cmp"
        );
        assert_eq!(list.proxy.order(), &[3usize, 4, 2, 1, 0, 5][..], "视图位 → 源下标");
        assert_eq!(
            row_texts(&list),
            strs(&["charlie", "alice", "Bob", "9", "10", "dave"]),
            "数据本身不得被重排（只改映射表）"
        );

        list.set_sort("value", "desc");
        assert_eq!(
            view_order(&list),
            vec!["dave", "charlie", "alice", "Bob", "10", "9"],
            "升降档是整体翻转，等键行仍保持原序"
        );
        assert_eq!(row_texts(&list), strs(&["charlie", "alice", "Bob", "9", "10", "dave"]));
    }

    /// 过滤腿：视图行数收窄后，内容总高与可滚上限必须同步（否则搜完还剩一段拖得动的空白），
    /// 且被滤掉的源行**没有视图行号**（判据 5 的单射侧）；清空关键词回到全量而不是白屏。
    #[test]
    fn filter_narrows_rows_and_scroll_geometry_together() {
        let mut list = proxy_list();
        list.set_filter("value", "a");
        assert_eq!(list.effective_row_count(), 3, "含 a 的只有 charlie / alice / dave");
        assert_eq!(view_order(&list), vec!["charlie", "alice", "dave"]);
        assert_eq!(list.get_item_display_value(3), None, "视图里已没有第四行");
        assert_eq!(list.view_index_of(4), None, "源第 5 项(\"10\")被滤掉 ⇒ 无视图行号");
        assert_eq!(list.content_height(), 120.0, "总高按视图行数算，不按源行数");
        assert_eq!(list.get_max_scroll_offset(), 0.0, "三行不足一屏 ⇒ 不该还能滚");
        assert!(list.visible_row_range().end <= 3, "绘制区间不得越出视图行数");

        list.set_filter("value", "");
        assert_eq!(list.effective_row_count(), 6, "清空关键词 = 回到全量");
        assert!(list.proxy.is_identity(), "空关键词不该留一张恒等表");
    }

    /// 组合次序（`rebuild_proxy` 里定死的「先排序、后过滤」）：过滤是在排好的序列上挑人要看的行，
    /// 所以结果内部仍保持排序序，而不是回落到数据原序。
    #[test]
    fn sort_then_filter_keeps_sorted_order_inside_the_filtered_set() {
        let mut list = proxy_list();
        list.set_sort("value", "asc");
        list.set_filter("value", "a");
        assert_eq!(view_order(&list), vec!["alice", "charlie", "dave"], "排序序应在过滤结果里保留");
        assert_eq!(list.proxy.order(), &[1usize, 0, 5][..], "compose_orders 出来的那张表");
        // 双射/单射性质由基座金标钉住，这里只断接线后仍成立（映射没在传递中被写坏）。
        for view in 0..list.effective_row_count() {
            let src = list.source_index(view).expect("视图行必须能折回源下标");
            assert_eq!(list.view_index_of(src), Some(view), "视图 {view} → 源 {src} 应可原路折回");
        }
    }

    /// 判据 5 的组件侧读数 + 判据 3 的状态口径：点击过滤集里的某一行，@click 报的 index 与数据
    /// 必须是**源表**里的那一项；`selected_index` 同按源下标落定 ⇒ 之后换排序，高亮跟着数据走，
    /// 而按视图行号编址的悬停则作废（两个口径的分工在此钉死）。
    #[test]
    fn click_reports_source_index_and_selection_follows_the_data_not_the_row() {
        let mut list = proxy_list();
        list.set_filter("value", "a"); // 视图：charlie(源0) alice(源1) dave(源5)
        let view_row = list.get_clicked_item_index(10.0, 60.0).expect("y=60 应命中第二行");
        assert_eq!(view_row, 1, "命中的是视图行号");
        list.pending_press = Some((view_row, 10.0, 60.0));

        let events = list.build_pending_click_events(0);
        let ev = events.first().expect("应派发一条 @click");
        assert_eq!(ev.item_index, Some(1), "回调报源下标 1（alice），不是屏幕行号");
        assert_eq!(ev.item_data.as_deref(), Some("alice"));
        assert_eq!(list.get_selected_index(), Some(1));

        // 换排序：选中跟着「alice」这条数据走，而不是留在第 2 个屏幕位置上。
        list.set_sort("value", "desc");
        assert_eq!(list.get_selected_index(), Some(1), "选中仍是同一条数据");
        assert_eq!(list.view_index_of(1), Some(2), "alice 在 desc 序的过滤集里落到第 3 行");
        assert_eq!(
            list.hovered_index, None,
            "悬停是鼠标位置的投影，按视图行号编址 ⇒ 参数一变必须作废，否则原位置那行白亮着"
        );
    }

    /// 端到端：代理必须真的改到**绘制**上（此前各条断的是取值口）。用 `$name` 行模板看落屏文本序。
    #[test]
    fn render_paints_rows_in_the_proxied_order() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), text("$name"));
        label.attributes.insert("width".to_string(), px(120.0));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.children.push(label);

        let mut list = proxy_list();
        list.set_item_layout_template(row);
        list.set_sort("value", "asc");

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        let painted: Vec<String> = probe.texts.drain(..).map(|(_, _, t)| t).collect();
        assert_eq!(
            painted,
            vec!["9", "10", "Bob", "alice", "charlie", "dave"],
            "落屏的行序应与映射表一致（代理没生效就还是数据原序）"
        );
    }

    /// advice §64 门禁①：行结构体带 `name` 字段时，`$name` / `{{name}}` 必须解析到**该字段**，
    /// 不再被保留 token 换成 `display_value()`（后者对无 `value`/空字段名的类型恒空串，
    /// 正是「收藏夹列表整列空白」的成因）。
    #[test]
    fn name_token_resolves_real_name_field_first() {
        #[derive(Clone)]
        struct NamedRow {
            name: String,
            mark: String,
        }
        impl FieldGettable for NamedRow {
            fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
                match name {
                    "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                    "mark" => Some(huiyu_gui_common::Value::String(self.mark.clone())),
                    _ => None,
                }
            }
        }

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.id = "collect_list".into();
        list.set_data(vec![NamedRow { name: "科内收藏夹".into(), mark: "M1".into() }]);

        assert_eq!(list.resolve_template("$name", 0), "科内收藏夹", "`$name` 必须取真实 name 字段");
        assert_eq!(list.resolve_template("{{name}}", 0), "科内收藏夹", "`{{name}}` 同上");
        // 建议 1 的门禁③：非保留名字段一并保住，防重排把逐字段解析挤掉
        assert_eq!(list.resolve_template("$mark", 0), "M1");
    }

    /// advice §64 门禁②：`Vec<String>` 等无 `name` 字段的数据仍走 `display_value()` 旧语义
    /// （钉住零回归——`String::get_value("name")` 恒 `None`，让位后由兜底那一档接管）。
    #[test]
    fn name_token_keeps_display_value_for_plain_strings() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_data(vec!["纯文本行".to_string()]);
        assert_eq!(list.resolve_template("$name", 0), "纯文本行");
        assert_eq!(list.resolve_template("{{name}}", 0), "纯文本行");
    }

    /// 行模板显式作用域前缀 `$row.field` 与 `$field` 等价；未知字段/字面 `$100` 保留原文。
    #[test]
    fn dollar_row_prefix_matches_field_form_and_preserves_unknown() {
        #[derive(Clone)]
        struct Row {
            title: String,
            price: String,
        }
        impl FieldGettable for Row {
            fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
                match name {
                    "title" => Some(huiyu_gui_common::Value::String(self.title.clone())),
                    "price" => Some(huiyu_gui_common::Value::String(self.price.clone())),
                    _ => None,
                }
            }
        }

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.id = "row_scope_list".into();
        list.set_data(vec![Row { title: "苹果".into(), price: "¥12".into() }]);

        assert_eq!(list.resolve_template("$title", 0), "苹果");
        assert_eq!(list.resolve_template("$row.title", 0), "苹果", "`$row.field` 应与 `$field` 等价");
        assert_eq!(list.resolve_template("$row.price", 0), "¥12");
        assert_eq!(
            list.resolve_template("$row.missing", 0),
            "$row.missing",
            "未知字段应保留原文，不吞字面文本"
        );
        assert_eq!(list.resolve_template("$missing", 0), "$missing");
        assert_eq!(list.resolve_template("价格 $100", 0), "价格 $100", "`$100` 等字面量不受影响");

        // 共享扫描器本身（Table 复用同一条路径）同样覆盖等价与保留。
        assert_eq!(
            resolve_dollar_fields_with("A=$a B=$row.b C=$row.none", |name| match name {
                "a" => Some("1".to_string()),
                "b" => Some("2".to_string()),
                _ => None,
            }),
            "A=1 B=2 C=$row.none"
        );
        assert_eq!(
            resolve_row_prefixed_fields("$a|$row.a|$row.b", |name| match name {
                "a" => Some("1".to_string()),
                "b" => Some("2".to_string()),
                _ => None,
            }),
            "$a|1|2",
            "Tree 专用扫描器只替换 `$row.` 前缀形态"
        );
    }

    /// 行模板含 `{{...}}` 时只告警一次（按 作用域+模板 去重），且不改变既有插值行为。
    #[test]
    fn braces_in_row_template_warns_once_without_changing_resolution() {
        let scope = "braces_warn_once_test_scope";
        let template = "{{name}} - {{mark}}";
        warn_braces_in_row_template(scope, template);
        warn_braces_in_row_template(scope, template);
        warn_braces_in_row_template(scope, template);

        let warned = ROW_TEMPLATE_BRACES_WARNED.get().expect("告警表应已初始化");
        let guard = warned.lock().unwrap();
        let key = format!("{scope}\u{1}{template}");
        assert!(guard.contains(&key), "首次出现应登记告警键");
        let count = guard.iter().filter(|k| k.starts_with(&format!("{scope}\u{1}"))).count();
        assert_eq!(count, 1, "同一 作用域+模板 重复调用只应记一次");

        // 不含 `{{` 的模板不登记。
        let plain_scope = "braces_warn_plain_scope";
        warn_braces_in_row_template(plain_scope, "$name");
        assert!(
            !guard.iter().any(|k| k.starts_with(&format!("{plain_scope}\u{1}"))),
            "无 `{{{{` 的模板不应告警"
        );
    }
}
