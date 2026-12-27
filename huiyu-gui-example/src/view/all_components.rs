//! 全部组件示例视图模块（All Components）
//!
//! 左侧 `List` 罗列各组件分类；点击分类后经**局部子树刷新**
//! （`Application::update_region_from_view`）仅重建右侧 `content_slot`（ScrollView）内容，
//! 顶部栏与左侧列表不参与重绘。
//!
//! 右侧内容之所以可完整交互（点击 / 悬停 / 聚焦 / 键盘输入 / 滚动）：
//! - 插槽本身是**单层** ScrollView——不存在外层容器与内层滚动双重偏移；
//! - ScrollView 内部原生转发点击/悬停/焦点/键盘到缓存子组件（Input 可聚焦输入、Button 可点）；
//! - `update_region` 片段子树重建后，事件循环会重新执行 `sync_view_data` +
//!   `apply_attr_bindings`，片段内 `{{}}` 数据绑定组件（Select/List/Tree/Table/Badge）自动收到模型数据。
//!
//! 每个分类片段是一个仅提供 `.ui` 文本的 `#[view]`（从不作为独立窗口渲染），
//! 片段内 `@click` 等回调一律解析到宿主视图 `AllComponents`。
//!
//! 页面根为 `VLayout`（非 `Window`），从示例首页 `examples_home` 经
//! `Application::navigate_to_view("ui/ac/all_components")` 在当前窗口内原地进入。

use tracing::debug;
use huiyu_gui::common::{value, Value};
use huiyu_gui::core::component::widget::canvas::Canvas;
use huiyu_gui::core::component::widget::surface::Surface;
use huiyu_gui::core::component::widget::table::{
    register_table_row_style, register_table_span_method, RowStyleArgs, SpanArgs, Table, TableRowStyle,
};
use huiyu_gui::core::component::widget::tab::TabPosition;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::theme::Color;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::global_api::{measure_text, MeasureStyle};
use huiyu_gui::huiyu_gui_macros::{SelectOption, view};

use crate::skin_store::{self, Skin};

/// 左侧分类导航项。字段名须为 `value`：List 模板 `$name` 取 `display_value()`，
/// 而后者约定读取 `value` 字段（见 list.rs）。`icon` 供模板 `{{icon}}` 插值读取，
/// 在每个分类名前渲染一枚图标。
#[derive(Clone, Debug, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct ComponentItem {
    pub value: String,
    pub icon: String,
}
impl ComponentItem {
    pub fn new(icon: &str, title: &str) -> ComponentItem {
        ComponentItem { value: title.to_string(), icon: icon.to_string() }
    }
}

/// 左侧组件目录 Repeater 行数据：`idx` 供 @click/@mouseenter 反查索引，
/// `value` 为分类标题，`icon` 为资产图路径（与参考 HTML 的彩色线性图标对齐）。
#[derive(Clone, Debug, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct SideItem {
    pub idx: i32,
    pub value: String,
    pub icon: String,
}
impl SideItem {
    pub fn new(idx: usize, base: &ComponentItem) -> SideItem {
        SideItem { idx: idx as i32, value: base.value.clone(), icon: base.icon.clone() }
    }
}

/// Select 下拉选项
///
/// `#[disabled]` 标记的字段由 `SelectOption` 派生宏读入，使绑定型下拉可逐项指定可用性
/// （true 即该项灰显不可选）。缺省 `false`，不写则该选项照常可选。
#[derive(SelectOption, Clone)]
pub struct AcOption {
    #[label]
    pub label: String,
    #[value]
    pub value: String,
    #[disabled]
    pub disabled: bool,
}
impl AcOption {
    pub fn new(value: &str, label: &str) -> AcOption {
        AcOption { label: label.to_string(), value: value.to_string(), disabled: false }
    }
    /// 指定可用性的选项：`disabled=true` 在下拉里灰显、点不动、键盘跳过
    pub fn with_disabled(value: &str, label: &str, disabled: bool) -> AcOption {
        AcOption { label: label.to_string(), value: value.to_string(), disabled }
    }
}

/// 「列表与树」页的 List 演示数据（`$name` 读取 `value` 字段）
#[derive(Clone, Debug, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcListItem {
    pub value: String,
}
impl AcListItem {
    pub fn new(title: &str) -> AcListItem {
        AcListItem { value: title.to_string() }
    }
}

/// 「列表与树」页的 Tree 演示数据
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcTreeData {
    #[key]
    pub id: u64,
    pub name: String,
    /// 节点图标图片路径（如 `assets/image/yingwu.png`）；空串表示该节点无图标。
    /// 由 Tree 默认/模板渲染读 `get_value("icon")` 取图并按行绘制，同一层各节点可用不同图。
    pub icon: String,
    /// **行模板内** `Image` 子件的图源：`{{badge}}` 逐行插值。
    /// 故意与 `icon` 分成两个字段——`icon` 会另走框架的「自动节点图标」通道（把模板整体右移），
    /// 模板里再取同一个字段就会出现两枚同图。空串那行一笔不画。
    pub badge: String,
    pub children: Vec<AcTreeData>,
}
impl AcTreeData {
    pub fn new(id: u64, name: &str) -> AcTreeData {
        AcTreeData { id, name: name.to_string(), icon: String::new(), badge: String::new(), children: Vec::new() }
    }
    pub fn with_children(mut self, children: Vec<AcTreeData>) -> AcTreeData {
        self.children = children;
        self
    }
    /// 链式设置节点图标（取 assets/image 下的图片路径）。
    pub fn with_icon(mut self, icon: &str) -> AcTreeData {
        self.icon = icon.to_string();
        self
    }
    /// 链式设置行模板徽标图（tree_item.ui 里的 `Image { src: "{{badge}}" }`）。
    pub fn with_badge(mut self, badge: &str) -> AcTreeData {
        self.badge = badge.to_string();
        self
    }
}
impl std::fmt::Display for AcTreeData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AcTreeData(id={}, name={})", self.id, self.name)
    }
}
impl std::str::FromStr for AcTreeData {
    type Err = std::convert::Infallible;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(AcTreeData::default())
    }
}

/// 「级联选择」页的 Cascader 演示数据（children 属性递归级联，与 AcTreeData 同构）
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcCascadeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcCascadeData>,
}
impl AcCascadeData {
    pub fn new(id: u64, name: &str) -> AcCascadeData {
        AcCascadeData { id, name: name.to_string(), children: Vec::new() }
    }
    pub fn with_children(mut self, children: Vec<AcCascadeData>) -> AcCascadeData {
        self.children = children;
        self
    }
}
impl std::fmt::Display for AcCascadeData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AcCascadeData(id={}, name={})", self.id, self.name)
    }
}
impl std::str::FromStr for AcCascadeData {
    type Err = std::convert::Infallible;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(AcCascadeData::default())
    }
}

/// 「表格」页的 Table 演示数据（列 field 对应结构体字段名）
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcTableData {
    pub name: String,
    pub age: u32,
    pub city: String,
    pub status: String,
}
impl AcTableData {
    pub fn new(name: &str, age: u32, city: &str, status: &str) -> AcTableData {
        AcTableData { name: name.to_string(), age, city: city.to_string(), status: status.to_string() }
    }
}

/// 「表格」页横向滚动 + 锁定列演示数据：列较多、总宽超出表格宽度，
/// 因此底部会出现横向滚动条（表头同步平移，`fixed` 列钉住不动）。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcWideData {
    pub name: String,
    pub age: u32,
    pub dept: String,
    pub position: String,
    pub city: String,
    pub phone: String,
    pub email: String,
    pub entry: String,
    pub performance: String,
    pub status: String,
}
impl AcWideData {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: &str, age: u32, dept: &str, position: &str, city: &str,
        phone: &str, email: &str, entry: &str, performance: &str, status: &str,
    ) -> AcWideData {
        AcWideData {
            name: name.to_string(), age,
            dept: dept.to_string(), position: position.to_string(), city: city.to_string(),
            phone: phone.to_string(), email: email.to_string(), entry: entry.to_string(),
            performance: performance.to_string(), status: status.to_string(),
        }
    }
}

/// 「表格」页自定义列样式演示数据：字段名对应 Column 单元格模板中的 `{{字段}}` 插值。
/// `icon` 为日期列图标资源路径；`date`/`name`/`status` 为各列文本。操作列按钮无数据绑定。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcStyledData {
    pub icon: String,
    pub date: String,
    pub name: String,
    pub status: String,
}
impl AcStyledData {
    pub fn new(icon: &str, date: &str, name: &str, status: &str) -> AcStyledData {
        AcStyledData { icon: icon.to_string(), date: date.to_string(), name: name.to_string(), status: status.to_string() }
    }
}

/// 「表格」页多级树形数据演示行：普通派生结构体 + `children` 字段即可。
///
/// 表格行的 `TableItemData` 由 `FieldAccessor` 派生自动兜底实现（blanket impl），
/// 其中 `children()` 会读取名为 `children` 的字段（要求 `Vec<Self>`）——因此只要
/// 声明 `children: Vec<Self>`，该类型就自动成为可展开的树形行，无需手写 trait。
/// 树形表格按 `key()`（此处回退到 `name`）+ `children()` 递归展开，
/// 行索引为展开后的可见序；DSL 开 `tree: true` 生效（`expand-all: true` 默认全展开）。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct AcTableTreeNode {
    pub name: String,
    pub owner: String,
    pub count: u32,
    pub children: Vec<AcTableTreeNode>,
}
impl AcTableTreeNode {
    pub fn new(name: &str, owner: &str, count: u32, children: Vec<AcTableTreeNode>) -> AcTableTreeNode {
        AcTableTreeNode { name: name.to_string(), owner: owner.to_string(), count, children }
    }
}

/// 表格单元格合并（span-method）演示：把「姓名」「城市」列中**相邻同值**的单元格纵向合并（rowspan）。
///
/// 语义与 Element UI 的 `objectSpanMethod` 一致：某格若与上一行同列同值 → 返回 `(0, 0)` 被上方锚点覆盖；
/// 否则向下统计连续同值行数作为 `rowspan`。取值经 `args.value_of` 读取，已计入表内编辑覆盖，
/// 故双击把某格改成与邻格同值后也会即时合并。其余列保持 1×1。
/// 参数经 `SpanArgs` 间接携带 `{ row, column, rowIndex, columnIndex }`（另附 `rows` / `value_of` 便于分组）。
fn array_span_method(args: &SpanArgs) -> (usize, usize) {
    let field = match args.col_index {
        0 => "name",
        2 => "city",
        _ => return (1, 1),
    };
    let cur = (args.value_of)(args.row_index, field);
    // 与上一行同值 → 被上方锚点覆盖
    if args.row_index > 0 && (args.value_of)(args.row_index - 1, field) == cur {
        return (0, 0);
    }
    // 向下统计连续同值行数作为 rowspan
    let mut span = 1usize;
    let mut i = args.row_index + 1;
    while i < args.rows.len() && (args.value_of)(i, field) == cur {
        span += 1;
        i += 1;
    }
    (span, 1)
}

/// 表格「单行自定义样式」演示（table.ui 中 `row-style: "acRowStyle"` 按名引用）：
/// 按行内容给背景/文字上色，优先级为「选中 > 悬停 > 行样式 > 斑马纹 > 表级背景」。
/// 返回 `None` 表示该行沿用斑马纹与默认文字色。
fn ac_row_style(args: &RowStyleArgs) -> Option<TableRowStyle> {
    match args.row.get_value("status").as_deref() {
        Some("离职") => Some(TableRowStyle::new(Some("#fef0f0"), Some("#c45656"))),
        Some("休假") => Some(TableRowStyle::new(Some("#fdf6ec"), Some("#b88230"))),
        _ => None,
    }
}

/// 分类索引 → 右侧内容片段 ui_name（顺序与左侧 categories 一一对应，共 58 页）
const PAGES: [&str; 58] = [
    "ui/ac/overview",
    "ui/ac/button",
    "ui/ac/label",
    "ui/ac/link",
    "ui/ac/input",
    "ui/ac/textarea",
    "ui/ac/choice",
    "ui/ac/select",
    "ui/ac/slider",
    "ui/ac/progress",
    "ui/ac/image",
    "ui/ac/qrcode",
    "ui/ac/badge",
    "ui/ac/divider",
    "ui/ac/collapse",
    "ui/ac/list_tree",
    "ui/ac/table",
    "ui/ac/table_page",
    "ui/ac/tab",
    "ui/ac/date",
    "ui/ac/tooltip",
    "ui/ac/canvas",
    "ui/ac/chart",
    "ui/ac/grid",
    "ui/ac/dialog",
    "ui/ac/carousel",
    "ui/ac/form",
    "ui/ac/nested_scrollview",
    "ui/ac/media",
    "ui/ac/animation",
    "ui/ac/nav_api",
    "ui/ac/menu_toolbar_api",
    "ui/ac/upload",
    "ui/ac/dialog_api",
    "ui/ac/surface",
    "ui/ac/mask",
    "ui/ac/pagination",
    "ui/ac/color_picker",
    "ui/ac/cascader",
    "ui/ac/context_menu",
    "ui/ac/keyboard",
    "ui/ac/tree_select",
    "ui/ac/scene3d",
    "ui/ac/path_animation",
    "ui/ac/path_layout",
    "ui/ac/swipe_layout",
    "ui/ac/behavior_animation",
    "ui/ac/speed_dial",
    "ui/ac/float_layout",
    "ui/ac/drawer",
    "ui/ac/code_editor",
    "ui/ac/dropdown_content",
    "ui/ac/ac_layout_justify",
    "ui/ac/ac_flex_wrap",
    "ui/ac/ac_text_overflow",
    "ui/ac/ac_stack_layout",
    "ui/ac/ac_layout_selfdraw",
    "ui/ac/ac_state_machine",
];

/// 「画布」分类的索引（切到该页后需要在片段重建完成时绘制一次 Canvas）。
/// ⚠ PAGES 中部插入/删除分类时须同步平移这两个常量。
const CANVAS_PAGE_INDEX: usize = 21;

/// 「曲面」分类的索引（切到该页后需在片段重建完成时提交一次 Surface 帧）
const SURFACE_PAGE_INDEX: usize = 34;

/// 「表格」页程序化滚动演示表的 DSL `id`（见 table.ui）：Table 覆写了
/// `Widget::dsl_id/set_dsl_id`，故可被 `with_widget_by_id::<Table>` 通配命中。
const TABLE_SCROLL_ID: &str = "ac_scroll_table";

/// 「分页表格」页演示表的 DSL `id`（见 table_page.ui）：注入残留滚动偏移的辅助按钮经
/// `with_widget_by_id::<Table>` 直改 `scroll_offset_y`，复现修复前的越界偏移症状。
const PAGED_TABLE_ID: &str = "ac_paged_table";

/// 「表格」页首屏选中演示表的 DSL `id`（见 table.ui）：演示 `selected-row` 属性与
/// `set_selected_row` / `clear_selected_row` 命令式入口。
const TABLE_SELECT_ID: &str = "ac_selected_table";

/// 总览页分组磁贴标题清单（与 assets/ui/ac/overview.ui 一一对应）：
/// 侧栏选中某项时据此同步点亮总览中的同名磁贴（蓝框 + 浅蓝底 + 圆点）。
const OVERVIEW_TITLES: &[&str] = &[
    "按钮 Button", "标签 Label", "链接 Link", "图片 Image", "二维码/条码 QrCode",
    "徽标 Badge", "分隔/分栏 Divider/Splitter", "输入框 Input", "多行文本 TextArea",
    "选择控件 Check/Switch/Radio", "下拉选择 Select", "滑块 Slider",
    "日期/日历 DatePicker", "颜色选择 ColorPicker", "级联选择 Cascader",
    "网格布局 GridLayout", "折叠面板 Collapse", "标签页 Tab", "嵌套滚动 ScrollView",
    "曲面 Surface", "遮罩 Mask", "列表与树 List/Tree", "表格 Table", "图表 Chart",
    "进度与加载 Progress/Loading", "分页 Pagination", "弹窗与通知 Dialog/Popup",
    "文字提示 Tooltip", "专用对话框 Dialogs", "右键菜单 ContextMenu", "侧滑抽屉 Drawer",
    "画布 Canvas", "轮播 Carousel", "音视频 Audio/Video", "动画 Animation",
    "表单 Form", "面包屑/步骤条 Breadcrumb/Steps", "菜单/工具栏 Menu/Tool",
    "上传 Upload", "键盘事件 Keyboard", "下拉树选择 TreeSelect", "三维场景 Scene3D",
];

/// 全部组件示例视图模型
#[view("ui/ac/all_components.ui")]
pub struct AllComponents {
    /// 左侧分类导航数据（顺序须与 `PAGES` 一致）
    pub categories: Vec<ComponentItem>,
    /// 左侧组件目录 Repeater 行数据（由 categories 派生，带 idx 供事件反查）
    pub side_items: Vec<SideItem>,
    /// 当前选中的侧栏下标（驱动白底 + 蓝竖条 + 蓝框 + 蓝字）
    pub side_active: i32,
    /// 当前悬浮的侧栏下标（驱动浅灰悬停底）
    pub side_hover: i32,
    /// 总览页当前高亮磁贴标题（与侧栏选中态联动）
    pub active_tile: String,
    /// 当前激活的主题胶囊下标（0=蓝 / 1=绿 / 2=紫，驱动白环与 ✓）
    pub active_skin: i32,
    /// Select 演示选项
    pub options: Vec<AcOption>,
    /// 表单「性别」下拉选项
    pub gender_options: Vec<AcOption>,
    /// 表单「爱好」多选下拉选项
    pub hobby_options: Vec<AcOption>,
    /// 「下拉选择」页的可用性演示选项（经 `#[disabled]` 字段逐项指定哪些不可选）
    pub limited_options: Vec<AcOption>,
    /// List 演示数据
    pub list_data: Vec<AcListItem>,
    ///  GridView 演示数据（200 条：视口只放得下十几格，虚拟化效果肉眼可验）
    pub grid_data: Vec<AcListItem>,
    ///  排序/过滤代理演示数据（**源序刻意打乱**，好看出改的是视图映射而非数据）
    pub proxy_data: Vec<AcListItem>,
    ///  代理状态回显（`{{proxy_status}}` 绑定）：源条数 vs 视图行数 vs 首行是谁
    pub proxy_status: String,
    /// Tree 演示数据
    pub tree_data: AcTreeData,
    /// Table 演示数据
    pub table_data: Vec<AcTableData>,
    ///  拖拽重排演示数据（List/Tree/Table 各一份，与常规演示解耦）：
    /// 拖动换序由框架自动接管并回写这三个字段，模型始终是权威源（resize 重建后仍是拖好的序）。
    pub dnd_list_data: Vec<AcListItem>,
    ///  Tree 根层拖拽重排演示数据（Vec 根列表 ↔ Tree 根层一一对应）
    pub dnd_tree_data: Vec<AcTreeData>,
    ///  Table 行拖拽重排演示数据
    pub dnd_table_data: Vec<AcTableData>,
    ///  OS 文件拖放回显（`{{dnd_drop_status}}` 绑定）：拖入区域的 `@drop` 回调写入路径列表
    pub dnd_drop_status: String,
    ///  跨组件拖放演示数据（左侧文件树：拖节点到右侧 Tab 打开 / 分屏打开）
    pub c2_tree_data: Vec<AcTreeData>,
    ///  拖放打开回显（`{{c2_open_status}}` 绑定）
    pub c2_open_status: String,
    /// Table 自定义列样式演示数据
    pub styled_data: Vec<AcStyledData>,
    /// Table 横向滚动 + 锁定列演示数据（列总宽超出表格宽度）
    pub wide_data: Vec<AcWideData>,
    /// Table 多级树形数据演示（table.ui 中 `tree: true` 的表；行类型手写 `TableItemData`
    /// 并覆写 `children`，展开态由组件内部按 key 维护）
    pub tree_table_data: Vec<AcTableTreeNode>,
    /// Table 程序化滚动定位演示的回显（`{{table_scroll_status}}` 绑定）
    pub table_scroll_status: String,
    /// Table 首屏/程序化选中演示的回显（`{{table_select_status}}` 绑定）
    pub table_select_status: String,
    /// 分页演示页（table_page.ui）全量数据源（30 条常驻，翻页只做切片、不重建数据）
    pub paged_all_data: Vec<AcTableData>,
    /// 当前页切片（`data: {{paged_data}}` 绑定 Table）：翻页回调改写后经数据回推换绑，
    /// 触发 Table 换绑钳制残留滚动偏移（末页不满一屏 → 归零从首行渲染、滚动条消失）
    pub paged_data: Vec<AcTableData>,
    /// 生效总条数（`total: {{paged_total}}` 绑定 Pagination）：25↔30 切换演示「末页不满一屏」
    pub paged_total: usize,
    /// 每页条数（`page-size: {{paged_page_size}}` 绑定，@sizechange 回写）
    pub paged_page_size: usize,
    /// 当前页码，1 基（`current: {{paged_current}}` 绑定，@change 回写）
    pub paged_current: usize,
    /// 分页状态回显（`{{paged_status}}` 绑定）：共 X 条 · 每页 Y · 第 m/n 页 · 本页 k 条…
    pub paged_status: String,
    /// 总条数切换按钮文案（`text: {{paged_toggle_text}}` 绑定）
    pub paged_toggle_text: String,
    /// Cascader 级联演示数据（children 递归）
    pub cascade_data: Vec<AcCascadeData>,
    /// TreeSelect 下拉树演示数据（复用 AcTreeData 结构，children 递归）
    pub dept_tree: Vec<AcTreeData>,
    /// TreeSelect @change 状态回显（`{{tree_select_status}}` 绑定）
    pub tree_select_status: String,
    /// Badge 徽标计数（`{{badge_count}}` 绑定）
    pub badge_count: String,
    /// 切到「画布」页后置位；片段重建、Canvas 就绪并完成绘制后复位
    pub canvas_dirty: bool,
    /// 切到「曲面」页后置位；片段重建、Surface 就绪并完成提交后复位
    pub surface_dirty: bool,
    /// 上次烘焙画布时的窗口逻辑尺寸；用于检测 resize（画布为固定尺寸，其自身 width/height 不随窗口变，
    /// 但 resize 会整树重建清空 shapes 造成白屏，唯有窗口尺寸是可靠信号）。见 on_update。
    pub canvas_win_w: f32,
    pub canvas_win_h: f32,
    /// 上次提交曲面时的窗口逻辑尺寸；同上，用于 resize 后重绘固定尺寸曲面。
    pub surface_win_w: f32,
    pub surface_win_h: f32,
    /// Audio 状态显示
    pub audio_status: String,
    /// Video 状态显示（`{{video_status}}` 绑定）
    pub video_status: String,
    /// FrameAnimation 帧计数
    pub frame_count: u64,
    /// Timer 固定频率模式累计触发次数（`{{timer_count}}` 绑定，事件 value 镜像）
    pub timer_count: u64,
    /// Timer crontab 模式累计触发次数（`{{cron_count}}` 绑定，事件 value 镜像）
    pub cron_count: u64,
    /// FileDialog 原生文件选择结果（`{{file_status}}` 绑定）
    pub file_status: String,
    /// Dialog 自定义内容：姓名输入（`{{dlg_name}}` 双向绑定，演示对话框内表单输入）
    pub dlg_name: String,
    /// Dialog 自定义内容：是否启用（`{{dlg_enabled}}` 双向绑定，演示 CheckBox 状态回写）
    pub dlg_enabled: bool,
    /// FloatLayout 悬浮窗内容：姓名（`{{float_name}}` 双向绑定，演示悬浮窗内 Input 输入回写）
    pub float_name: String,
    /// FloatLayout 悬浮窗内容：是否同意（`{{float_checked}}` 双向绑定，演示悬浮窗内 CheckBox 勾选回写）
    pub float_checked: bool,
    /// FloatLayout 显隐状态回显（`{{float_visible_status}}` 绑定）
    pub float_visible_status: String,
    /// FloatLayout 当前是否已显示（本地跟踪，供 on_toggle_float 更新状态文本）
    pub float_shown: bool,
    /// MenuBar/ToolBar 最近一次 @click 触发状态（`{{menu_toolbar_status}}` 绑定）
    pub menu_toolbar_status: String,
    /// SpeedDial 子项最近一次 @click 触发状态（`{{speed_dial_status}}` 绑定）
    pub speed_dial_status: String,
    /// Dropdown 最近一次 @command 触发状态（`{{dropdown_status}}` 绑定）
    pub dropdown_status: String,
    /// SpeedDial 三个 FAB 是否展示（`visible: {{speed_dial_shown}}` 声明式绑定）：
    /// 仅选中「悬浮按钮 SpeedDial」分类页时为 true。显隐由框架在绑定重放中自动同步，
    /// 无需在 on_update 里每帧比对、也无需按名命令式调用 show/hide。
    pub speed_dial_shown: bool,
    /// 侧滑抽屉内姓名输入（`{{drawer_name}}` 双向绑定回写）
    pub drawer_name: String,
    /// 侧滑抽屉内接收通知勾选（`{{drawer_enabled}}` 双向绑定回写）
    pub drawer_enabled: bool,
    /// 侧滑抽屉状态回显（`{{drawer_status}}` 绑定）
    pub drawer_status: String,
    /// MenuBar 动态编辑演示计数（点「新建」次数）：作为代码注入子菜单项的编号
    pub menu_dyn_count: i32,
    /// ContextMenu 动态编辑演示计数（右键弹出次数）：作为代码注入菜单项的编号
    pub ctx_dyn_count: i32,
    /// Label 页 @contextmenu 右键触发状态（`{{ctx_status}}` 绑定）
    pub ctx_status: String,
    /// 右键菜单页状态文本（`{{ctx_menu_status}}` 绑定）：弹菜单/选中项/多组件右键回显
    pub ctx_menu_status: String,
    /// Input 页 @keydown 按键状态（`{{key_status}}` 绑定，组合键显示 Ctrl+/Shift+/Alt+ 前缀）
    pub key_status: String,
    /// 键盘事件页：@keydown 最近一次按下键（`{{kb_down_status}}` 绑定）
    pub kb_down_status: String,
    /// 键盘事件页：@keyup 最近一次松开键（`{{kb_up_status}}` 绑定，与 keydown 同编码对比）
    pub kb_up_status: String,
    /// 键盘事件页：组合键命中判定（`{{kb_hint}}` 绑定）
    pub kb_hint: String,
    /// 全局快捷键页：最近一次命中的应用内全局快捷键（`{{global_key_status}}` 绑定）。
    /// 无论焦点在哪个组件（甚至无输入框聚焦）都会更新，体现“全局”与聚焦无关。
    pub global_key_status: String,
    /// 首次渲染后置位：把 content_slot 初始内容切到「总览」片段并高亮左侧第 0 项，
    /// 使启动首屏与点击「总览」完全一致（内联默认内容仅作首帧占位，随即被片段替换）。
    pub overview_booted: bool,
    /// 当前已展示的分类页索引（= PAGES 下标，0=总览）。用于 `apply_category` 对
    /// 「重复点选中同一分类」去重：List 的 @click 每次点击都会触发（不同于 Tab/Radio 只在
    /// 索引变化时发事件），快速连点会排队多条 UpdateRegion、反复整树重建 content_slot。
    /// 据此在页码未变时直接 return，从源头消除多余重建。
    pub current_page: usize,

    // ===== 折叠进来的属性验证页状态（layout_justify / flex_wrap 为纯静态、无字段）=====
    /// text_overflow 片段：measure_text 读数回显（`{{to_measure_reading}}`），进入该页时经宿主计算一次。
    pub to_measure_reading: String,
    /// stack_layout 片段：绑定档 `current: {{sl_page}}` 当前页下标。
    pub sl_page: i32,
    /// stack_layout 片段：状态回显（`{{sl_status}}`）。
    pub sl_status: String,
    /// state_machine 片段：① 折叠卡命名态 `expanded` 的 `when` 源（`{{sm_expanded}}`）。
    pub sm_expanded: bool,
    /// state_machine 片段：② 隐式动画面板背景（`{{sm_panel_bg}}`）。
    pub sm_panel_bg: String,
    /// state_machine 片段：③ V5 冲突演示宿主背景（`{{sm_conflict_bg}}`）。
    pub sm_conflict_bg: String,
    /// state_machine 片段：③ warn 命名态 `when` 源（`{{sm_show_conflict}}`）。
    pub sm_show_conflict: bool,
    /// state_machine 片段：状态回显（`{{sm_status}}`）。
    pub sm_status: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AllComponents {
    /// 视图创建：初始化分类项与各组件演示数据
    async fn on_create(&mut self) {
        debug!("[AllComponents] View created, initializing data...");

        // 折叠进来的属性验证页初值（stack_layout / state_machine / text_overflow）。
        self.sl_page = 0;
        self.sl_status = "（当前页 0：只渲染第 0 页，其余页不建控件）".to_string();
        self.sm_expanded = false;
        self.sm_panel_bg = "#dbeafe".to_string();
        self.sm_conflict_bg = "#dbeafe".to_string();
        self.sm_show_conflict = false;
        self.sm_status = "（初始：collapsed · panel=A · 未触发 V5）".to_string();
        self.refresh_text_overflow_measure();

        // 注册表格「单元格合并」span-method（table.ui 中 `span-method: "arraySpanMethod"` 按名引用）
        register_table_span_method("arraySpanMethod", array_span_method);
        // 注册表格「单行自定义样式」回调（table.ui 中 `row-style: "acRowStyle"` 按名引用）
        register_table_row_style("acRowStyle", ac_row_style);

        // 分类项顺序 == PAGES 顺序（共 51 页）；每项带一枚图标（assets/image 下的图片），
        // 经模板 `Image { src: "{{icon}}" }` 渲染在名称前（无对应图片的分类复用相近图标）。
        for (icon, title) in [
            ("assets/image/总览.png", "总览 Overview"),
            ("assets/image/按钮.png", "按钮 Button"),
            ("assets/image/标签.png", "标签 Label"),
            ("assets/image/链接.png", "链接 Link"),
            ("assets/image/输入框.png", "输入框 Input"),
            ("assets/image/多行文本.png", "多行文本 TextArea"),
            ("assets/image/选择控件.png", "选择控件 Check/Switch/Radio"),
            ("assets/image/下拉选择.png", "下拉选择 Select"),
            ("assets/image/滑块.png", "滑块 Slider"),
            ("assets/image/加载.png", "进度与加载 Progress/Loading"),
            ("assets/image/图片.png", "图片 Image"),
            ("assets/image/二维码.png", "二维码/条码 QrCode"),
            ("assets/image/徽标-copy.png", "徽标 Badge"),
            ("assets/image/分隔符-copy.png", "分隔/分栏 Divider/Splitter"),
            ("assets/image/符号-折叠面板.png", "折叠面板 Collapse"),
            ("assets/image/列表.png", "列表与树 List/Tree"),
            ("assets/image/表格.png", "表格 Table"),
            ("assets/image/表格.png", "分页表格 Paged Table"),
            ("assets/image/标签页.png", "标签页 Tab"),
            ("assets/image/日历.png", "日期/日历 DatePicker"),
            ("assets/image/文字提示.png", "文字提示 Tooltip"),
            ("assets/image/画布.png", "画布 Canvas"),
            ("assets/image/图表.png", "图表 Chart"),
            ("assets/image/网格布局.png", "网格布局 GridLayout"),
            ("assets/image/通知.png", "弹窗与通知 Dialog/Popup"),
            ("assets/image/轮播图.png", "轮播 Carousel"),
            ("assets/image/表单.png", "表单 Form"),
            ("assets/image/嵌套.png", "嵌套滚动 ScrollView"),
            ("assets/image/语音视频.png", "音视频 Audio/Video"),
            ("assets/image/动画.png", "动画 Animation"),
            ("assets/image/面包屑设置.png", "面包屑/步骤条 Breadcrumb/Steps"),
            ("assets/image/工具栏.png", "菜单/工具栏 Menu/Tool"),
            ("assets/image/上传.png", "上传 Upload"),
            ("assets/image/通知.png", "专用对话框 Dialogs"),
            ("assets/image/三维曲面图.png", "曲面 Surface"),
            ("assets/image/遮罩.png", "遮罩 Mask"),
            ("assets/image/page,分页,多页,多标签.png", "分页 Pagination"),
            ("assets/image/颜色选择.png", "颜色选择 ColorPicker"),
            ("assets/image/级联选择.png", "级联选择 Cascader"),
            ("assets/image/右键菜单.png", "右键菜单 ContextMenu"),
            ("assets/image/有线键盘.png", "键盘事件 Keyboard"),
            ("assets/image/级联选择.png", "下拉树选择 TreeSelect"),
            ("assets/image/三维曲面图.png", "三维场景 Scene3D"),
            ("assets/image/动画.png", "路径动画 PathAnimation"),
            ("assets/image/网格布局.png", "路径布局 PathLayout"),
            ("assets/image/列表.png", "滑动操作 SwipeLayout"),
            ("assets/image/动画.png", "行为联动 BehaviorAnimation"),
            ("assets/image/徽标-copy.png", "悬浮按钮 SpeedDial"),
            ("assets/image/遮罩.png", "悬浮窗 FloatLayout"),
            ("assets/image/遮罩.png", "侧滑抽屉 Drawer"),
            ("assets/image/多行文本.png", "代码编辑器 Code"),
            ("assets/image/下拉选择.png", "下拉菜单 Dropdown"),
            ("assets/image/网格布局.png", "分布与对齐 justify/gravity"),
            ("assets/image/列表.png", "换行 flex-wrap"),
            ("assets/image/标签.png", "文本溢出 elide/测量"),
            ("assets/image/嵌套.png", "叠放 StackLayout"),
            ("assets/image/列表.png", "自绘容器对齐"),
            ("assets/image/动画.png", "状态机/隐式动画"),
        ] {
            self.categories.push(ComponentItem::new(icon, title));
        }
        self.side_items = self.categories.iter().enumerate()
            .map(|(i, c)| SideItem::new(i, c)).collect();
        self.side_active = 0;
        self.side_hover = -1;
        self.active_tile = String::new();
        self.active_skin = match skin_store::current() {
            Skin::Blue => 0,
            Skin::Green => 1,
            Skin::Purple => 2,
        };

        // Select 选项
        self.options.push(AcOption::new("1", "选项 A"));
        self.options.push(AcOption::new("2", "选项 B"));
        self.options.push(AcOption::new("3", "选项 C"));

        // 表单「性别」下拉选项
        self.gender_options.push(AcOption::new("male", "男"));
        self.gender_options.push(AcOption::new("female", "女"));

        // 表单「爱好」多选下拉选项
        self.hobby_options.push(AcOption::new("reading", "阅读"));
        self.hobby_options.push(AcOption::new("sports", "运动"));
        self.hobby_options.push(AcOption::new("music", "音乐"));
        self.hobby_options.push(AcOption::new("travel", "旅游"));
        self.hobby_options.push(AcOption::new("coding", "编程"));

        // 「下拉选择」页可用性演示：两个模型侧置为不可选（绑定路径），两个可选
        self.limited_options.push(AcOption::new("economy", "经济舱"));
        self.limited_options.push(AcOption::with_disabled("premium", "超级经济舱（已满）", true));
        self.limited_options.push(AcOption::new("business", "商务舱"));
        self.limited_options.push(AcOption::with_disabled("first", "头等舱（未开放）", true));

        // List 演示数据
        for n in ["Apple", "Banana", "Cherry", "Date", "Elderberry"] {
            self.list_data.push(AcListItem::new(n));
        }

        // GridView 演示数据：200 条 ⇒ 屏上永远只有个位数格子被遍历
        //（区间取自 `visible_cell_range`，滚到底也只是平移，不随条数线性变贵）。
        for i in 0..200usize {
            self.grid_data.push(AcListItem::new(&format!("单元 {}", i + 1)));
        }

        // 排序 / 过滤代理演示数据：**源序刻意打乱**且不按拼音排列——按下「升序 / 降序」
        // 或敲关键词时，动的只是那张 `视图行 → 源下标` 映射表，这个 Vec 全程一字不改；
        // 于是 @click 报的 index 仍等于它在这里的位置（这正是 Roadmap 判据 5 要钉的口径）。
        for n in [
            "葡萄", "苹果", "樱桃", "香蕉", "枇杷", "橙子", "蓝莓", "芒果",
            "杏子", "火龙果", "柚子", "杨梅", "山竹", "荔枝", "木瓜", "石榴",
            "凤梨", "椰青", "提子", "李子", "桃子", "西瓜", "哈密瓜", "柿子",
        ] {
            self.proxy_data.push(AcListItem::new(n));
        }
        // 初始态由 DSL 的 `sort-by: "value"` / `sort-order: "asc"` 决定（未过滤 = 全量 24 行）。
        self.proxy_status = "源 24 条 · 按 value 升序（写在 DSL 上）· 未过滤".to_string();

        // 拖拽重排演示数据：行序可拖，拖完由框架回写模型（无需应用侧 `@drop` 手写）
        for n in ["拖我换位 · Row 1", "拖我换位 · Row 2", "拖我换位 · Row 3", "拖我换位 · Row 4"] {
            self.dnd_list_data.push(AcListItem::new(n));
        }
        self.dnd_tree_data = vec![
            AcTreeData::new(1, "根节点 Alpha（可拖）").with_children(vec![
                AcTreeData::new(11, "子节点（可拖出成根，也能再拖回行中间）"),
                AcTreeData::new(12, "子节点（可拖出成根，也能再拖回行中间）"),
            ]),
            AcTreeData::new(2, "根节点 Bravo（可拖）"),
            AcTreeData::new(3, "根节点 Charlie（可拖）"),
            AcTreeData::new(4, "根节点 Delta（可拖）"),
        ];
        for (name, age, city, status) in [
            ("张三", 28, "北京", "在职"),
            ("李四", 35, "上海", "在职"),
            ("王五", 22, "深圳", "离职"),
            ("赵六", 41, "杭州", "在职"),
        ] {
            self.dnd_table_data.push(AcTableData::new(name, age, city, status));
        }

        // 跨组件拖放演示数据（模拟项目文件树：拖到右侧 Tab 即打开 / 分屏打开）
        self.c2_tree_data = vec![
            AcTreeData::new(1, "src").with_children(vec![
                AcTreeData::new(11, "main.rs"),
                AcTreeData::new(12, "view.ui"),
            ]),
            AcTreeData::new(2, "Cargo.toml"),
            AcTreeData::new(3, "README.md"),
        ];

        // Tree 演示数据（节点图标：同一层各节点可用不同图片，均取自 assets/image 下的图）
        // `badge` 是行模板内 `Image { src: "{{badge}}" }` 的图源：逐行不同图、空串那行不画。
        self.tree_data = AcTreeData::new(1, "根节点")
            .with_icon("assets/image/yingwu.png")
            .with_badge("assets/image/m91_pill.png")
            .with_children(vec![
                AcTreeData::new(2, "子节点 A")
                    .with_icon("assets/image/a.jpg")
                    .with_badge("assets/image/标签.png")
                    .with_children(vec![
                        AcTreeData::new(4, "叶子 A-1").with_icon("assets/image/b.png"),
                        AcTreeData::new(5, "叶子 A-2").with_icon("assets/image/yingwu.png"),
                    ]),
                AcTreeData::new(3, "子节点 B").with_icon("assets/image/b.png"),
            ]);

        // Cascader 演示数据：省 → 市 → 区 三级级联（北京/上海为两级分支，演示不同深度）
        self.cascade_data = vec![
            AcCascadeData::new(1, "浙江")
                .with_children(vec![
                    AcCascadeData::new(11, "杭州")
                        .with_children(vec![
                            AcCascadeData::new(111, "西湖区"),
                            AcCascadeData::new(112, "拱墅区"),
                            AcCascadeData::new(113, "余杭区"),
                            AcCascadeData::new(114, "临平区"),
                            AcCascadeData::new(115, "滨江区"),
                        ]),
                    AcCascadeData::new(12, "宁波")
                        .with_children(vec![
                            AcCascadeData::new(121, "鄞州区"),
                            AcCascadeData::new(122, "镇海区"),
                        ]),
                ]),
            AcCascadeData::new(2, "江苏")
                .with_children(vec![
                    AcCascadeData::new(21, "南京")
                        .with_children(vec![
                            AcCascadeData::new(211, "玄武区"),
                            AcCascadeData::new(212, "秦淮区"),
                        ]),
                    AcCascadeData::new(22, "苏州")
                        .with_children(vec![
                            AcCascadeData::new(221, "金鸡湖"),
                            AcCascadeData::new(222, "姑苏区"),
                        ]),
                ]),
            AcCascadeData::new(3, "安徽")
                .with_children(vec![
                    AcCascadeData::new(31, "合肥")
                        .with_children(vec![
                            AcCascadeData::new(311, "蜀山区"),
                            AcCascadeData::new(312, "包河区"),
                        ]),
                    AcCascadeData::new(32, "芜湖")
                        .with_children(vec![AcCascadeData::new(321, "镜湖区")]),
                ]),
            AcCascadeData::new(4, "北京")
                .with_children(vec![
                    AcCascadeData::new(41, "朝阳区"),
                    AcCascadeData::new(42, "海淀区"),
                ]),
            AcCascadeData::new(5, "上海")
                .with_children(vec![
                    AcCascadeData::new(51, "浦东新区"),
                    AcCascadeData::new(52, "黄浦区"),
                ]),
        ];

        // TreeSelect 演示数据：公司 → 部门 → 小组（可勾选树，勾选叶子即时生效；复用 AcTreeData 结构）
        self.dept_tree = vec![
            AcTreeData::new(1, "总公司")
                .with_children(vec![
                    AcTreeData::new(11, "技术部")
                        .with_children(vec![
                            AcTreeData::new(111, "前端组"),
                            AcTreeData::new(112, "后端组"),
                            AcTreeData::new(113, "测试组"),
                        ]),
                    AcTreeData::new(12, "市场部")
                        .with_children(vec![
                            AcTreeData::new(121, "华东区"),
                            AcTreeData::new(122, "华南区"),
                        ]),
                    AcTreeData::new(13, "行政部"),
                ]),
        ];
        self.tree_select_status = "（尚未选择）".to_string();

        // Table 演示数据
        self.table_data.push(AcTableData::new("张三", 28, "北京", "在职"));
        self.table_data.push(AcTableData::new("李四", 35, "北京", "在职"));
        self.table_data.push(AcTableData::new("王五", 22, "上海", "离职"));
        self.table_data.push(AcTableData::new("赵六", 41, "上海", "在职"));
        self.table_data.push(AcTableData::new("孙七", 30, "深圳", "在职"));
        self.table_data.push(AcTableData::new("周八", 26, "深圳", "休假"));
        self.table_data.push(AcTableData::new("吴九", 33, "南京", "离职"));
        self.table_data.push(AcTableData::new("郑十", 29, "武汉", "在职"));

        // 自定义列样式演示：日期列(图标+文本)、姓名/状态列(标签)、操作列(编辑/删除按钮)
        self.styled_data.push(AcStyledData::new("assets/image/日历.png", "2024-05-01", "王小虎", "在职"));
        self.styled_data.push(AcStyledData::new("assets/image/日历.png", "2024-05-02", "李大龙", "离职"));
        self.styled_data.push(AcStyledData::new("assets/image/日历.png", "2024-05-03", "张三明", "休假"));
        self.styled_data.push(AcStyledData::new("assets/image/日历.png", "2024-05-04", "赵子龙", "在职"));

        // 横向滚动 + 锁定列演示：十列数据，列总宽（见 table.ui 各 Column width）远大于表格宽度，
        // 故条带底部出现横向滚动条；姓名列 fixed: "left"、操作列 fixed: "right" 在滚动时保持钉住。
        for (name, age, dept, position, city, phone, email, entry, performance, status) in [
            ("张三", 28, "研发部", "前端工程师", "北京", "138-0000-1001", "zhangsan@huiyu.com", "2019-03-01", "A", "在职"),
            ("李四", 35, "研发部", "后端工程师", "北京", "138-0000-1002", "lisi@huiyu.com", "2016-07-15", "B+", "在职"),
            ("王五", 22, "测试部", "测试工程师", "上海", "138-0000-1003", "wangwu@huiyu.com", "2022-06-20", "B", "离职"),
            ("赵六", 41, "产品部", "产品经理", "上海", "138-0000-1004", "zhaoliu@huiyu.com", "2012-02-08", "A+", "在职"),
            ("孙七", 30, "设计部", "UI 设计师", "深圳", "138-0000-1005", "sunqi@huiyu.com", "2020-11-11", "B+", "在职"),
            ("周八", 26, "市场部", "市场运营", "深圳", "138-0000-1006", "zhouba@huiyu.com", "2021-09-06", "B", "休假"),
            ("吴九", 33, "运维部", "运维工程师", "南京", "138-0000-1007", "wujiu@huiyu.com", "2015-04-19", "A", "离职"),
            ("郑十", 29, "研发部", "客户端工程师", "武汉", "138-0000-1008", "zhengshi@huiyu.com", "2019-12-02", "B+", "在职"),
        ] {
            self.wide_data.push(AcWideData::new(
                name, age, dept, position, city, phone, email, entry, performance, status,
            ));
        }

        // 多级树形数据演示（tree: true + expand-all: true）：三级组织架构，
        // 首列绘制 ▾/▸ 箭头与缩进，点箭头或选中行首列左侧区域切换展开/折叠。
        self.tree_table_data = vec![
            AcTableTreeNode::new("技术中心", "王总", 42, vec![
                AcTableTreeNode::new("前端组", "李工", 12, vec![
                    AcTableTreeNode::new("基础平台", "张三", 5, vec![]),
                    AcTableTreeNode::new("业务开发", "李四", 7, vec![]),
                ]),
                AcTableTreeNode::new("后端组", "赵工", 18, vec![
                    AcTableTreeNode::new("网关服务", "王五", 6, vec![]),
                    AcTableTreeNode::new("存储服务", "赵六", 8, vec![]),
                ]),
            ]),
            AcTableTreeNode::new("市场中心", "孙总", 15, vec![
                AcTableTreeNode::new("华东区", "孙七", 8, vec![]),
                AcTableTreeNode::new("华南区", "周八", 7, vec![]),
            ]),
            AcTableTreeNode::new("职能中心", "吴总", 9, vec![]),
        ];

        // 分页演示数据源：30 条员工（全量常驻 paged_all_data，翻页只切片；
        // paged_total 支持 25↔30 切换演示「末页不满一屏：滚动条消失、从首条渲染」）
        const PAGED_CITIES: [&str; 5] = ["北京", "上海", "深圳", "杭州", "成都"];
        const PAGED_STATUS: [&str; 3] = ["在职", "休假", "离职"];
        for i in 0..30usize {
            self.paged_all_data.push(AcTableData::new(
                &format!("员工 {:02}", i + 1),
                22 + (i % 25) as u32,
                PAGED_CITIES[i % 5],
                PAGED_STATUS[i % 3],
            ));
        }
        self.paged_total = 30;
        self.paged_page_size = 10;
        self.paged_current = 1;
        self.paged_toggle_text = "切到 25 条（末页 5 条不满屏）".to_string();
        self.repage();

        self.badge_count = "0".to_string();
        self.canvas_dirty = false;
        self.surface_dirty = false;
        self.overview_booted = false;
        self.current_page = 0;
        self.canvas_win_w = 0.0;
        self.canvas_win_h = 0.0;
        self.surface_win_w = 0.0;
        self.surface_win_h = 0.0;
        self.audio_status = "就绪".to_string();
        self.video_status = "尚未选择视频".to_string();
        self.frame_count = 0;
        self.timer_count = 0;
        self.cron_count = 0;
        self.file_status = "尚未选择文件".to_string();
        self.dlg_name = String::new();
        self.dlg_enabled = false;
        self.float_name = String::new();
        self.float_checked = false;
        self.float_shown = false;
        self.float_visible_status = "悬浮窗：隐藏".to_string();
        self.menu_toolbar_status = "未触发".to_string();
        self.table_scroll_status = "（点下方按钮试用程序化滚动定位 API）".to_string();
        self.table_select_status = "（表已按 DSL `selected-row: 1` 选中第 2 行，点下方按钮改选）".to_string();
        self.dnd_drop_status = "（把文件从资源管理器拖进本区域松手试试）".to_string();
        self.c2_open_status = "（把左侧树节点拖到右侧标签页试试：四缘=分屏打开）".to_string();
        self.speed_dial_status = "未触发".to_string();
        self.dropdown_status = "未触发".to_string();
        self.speed_dial_shown = false;
        self.drawer_name = String::new();
        self.drawer_enabled = true;
        self.drawer_status = "未打开（点「打开抽屉」）".to_string();
        self.menu_dyn_count = 0;
        self.ctx_dyn_count = 0;
        self.ctx_status = "尚未触发右键（在「标签 Label」页右键蓝色标签体验 @contextmenu）".to_string();
        self.ctx_menu_status = "尚未触发（在上方蓝色区域右键弹出菜单）".to_string();
        self.key_status = "未在输入框中按键".to_string();
        self.kb_down_status = "（等待按下）".to_string();
        self.kb_up_status = "（等待松开）".to_string();
        self.kb_hint = "聚焦输入框后按组合键".to_string();
        self.global_key_status = "（尚未触发全局快捷键）".to_string();

        // 编程式注册一条应用内全局快捷键：无论焦点在哪，按下 Ctrl+Alt+g 都会调用
        // 本视图的 on_global_prog 回调（与 DSL @globalkeydown 同效，无需在任何组件上声明事件）。
        global_api::register_global_shortcut("Ctrl+Alt+g", "on_global_prog");
    }

    /// 每次脏渲染收尾：兼顾两条重绘触发路径。
    /// 1) **片段就绪**：切到画布/曲面页时置 dirty 标志，update_region 消息在回调返回后才处理，
    ///    故 Canvas/Surface 要到片段重建后的渲染收尾才存在，绘制命中才复位标志，避免过早清空导致空白。
    /// 2) **resize 重绘**：窗口最大化/拖拽会经 handle_window_resize 整树重建、清空画布 shapes；
    ///    而这些画布是固定尺寸（`canvas.width/height` 不随窗口变），只能靠**窗口尺寸变化**识别 resize。
    ///    命中画布/曲面页时 paint_all 返回 true 才重绘并刷新尺寸快照；不在该页时 paint_all 返回 false，
    ///    不产生任何重绘，快照滞后也无妨（回到该页会经路径 1 重新绘制并刷新快照）。
    async fn on_update(&mut self) {
        let win = global_api::get_current_view_size();

        // 画布：片段就绪 或 窗口尺寸变化（resize 重建清空）→ 重绘
        let canvas_resize = win
            .is_some_and(|(w, h)| (w - self.canvas_win_w).abs() > 0.5 || (h - self.canvas_win_h).abs() > 0.5);
        if (self.canvas_dirty || canvas_resize) && AcCanvas::paint_all() {
            self.canvas_dirty = false;
            if let Some((w, h)) = win {
                self.canvas_win_w = w;
                self.canvas_win_h = h;
            }
            global_api::get_instance().request_redraw();
        }

        // 曲面：同理。额外并入「实际缓冲仍为空」的只读探测 any_surface_blank()：连续快速点击
        // 「曲面」会排队多条 UpdateRegion、每次都重建出全新空白曲面，而 surface_dirty 会被第一条消息的
        // 渲染提前消耗（置 false），使后续重建的空白曲面因脏标记已清、窗口尺寸又未变（surface_resize=false）
        // 而不再补绘（表现为波形空白、只有点按钮才重画）。只看实际缓冲状态即可无论消息多少都自愈。
        let surface_resize = win
            .is_some_and(|(w, h)| (w - self.surface_win_w).abs() > 0.5 || (h - self.surface_win_h).abs() > 0.5);
        if (self.surface_dirty || surface_resize || global_api::any_surface_blank()) && AcSurface::paint_all() {
            self.surface_dirty = false;
            if let Some((w, h)) = win {
                self.surface_win_w = w;
                self.surface_win_h = h;
            }
            global_api::get_instance().request_redraw();
        }

        // SpeedDial 显隐不在此处理：已由 `visible: {{speed_dial_shown}}` 声明式绑定接管，
        // 切页时 apply_category 只改该字段，框架在绑定重放中按状态跃变自动注册/注销 Overlay。
    }

    /// 左侧分类点选：经 update_region 局部重建右侧 content_slot 子树（单层 ScrollView，
    /// 内部完整支持点击/悬停/聚焦/输入；片段内 {{}} 绑定在重建后由框架重新推送数据）。
    #[callback]
    async fn on_select_category(&mut self, index: usize, _item_value: value::ItemValue<ComponentItem>) {
        self.apply_category(index);
    }

    /// 左侧组件目录 Repeater 的整卡点击：经 idx 反查当前行下标，复用 apply_category。
    #[callback]
    async fn on_select_side_item(&mut self, event: &Event) {
        if let Some(idx) = global_api::repeater_item_field(event.widget_id, "idx")
            && let Ok(i) = idx.parse::<usize>() {
                self.apply_category(i);
            }
    }

    /// 组件目录项悬停进入/离开：驱动 `side_hover` 的浅灰悬停底色。
    #[callback]
    async fn side_enter(&mut self, event: &Event) {
        if let Some(idx) = global_api::repeater_item_field(event.widget_id, "idx")
            && let Ok(i) = idx.parse::<i32>() {
                self.side_hover = i;
            }
    }

    #[callback]
    async fn side_leave(&mut self, _event: &Event) {
        self.side_hover = -1;
    }

    /// 总览页条目点选：按钮文字（=分类标题，选中态可能带 `● ` 前缀）经 item_data 传入，
    /// 据此在 categories 中定位对应索引，再复用 apply_category —— 与点击左侧菜单效果完全一致。
    #[callback]
    async fn on_overview_jump(&mut self, title: String) {
        let title = title.strip_prefix("● ").unwrap_or(&title);
        debug!("[AllComponents] overview jump -> {:?}", title);
        if let Some(idx) = self.categories.iter().position(|c| c.value == title) {
            self.apply_category(idx);
        }
    }

    /// 切换分类的共享实现：置模型字段（画布/曲面脏标记、SpeedDial 显隐）→ update_region 重建 content_slot
    /// 命令式同步左侧 List 高亮。浮层显隐不在这里直接调用，而是交给 `visible` 绑定同步。
    fn apply_category(&mut self, index: usize) {
        // 去重：List 的 @click 每次点击都触发（不同于 Tab/Radio 只在索引变化时发事件），
        // 重复点当前已展示的分类时，无需再 update_region 整树重建 content_slot（快速连点
        // 会排队多条 UpdateRegion、反复重建）。页码未变则直接返回。
        if index == self.current_page {
            debug!("[AllComponents] select category {} unchanged, skip rebuild", index);
            return;
        }
        debug!("[AllComponents] select category {} -> {}", index, PAGES.get(index).copied().unwrap_or("?"));
        if PAGES.get(index).is_some() {
            self.current_page = index;
            if index == CANVAS_PAGE_INDEX {
                self.canvas_dirty = true;
            }
            if index == SURFACE_PAGE_INDEX {
                self.surface_dirty = true;
            }
            // SpeedDial 为 shell 根浮层（不随 content_slot 重建），其显隐由 `visible: {{speed_dial_shown}}`
            // 声明式绑定驱动：只改字段，随后的绑定重放会按状态跃变自动注册/注销三个 FAB 的常驻 Overlay
            // （UpdateRegion 消息在本回调返回后才处理，届时读到的是新值）。
            self.speed_dial_shown = PAGES.get(index).map(|p| *p == "ui/ac/speed_dial").unwrap_or(false);
            // Drawer 同为 shell 根浮层（遮罩覆盖全窗）：切页时一律收起并复位状态，
            // 避免它继续遮住其它分类页。
            global_api::hide_drawer_by_ui_name("ui/ac/all_components");
            self.drawer_status = "未打开（点「打开抽屉」）".to_string();
            // 切到折叠进来的属性验证页时复位其状态，避免残留上次交互态（片段重建后绑定按新值重推）。
            match PAGES[index] {
                "ui/ac/ac_stack_layout" => {
                    self.sl_page = 0;
                    self.sl_status = "（当前页 0：只渲染第 0 页，其余页不建控件）".to_string();
                }
                "ui/ac/ac_state_machine" => {
                    self.sm_expanded = false;
                    self.sm_panel_bg = "#dbeafe".to_string();
                    self.sm_conflict_bg = "#dbeafe".to_string();
                    self.sm_show_conflict = false;
                    self.sm_status = "（初始：collapsed · panel=A · 未触发 V5）".to_string();
                }
                "ui/ac/ac_text_overflow" => self.refresh_text_overflow_measure(),
                _ => {}
            }
            // 同步侧栏选中态与总览页高亮磁贴（若该分类在总览里有磁贴，则同步点亮圆点）
            self.side_active = index as i32;
            let title = self.categories.get(index).map(|c| c.value.clone()).unwrap_or_default();
            self.active_tile = if OVERVIEW_TITLES.contains(&title.as_str()) { title } else { String::new() };
            global_api::get_instance().update_region_from_view("content_slot", PAGES[index]);
        }
    }

    /// 首次渲染：content_slot 的首帧默认内容已由 `Include` 内联「总览」片段（编译期展开烤入），
    /// 首屏即完整呈现，**无需**再 `update_region` 换入总览；侧栏高亮由 `side_active` 的声明式绑定驱动。
    async fn on_render(&mut self) {
        if !self.overview_booted {
            self.overview_booted = true;
            self.side_active = 0;
        }
    }

    /// 返回首页（回到启动时的首页 ac/launcher）：复用当前窗口原地替换，不新建窗口
    #[callback]
    pub async fn goto_examples_home(&mut self) {
        debug!("[AllComponents] Button[返回首页] @click -> goto_examples_home");
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 顶栏换肤条（与启动中心共用 common/theme_switch_bar.ui）：三套皮肤色板即时切换。
    #[callback]
    pub async fn skin_blue(&mut self) {
        self.active_skin = 0;
        skin_store::apply(Skin::Blue);
    }

    #[callback]
    pub async fn skin_green(&mut self) {
        self.active_skin = 1;
        skin_store::apply(Skin::Green);
    }

    #[callback]
    pub async fn skin_purple(&mut self) {
        self.active_skin = 2;
        skin_store::apply(Skin::Purple);
    }

    /// 「画布」页按钮：手动重绘全部示例画布（实现在 AcCanvas::paint_all）。
    /// paint_all 内部经 `update_all_canvases` 标脏并登记需全量渲染，回调后框架自动重绘，无需手动 request_redraw。
    #[callback]
    async fn draw_demo_canvas(&mut self) {
        if AcCanvas::paint_all() {
            self.canvas_dirty = false;
        }
    }

    /// 「曲面」页按钮：手动重新提交全部示例曲面帧（实现在 AcSurface::paint_all）。
    /// paint_all 内部经 `update_all_surfaces` 标脏并登记需全量渲染，回调后框架自动重绘，无需手动 request_redraw。
    #[callback]
    async fn draw_demo_surface(&mut self) {
        if AcSurface::paint_all() {
            self.surface_dirty = false;
        }
    }

    // ===== 折叠自独立属性验证页的宿主回调 / 助手（片段 @click 与 {{}} 均解析到本宿主）=====
    /// text_overflow 片段：用 `measure_text` 门面量一段样本文本，把读数写进 `{{to_measure_reading}}`。
    /// 口径与片段里那段 max-lines/multiline 演示一致（12px、行高 16、宽 380px），布局侧启发式估算。
    fn refresh_text_overflow_measure(&mut self) {
        const SAMPLE: &str = "这是一段较长的说明文字，用来演示 measure_text 与 max-lines 的口径；按固定宽折行后行数由估算给。";
        let max_width = 380.0;
        let line_height = 16.0;
        let style = MeasureStyle { font_size: 12.0, multiline: true, line_height, ..Default::default() };
        let (w, h) = measure_text(SAMPLE, &style, max_width);
        let lines = if line_height > 0.0 { (h / line_height).round() as i32 } else { 1 };
        self.to_measure_reading = format!(
            "measure_text(样本文本 {} 字, max_width={:.0}px, 行高={:.0}px) ⇒ 自然宽 w≈{:.0}px、估高 h≈{:.0}px（≈{} 行）。注：布局侧启发式估算，非像素级真机度量。",
            SAMPLE.chars().count(), max_width, line_height, w, h, lines,
        );
    }

    /// layout_selfdraw 片段：行模板子件点击探针（演示占位，让子件可被 `get_clicked_child` 读回落位）。
    #[callback]
    async fn selfdraw_probe(&mut self) { debug!("[AllComponents] selfdraw row child probe"); }

    /// stack_layout 片段：下一页（0→1→2→0 循环），演示 `current` 反应式切页。
    #[callback]
    async fn sl_next_page(&mut self) {
        self.sl_page = (self.sl_page + 1).rem_euclid(3);
        self.sl_status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.sl_page, self.sl_page);
    }
    /// stack_layout 片段：上一页（0→2→1→0 循环）。
    #[callback]
    async fn sl_prev_page(&mut self) {
        self.sl_page = (self.sl_page - 1).rem_euclid(3);
        self.sl_status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.sl_page, self.sl_page);
    }

    /// state_machine 片段：① 切换 expanded，驱动 `VisualState { when: {{sm_expanded}} }` 跃变。
    #[callback]
    async fn sm_toggle_expanded(&mut self) {
        self.sm_expanded = !self.sm_expanded;
        self.sm_status = format!(
            "① expanded = {} → VisualState 跃变至 {}（height + background-color 300ms ease-in-out 补间）",
            self.sm_expanded,
            if self.sm_expanded { "expanded 命名态" } else { "base 基态" },
        );
    }
    /// state_machine 片段：② 切换 panel_bg，ImplicitAnimation 拦截 set_widget_attr 起补间。
    #[callback]
    async fn sm_toggle_panel_bg(&mut self) {
        self.sm_panel_bg = if self.sm_panel_bg == "#dbeafe" { "#fef3c7".to_string() } else { "#dbeafe".to_string() };
        self.sm_status = format!("② panel_bg = {} → ImplicitAnimation 拦截 set_widget_attr 起 400ms ease-out 补间", self.sm_panel_bg);
    }
    /// state_machine 片段：③ 触发 V5 冲突，翻转 warn 命名态。
    #[callback]
    async fn sm_trigger_conflict(&mut self) {
        self.sm_show_conflict = !self.sm_show_conflict;
        self.sm_status = format!(
            "③ show_conflict = {} → 跃变到 warn：background-color 被绑定赢（V5 去重告警一次）、padding-left 未被绑定生效",
            self.sm_show_conflict,
        );
    }
    /// state_machine 片段：复位三态字段回初值。
    #[callback]
    async fn sm_reset_states(&mut self) {
        self.sm_expanded = false;
        self.sm_panel_bg = "#dbeafe".to_string();
        self.sm_conflict_bg = "#dbeafe".to_string();
        self.sm_show_conflict = false;
        self.sm_status = "已复位：collapsed · panel=A · 未触发 V5".to_string();
    }

    // ===== 组件交互回调（仅日志演示） =====
    #[callback]
    async fn on_button_click(&mut self) { debug!("[AllComponents] Button clicked"); }

    /// 「嵌套滚动」页程序化跳转按钮：对上方两个演示 ScrollView 分别调 `animate_scroll_to`，
    /// 左侧（scroll-easing 开）走 ease-out 缓动滑到位、右侧（scroll-easing 关）即时落位，
    /// 直观对比程序化滚动在两种配置下的手感差异。底部用一个足够大的偏移，由容器内部钳到最大滚动量。
    #[callback]
    async fn on_demo_scroll_top(&mut self) { Self::demo_scroll_both(0.0); }
    #[callback]
    async fn on_demo_scroll_mid(&mut self) { Self::demo_scroll_both(220.0); }
    #[callback]
    async fn on_demo_scroll_bottom(&mut self) { Self::demo_scroll_both(1e9); }

    /// 同时驱动左（渐进）/右（即时）两个演示 ScrollView 程序化跳到 `offset`。
    /// `with_scrollview_by_id` 命中即自动标脏宿主并重绘；动画的逐帧推进由宿主 ScrollView
    /// 的 tick 递归驱动（嵌套 SV 已常驻登记于 anim_children）。
    fn demo_scroll_both(offset: f32) {
        for id in ["demo_sv_easing", "demo_sv_instant"] {
            global_api::with_scrollview_by_id(id, move |sv| sv.animate_scroll_to(offset));
        }
    }

    /// SwipeLayout 动作按钮（条目滑开后点击「删除」）→ `@click`：组件已内置收起该行，
    /// 事件携带 item_index=被操作行索引、item_data=该行文本，据此执行删除/提示等业务逻辑。
    #[callback]
    async fn on_swipe_action(&mut self, event: &Event) {
        let idx = event.item_index.map(|i| i.to_string()).unwrap_or_default();
        let data = event.item_data.clone().unwrap_or_default();
        debug!("[AllComponents] SwipeLayout @click(删除) -> index={} text={:?}", idx, data);
        let msg = format!("点击删除：第 {} 项「{}」", idx, data);
        global_api::notification("SwipeLayout", &msg,
            huiyu_gui::core::component::widget::common::MessageType::Warning, 2200);
    }

    #[callback]
    async fn on_link_click(&mut self) { debug!("[AllComponents] Link clicked"); }

    #[callback]
    async fn on_input_change(&mut self, _event: &Event) { debug!("[AllComponents] Input changed"); }

    /// Input 聚焦时按回车 → `@confirm`（event.value=当前文本，无论文本是否变化都触发）
    #[callback]
    async fn on_input_confirm(&mut self, event: &Event) {
        let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
        debug!("[AllComponents] Input @confirm -> 回车提交: {:?}", text);
    }

    /// Input 聚焦时任意按键按下 → `@keydown`（event.value=按键名，含组合键前缀：
    /// 无修饰键为纯键名如 "a"/"Enter"；带修饰键编码为 "Ctrl+c"/"Shift+ArrowLeft"/"Ctrl+Alt+Delete"
    /// 形式，前缀顺序固定 Ctrl+Shift+Alt+，字母归一为小写）。可据此实现快捷键判定。
    #[callback]
    async fn on_input_keydown(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Input @keydown -> key={:?}", k);
        // 快捷键判定实例：直接对组合键名做字符串匹配（前缀顺序固定 Ctrl+Shift+Alt+）
        match k {
            "Ctrl+Enter" => {
                self.key_status = "快捷键 Ctrl+Enter → 提交".to_string();
                global_api::notification("快捷键", "Ctrl+Enter 提交",
                    huiyu_gui::core::component::widget::common::MessageType::Success, 2000);
            }
            "Ctrl+Shift+d" => {
                self.key_status = "三段组合键 Ctrl+Shift+D 触发".to_string();
                global_api::notification("快捷键", "Ctrl+Shift+D 三段组合键生效",
                    huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
            }
            "F2" => {
                self.key_status = "功能键快捷键 F2 触发".to_string();
                global_api::notification("快捷键", "F2 重命名快捷键",
                    huiyu_gui::core::component::widget::common::MessageType::Warning, 2000);
            }
            "Escape" => {
                self.key_status = "Escape 已捕获（可在此做关闭/取消逻辑）".to_string();
            }
            // 其余组合键（Ctrl+c/Shift+ArrowLeft 等）高亮回显，普通键仅显示键名
            _ => {
                let is_combo = k.starts_with("Ctrl+") || k.starts_with("Shift+") || k.starts_with("Alt+");
                self.key_status = if is_combo {
                    format!("组合键触发: {k}")
                } else {
                    format!("最近按键: {k}")
                };
            }
        }
    }

    /// Input 聚焦时松键 → `@keyup`（event.value=按键名，与 @keydown 同构的组合编码）。
    #[callback]
    async fn on_input_keyup(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Input @keyup -> key={:?}", k);
    }

    // ===== 键盘事件页（组合键 / 快捷键） =====
    /// 聚焦输入框按键 → `@keydown`：回显组合编码并对常见快捷键做命中判定。
    /// event.value 编码为 Ctrl+Shift+Alt+键名（前缀顺序固定、字母归一小写）。
    #[callback]
    async fn on_kb_keydown(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        debug!("[AllComponents] Keyboard @keydown -> key={:?}", k);
        self.kb_down_status = k.clone();
        self.kb_hint = match k.as_str() {
            "Ctrl+s" => "命中 Ctrl+S（保存）".to_string(),
            "Ctrl+Enter" => "命中 Ctrl+Enter（提交）".to_string(),
            "Ctrl+Shift+d" => "命中 Ctrl+Shift+D（三段组合键）".to_string(),
            "Alt+F4" => "命中 Alt+F4（关闭窗口）".to_string(),
            "Escape" => "命中 Escape（可在此做关闭/取消）".to_string(),
            "Ctrl+ArrowLeft" | "Ctrl+ArrowRight" | "Ctrl+ArrowUp" | "Ctrl+ArrowDown"
            | "Shift+ArrowLeft" | "Shift+ArrowRight" | "Shift+ArrowUp" | "Shift+ArrowDown"
            | "Ctrl+Home" | "Ctrl+End" | "Shift+Home" | "Shift+End" => {
                format!("命中编辑类组合键 {k}（方向/边界 + 修饰键）")
            }
            _ => {
                if k.starts_with("Ctrl+") || k.starts_with("Shift+") || k.starts_with("Alt+") {
                    format!("组合键 {k}（未绑定动作）")
                } else {
                    format!("普通键 {k}")
                }
            }
        };
    }

    /// 聚焦输入框松键 → `@keyup`：与 @keydown 同编码，用于松键对比/松键确认逻辑。
    #[callback]
    async fn on_kb_keyup(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        debug!("[AllComponents] Keyboard @keyup -> key={:?}", k);
        self.kb_up_status = k;
    }

    // ===== 应用内全局快捷键（与焦点无关） =====
    /// DSL 方式：声明在 shell 根容器上的 `@globalkeydown`，无论焦点在哪个组件（甚至
    /// 无输入框聚焦），只要窗口在前台收到按键都会进入本回调（event.value=组合编码）。
    /// 只对关心的组合键做处理，其余直接忽略，避免打字时频繁命中。
    #[callback]
    async fn on_global_key(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        match k.as_str() {
            "Ctrl+Shift+g" => {
                self.global_key_status = "命中全局快捷键 Ctrl+Shift+G（DSL @globalkeydown）".to_string();
                global_api::notification("全局快捷键", "Ctrl+Shift+G · 与焦点无关（DSL）",
                    huiyu_gui::core::component::widget::common::MessageType::Success, 2200);
            }
            "Ctrl+Shift+p" => {
                self.global_key_status = "命中全局快捷键 Ctrl+Shift+P（DSL @globalkeydown）".to_string();
                global_api::notification("全局快捷键", "Ctrl+Shift+P · 面板（DSL）",
                    huiyu_gui::core::component::widget::common::MessageType::Info, 2200);
            }
            // 其余按键：全局回调不处理（仅由具体输入框的 @keydown 响应）
            _ => {}
        }
    }

    /// 编程式方式：on_create 里经 WidgetFactory::register_global_shortcut("Ctrl+Alt+g", ...) 注册，
    /// 命中时框架直接回调本方法（event.value=组合编码），无需在 .ui 上声明任何事件。
    #[callback]
    async fn on_global_prog(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        debug!("[AllComponents] global shortcut (programmatic) -> key={:?}", k);
        self.global_key_status = "命中全局快捷键 Ctrl+Alt+G（编程式 register_global_shortcut）".to_string();
        global_api::notification("全局快捷键", "Ctrl+Alt+G · 与焦点无关（编程式 API）",
            huiyu_gui::core::component::widget::common::MessageType::Warning, 2200);
    }

    #[callback]
    async fn on_checkbox_change(&mut self) { debug!("[AllComponents] CheckBox changed"); }

    #[callback]
    async fn on_switch_change(&mut self) { debug!("[AllComponents] Switch toggled"); }

    #[callback]
    async fn on_select_change(&mut self, _event: &Event) { debug!("[AllComponents] Select changed"); }

    /// DatePicker / Calendar 的 `@change`：选中携日期串，点 × 清除携**空串**
    ///（只有开了 `clearable: true` 才可能收到空值）。清除时也弹通知，便于实机确认事件确实发出去了。
    #[callback]
    async fn on_date_clear(&mut self, event: &Event) {
        let v = event.value.as_ref().and_then(|x| x.as_str()).unwrap_or("").to_string();
        debug!("[AllComponents] Date @change -> {:?}", v);
        if v.is_empty() {
            global_api::notification("日期已清除", "@change 携空值（clearable）",
                huiyu_gui::core::component::widget::common::MessageType::Info, 1600);
        }
    }

    /// TreeSelect 勾选变化 → `@change`（event.value=选中叶子 id 以逗号连接）：回显到状态标签。
    #[callback]
    async fn on_tree_select_change(&mut self, event: &Event) {
        let v = event.value.as_ref().and_then(|x| x.as_str()).unwrap_or("").to_string();
        debug!("[AllComponents] TreeSelect @change -> {:?}", v);
        self.tree_select_status = if v.is_empty() {
            "（尚未选择）".to_string()
        } else {
            format!("已选 id: {v}")
        };
    }

    /// Tab 卡片式标签页：点击 × 关闭（组件已内置删除该页）→ 携带 item_index=被删索引、item_data=原标题
    #[callback]
    async fn on_tab_close(&mut self, event: &Event) {
        let idx = event.item_index.map(|i| i.to_string()).unwrap_or_default();
        debug!("[AllComponents] Tab @close -> index={} title={:?}", idx, event.item_data);
    }

    /// Tab 卡片式标签页：点击 + 新增（组件已内置追加并选中）→ 携带 item_index=新索引、item_data=新标题
    #[callback]
    async fn on_tab_add(&mut self, event: &Event) {
        let idx = event.item_index.map(|i| i.to_string()).unwrap_or_default();
        debug!("[AllComponents] Tab @add -> index={} title={:?}", idx, event.item_data);
    }

    ///  OS 文件拖放：桌面从资源管理器把文件拖进 `id="ac_drop_zone"` 区域松手，
    /// 框架合并一批 `DroppedFile` 后向声明了 `drop-target` 的落点派发 `@drop`。事件同时携
    /// 两种形态：`item_data`（换行拼接的路径文本）与 `item_data_any`（`Vec<String>`，优先取后者）。
    #[callback]
    async fn on_ac_file_drop(&mut self, event: &Event) {
        let files: Vec<String> = event
            .item_data_any
            .as_ref()
            .and_then(|a| a.downcast_ref::<Vec<String>>())
            .cloned()
            .or_else(|| {
                event
                    .item_data
                    .as_ref()
                    .map(|s| s.split('\n').filter(|p| !p.is_empty()).map(|p| p.to_string()).collect())
            })
            .unwrap_or_default();
        debug!("[AllComponents] OS 文件拖放 @drop -> {:?}", files);
        self.dnd_drop_status = if files.is_empty() {
            "已收到 @drop，但未带文件路径".to_string()
        } else {
            format!("拖入 {} 个文件：{}", files.len(), files.join("  |  "))
        };
    }

    ///  跨组件拖放打开：把左侧树节点拖到右侧 `ac_c2_tab`（`drop-target` + `@drop`）。
    ///
    /// 源（Tree）≠ 落点（Tab）→ 框架不自动接管，`Drop` 路由到落点、携被拖行的原结构体快照
    /// （可 downcast 回 [`AcTreeData`]）与 `value="x,y"` 落点坐标。应用侧两种语义一行完成：
    /// 先 `add_page` 追加新标签，再按 `drag_split_intent` 判内容区四缘（各 25%）——命中缘即
    /// `move_tab_to_split` 把新页拆入副栏（=分屏打开），落在标签条 / 中间区则仅普通打开并选中。
    #[callback]
    async fn on_ac_c2_open(&mut self, event: &Event) {
        use huiyu_gui::core::component::widget::tab::{SplitZone, TabControl};
        let title = event
            .item_data_any
            .as_ref()
            .and_then(|any| any.downcast_ref::<AcTreeData>())
            .map(|node| node.name.clone())
            .or_else(|| event.item_data.clone())
            .unwrap_or_default();
        if title.is_empty() {
            self.c2_open_status = "已收到 @drop，但未带树节点数据".to_string();
            return;
        }
        // 总线以 `value="x,y"` 携带释放坐标（见 DragCoordinator::build）
        let (x, y) = event
            .value
            .as_ref()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .map(|s| {
                let mut it = s.split(',');
                let px = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                let py = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                (px, py)
            })
            .unwrap_or((0.0, 0.0));
        let mut hit = false;
        let mut zone: Option<SplitZone> = None;
        let mut main_pages = 0usize;
        let mut split_pages = 0usize;
        global_api::with_tab_by_id("ac_c2_tab", |tab: &mut TabControl| {
            hit = true;
            // 四缘意图按当前几何求（加页不改内容区矩形）
            let intent = tab.drag_split_intent(x, y);
            let index = tab.add_page(&title);
            match intent {
                Some(z) if z != SplitZone::Center && tab.move_tab_to_split(index, z) => zone = Some(z),
                _ => tab.selected_index = index,
            }
            main_pages = tab.get_page_count();
            split_pages = tab.split_page_titles().len();
        });
        self.c2_open_status = if !hit {
            "未命中 id=ac_c2_tab 的 Tab（请确认在「标签页 Tab」分类页）".to_string()
        } else {
            match zone {
                Some(z) => format!(
                    "分屏打开「{}」→ 副栏（{:?}）：主栏 {} 页 / 副栏 {} 页（点副栏迷你标签上的 × 合回）",
                    title, z, main_pages, split_pages
                ),
                None => format!(
                    "新标签打开「{}」：主栏 {} 页（拖到内容区四缘可分屏打开）",
                    title, main_pages
                ),
            }
        };
    }

    /// TabTemplate 演示：按 DSL `id="tpl_tab"` 定位示例 Tab，运行时切换标签栏方位（tab_position）。
    /// 竖向(Left/Right)标签条以 `tab_height` 作为条带宽度、需较大值承载标题；横向(Top/Bottom)回归 36。
    /// `set_tab_position` 会失效各页内容缓存，令下一帧按新方位的内容区矩形重建，故方位切换即时生效。
    fn apply_tab_position(&mut self, pos: TabPosition, vertical: bool) {
        // 按当前视图 id 精确定位：规避多视图 Include 同名 id / 导航残留旧视图命中错视图，
        // 取不到当前视图 id 时回退到遍历所有视图的首命中版。
        let apply = move |tab: &mut huiyu_gui::core::component::widget::tab::TabControl| {
            tab.tab_height = if vertical { 110.0 } else { 36.0 };
            tab.set_tab_position(pos);
        };
        let hit = match global_api::get_current_view_id() {
            Some(vid) => global_api::with_tab_by_id_in_view(vid, "tpl_tab", apply),
            None => global_api::with_tab_by_id("tpl_tab", apply),
        };
        global_api::notification("tab_position", &format!("切换方位，with_tab_by_id 命中={}", hit),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    /// 切换标签栏到「上方」
    #[callback]
    async fn on_tab_pos_top(&mut self) { self.apply_tab_position(TabPosition::Top, false); }
    /// 切换标签栏到「下方」
    #[callback]
    async fn on_tab_pos_bottom(&mut self) { self.apply_tab_position(TabPosition::Bottom, false); }
    /// 切换标签栏到「左侧」
    #[callback]
    async fn on_tab_pos_left(&mut self) { self.apply_tab_position(TabPosition::Left, true); }
    /// 切换标签栏到「右侧」
    #[callback]
    async fn on_tab_pos_right(&mut self) { self.apply_tab_position(TabPosition::Right, true); }

    #[callback]
    async fn on_slider_change(&mut self, _event: &Event) { debug!("[AllComponents] Slider changed"); }

    #[callback]
    async fn on_slider_input(&mut self, event: &Event) {
        // 区间模式载荷为 Array([下界, 上界])；单值模式为标量 F32
        if let Some(arr) = event.value.as_ref().and_then(|x| x.as_array()) {
            let lo = arr.first().and_then(|v| v.as_f32()).unwrap_or(0.0);
            let hi = arr.get(1).and_then(|v| v.as_f32()).unwrap_or(0.0);
            debug!("[AllComponents] Slider range input: [{}, {}]", lo, hi);
        } else {
            let v = event.value.as_ref().and_then(|x| x.as_f32()).unwrap_or(0.0);
            debug!("[AllComponents] Slider input: {}", v);
        }
    }

    #[callback]
    async fn on_badge_click(&mut self) {
        let c: i64 = self.badge_count.parse().unwrap_or(0);
        self.badge_count = (c + 1).to_string();
        debug!("[AllComponents] Badge +1 = {}", self.badge_count);
    }

    #[callback]
    async fn click_list_item(&mut self, index: usize, _item_value: value::ItemValue<AcListItem>) {
        debug!("[AllComponents] List item {} clicked", index);
    }

    #[callback]
    async fn click_tree_item(&mut self, key: Value, _item_value: value::ItemValue<AcTreeData>) {
        debug!("[AllComponents] Tree item key={:?}", key);
    }

    /// Tree 搜索框 `@input`：逐字符读取实时文本，命令式驱动 `id="ac_tree"` 的 Tree 过滤节点。
    /// 搜索框位于右侧 `content_slot` 片段 ScrollView 内部，其打字经 ScrollView 冒泡
    /// `@input`（携带输入文本）到此回调；命中后由 with_tree_by_id 自动标脏宿主重绘。
    #[callback]
    async fn on_tree_search(&mut self, event: &Event) {
        let kw = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        debug!("[AllComponents] Tree search keyword={:?}", kw);
        global_api::with_tree_by_id("ac_tree", move |tree| tree.set_search_keyword(&kw));
    }

    // =====  网格视图（GridView）=====
    /// GridView 单元 `@click`：`index` 报的是**源数据下标**（与 List 在 D5 里写死的口径一致，
    /// 将来本件接上排序/过滤代理时这个语义不变），`item_value` 就是 `grid_data[index]`。
    /// 按下只记账、抬起才提交（与 List 同一条泵），故在网格里拖动滚动不会误触某一格。
    #[callback]
    async fn click_grid_item(&mut self, index: usize, _item_value: value::ItemValue<AcListItem>) {
        debug!("[AllComponents] GridView cell {} clicked", index);
    }

    // =====  排序 / 过滤代理（视图映射可变，源 Vec 不动）=====
    /// 过滤框 `@input` → 命令式驱动 `id="ac_proxy_list"` 的 List 代理：只改 `filter_text`
    /// 进而重建那张 `RowProxy`，绑定的 `proxy_data` 一字不动；关键词清空即回全量（不是白屏）。
    /// 回显里的「视图 N 行」取自 `effective_row_count`——与绘制/命中/滚动同一把尺，
    /// 业务侧不必也不该再自己重算一遍匹配逻辑（两份判据迟早分叉）。
    #[callback]
    async fn on_ac_list_filter(&mut self, event: &Event) {
        let kw = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut rows = 0usize;
        global_api::with_list_by_id("ac_proxy_list", |list| {
            list.set_filter("value", &kw);
            rows = list.effective_row_count();
        });
        let total = self.proxy_data.len();
        self.proxy_status = if kw.trim().is_empty() {
            format!("源 {total} 条不变 · 关键词已清空 → 回到全量 {rows} 行")
        } else {
            format!("源 {total} 条不变 · 关键词「{kw}」命中 {rows} 行（换的是视图映射，不是数据）")
        };
    }

    /// 「升序」/「降序」按钮：切 `sort-order` 并回显「视图首行现在是谁」。
    /// `set_sort` 同值早退（不重建表、不清悬停），故连点同一档不会把滚动位置抹掉。
    #[callback]
    async fn on_ac_list_sort_asc(&mut self) {
        self.sort_proxy_list("asc");
    }

    #[callback]
    async fn on_ac_list_sort_desc(&mut self) {
        self.sort_proxy_list("desc");
    }

    /// 排序动作的公共尾巴：命中后框架已自动标脏宿主 List，这里只补一行回显。
    /// 首行文本走 `get_item_display_value(0)`（入参是**视图行号**，内部折源下标），
    /// 与屏幕上看到的第一行严格同源。
    fn sort_proxy_list(&mut self, order: &str) {
        let mut head = String::new();
        let mut rows = 0usize;
        global_api::with_list_by_id("ac_proxy_list", |list| {
            list.set_sort("value", order);
            rows = list.effective_row_count();
            head = list.get_item_display_value(0).unwrap_or_default();
        });
        let total = self.proxy_data.len();
        self.proxy_status = format!(
            "源 {total} 条不变 · 按 value {}序 · 视图 {rows} 行，首行现在是「{head}」",
            if order == "desc" { "降" } else { "升" }
        );
    }

    /// 代理态下点击某行：回调拿到的 `index` 是**源数据下标**，把它回灌到 `proxy_data` 上
    /// 取出的名字，就是「屏幕上第 k 行、报出来却是源第 N 项」这条口径的现场证据。
    #[callback]
    async fn click_proxy_item(&mut self, index: usize, _item_value: value::ItemValue<AcListItem>) {
        let source = self.proxy_data.get(index).map(|d| d.value.clone()).unwrap_or_default();
        self.proxy_status = format!("点了视图里某一行 → 源下标 {index}，该条数据是「{source}」");
        debug!("[AllComponents] proxy list clicked source index={index}");
    }

    // ===== Table 自定义列：操作列按钮 @click 回调 =====
    /// 「编辑」按钮：列单元格模板内 Button 的 `@click: "on_edit_row"`。框架命中该子件后经
    /// Click 事件 value 兜底路由到此回调，携带被点击行索引与该行数据（ItemValue<AcStyledData>）。
    #[callback]
    async fn on_edit_row(&mut self, index: usize, _item_value: value::ItemValue<AcStyledData>) {
        let name = self.styled_data.get(index).map(|d| d.name.clone()).unwrap_or_default();
        debug!("[AllComponents] Table 操作列[编辑] clicked row={} name={}", index, name);
        global_api::notification("编辑", &format!("编辑第 {} 行：{}", index + 1, name),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    /// 「删除」按钮：移除该行数据并请求重绘（演示列模板按钮可读写行数据）。
    #[callback]
    async fn on_delete_row(&mut self, index: usize, _item_value: value::ItemValue<AcStyledData>) {
        let name = self.styled_data.get(index).map(|d| d.name.clone()).unwrap_or_default();
        if index < self.styled_data.len() {
            self.styled_data.remove(index);
        }
        debug!("[AllComponents] Table 操作列[删除] clicked row={} name={}", index, name);
        global_api::notification("删除", &format!("已删除：{}", name),
            huiyu_gui::core::component::widget::common::MessageType::Warning, 2000);
    }

    // ===== Table 程序化滚动定位（scroll_to_* API，按 DSL id 命令式寻址） =====
    /// 定位演示表并执行一个滚动动作，把「是否产生位移/启动动画」回显到状态标签。
    /// 回调在组件锁内同步执行，结果只能经捕获变量带出（`with_widget_by_id` 自身的
    /// 返回值只表「是否命中」）；命中后框架自动标脏宿主组件，无需额外请求重绘。
    fn scroll_table_demo<F>(&mut self, desc: &str, mut action: F)
    where
        F: FnMut(&mut Table) -> bool,
    {
        let mut moved = false;
        let hit = global_api::with_widget_by_id::<Table, _>(TABLE_SCROLL_ID, |t| {
            moved = action(t);
        });
        self.table_scroll_status = if !hit {
            format!("{} → 未命中 id={} 的 Table（请确认在「表格 Table」分类页）", desc, TABLE_SCROLL_ID)
        } else if moved {
            format!("{} → 已定位（该表开着 scroll-easing 渐进曲线，逐帧追及到位）", desc)
        } else {
            format!("{} → 无需移动（已在目标位 / 目标不可见 / 该方向无溢出）", desc)
        };
    }

    /// 「定位到第 6 行」：`scroll_to_row(5)` 把该行顶缘与表头下缘对齐（末尾行不够一屏时自动钳到底）。
    #[callback]
    async fn on_tbl_scroll_row(&mut self) {
        self.scroll_table_demo("scroll_to_row(5) 第 6 行置顶", |t| t.scroll_to_row(5));
    }
    /// 「末行滚入可视区」：`scroll_row_into_view` 只走最小滚动量，已完整可见则不动。
    #[callback]
    async fn on_tbl_scroll_into_view(&mut self) {
        self.scroll_table_demo("scroll_row_into_view(7) 末行滚入", |t| t.scroll_row_into_view(7));
    }
    /// 「滚到底部」：行数/表高变动后无需调用方关心总高（内部按当前可滚范围钳位）。
    #[callback]
    async fn on_tbl_scroll_bottom(&mut self) {
        self.scroll_table_demo("scroll_to_bottom()", |t| t.scroll_to_bottom());
    }
    /// 「回到顶部」
    #[callback]
    async fn on_tbl_scroll_top(&mut self) {
        self.scroll_table_demo("scroll_to_top()", |t| t.scroll_to_top());
    }
    /// 「纵向偏移 120px」：绝对像素定位，越界自动钳进 `[0, 最大可滚量]`。
    #[callback]
    async fn on_tbl_scroll_offset(&mut self) {
        self.scroll_table_demo("scroll_to_offset(120.0)", |t| t.scroll_to_offset(120.0));
    }
    /// 「「邮箱」列滚入可视区」：列下标 6（0 基）；锁定列（0 姓名 / 9 状态）恒可见→返回 false。
    #[callback]
    async fn on_tbl_scroll_col(&mut self) {
        self.scroll_table_demo("scroll_column_into_view(6) 邮箱列", |t| t.scroll_column_into_view(6));
    }
    /// 「横向偏移 600px」：偏移只作用于中部可滚视口（与鼠标滚轮同一坐标系）。
    #[callback]
    async fn on_tbl_scroll_offset_x(&mut self) {
        self.scroll_table_demo("scroll_to_offset_x(600.0)", |t| t.scroll_to_offset_x(600.0));
    }
    /// 「横向回到首列」
    #[callback]
    async fn on_tbl_scroll_x_reset(&mut self) {
        self.scroll_table_demo("scroll_to_offset_x(0.0) 回首列", |t| t.scroll_to_offset_x(0.0));
    }

    // ===== Table 当前行（selected-row / set_selected_row）=====
    /// 执行一个选中动作并回显。与点击选中共用同一条渲染分支，故首屏与程序化改选的观感完全一致。
    /// （`with_widget_by_id` 要的是 `FnMut`，故这里收 `FnMut` 而非 `FnOnce`。）
    fn select_table_demo(&mut self, desc: &str, mut action: impl FnMut(&mut Table) -> Option<usize>) {
        let mut hit_row: Option<usize> = None;
        let hit = global_api::with_widget_by_id::<Table, _>(TABLE_SELECT_ID, |t| {
            hit_row = action(t);
        });
        self.table_select_status = if !hit {
            format!("{} → 未命中 id={} 的 Table（请确认在「表格 Table」分类页）", desc, TABLE_SELECT_ID)
        } else if let Some(r) = hit_row {
            format!("{} → 当前行为第 {} 行（选中底色来自 :clicked，与点击选中同一条分支）", desc, r + 1)
        } else {
            format!("{} → 已无选中行（:clicked 底色随之消失）", desc)
        };
    }

    /// 「选中第 3 行」：命令式入口，越界忽略（与 `List::set_selected_index` 同语义）。
    #[callback]
    async fn on_tbl_select_row3(&mut self) {
        self.select_table_demo("set_selected_row(2)", |t| {
            t.set_selected_row(2);
            t.selected_row
        });
    }
    /// 「选中末行」：行数为 0 时同样越界忽略，不会把已有选中清掉。
    #[callback]
    async fn on_tbl_select_last(&mut self) {
        self.select_table_demo("set_selected_row(末行)", |t| {
            let last = t.get_row_count().saturating_sub(1);
            t.set_selected_row(last);
            t.selected_row
        });
    }
    /// 「清除选中」：`clear_selected_row`，等价于 DSL 写 `selected-row: none`。
    #[callback]
    async fn on_tbl_select_clear(&mut self) {
        self.select_table_demo("clear_selected_row()", |t| {
            t.clear_selected_row();
            t.selected_row
        });
    }

    // ===== 分页表格（Pagination 组件驱动翻页，table_page.ui） =====
    /// 按当前页码/页大小/生效总条数从全量源切出 `paged_data` 并刷新状态回显。
    /// 几何与 table_page.ui 表体一致：表头 30px、视口 280px → 可视区 250px、行高 30px，
    /// 本页行数 ≤8 时不满一屏——换绑后滚动条消失、残留偏移被钳零、从首行渲染。
    fn repage(&mut self) {
        let size = self.paged_page_size.max(1);
        let total = self.paged_total.min(self.paged_all_data.len());
        let pages = total.div_ceil(size).max(1);
        self.paged_current = self.paged_current.clamp(1, pages);
        let start = (self.paged_current - 1) * size;
        let end = (start + size).min(total);
        self.paged_data = self.paged_all_data[start..end].to_vec();
        let rows = self.paged_data.len();
        let hint = if rows * 30 <= 250 { "（不满一屏：无滚动条，从首条渲染）" } else { "（超出视口：有纵向滚动条）" };
        self.paged_status = format!("共 {total} 条 · 每页 {size} 条 · 第 {}/{} 页 · 本页 {rows} 条 {hint}", self.paged_current, pages);
    }

    /// Pagination @change（value=切换后的页码，1 基）：回写模型并切片重推。
    /// 回调收尾框架自动重放 `{{}}` 绑定（total/page-size/current 同步回 Pagination），
    /// 切片 Vec 经数据回推触发 Table set_data 换绑 → 残留 scroll_offset_y 钳回新可滚范围。
    /// （数据回推在点击派发收尾里已有一次，这里显式 request_data_sync 兜底非该派发臂的时序。）
    #[callback]
    async fn on_paged_change(&mut self, event: &Event) {
        self.paged_current = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0) as usize;
        self.repage();
        if let Some(view_id) = global_api::get_current_view_id() {
            global_api::request_data_sync(view_id);
        }
    }

    /// Pagination @sizechange（value=新的每页条数）：改页大小后页码可能被 widget 钳小，
    /// repage 同法回钳模型 current 并重切数据。
    #[callback]
    async fn on_paged_size_change(&mut self, event: &Event) {
        self.paged_page_size = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(10.0).max(1.0) as usize;
        self.repage();
        if let Some(view_id) = global_api::get_current_view_id() {
            global_api::request_data_sync(view_id);
        }
    }

    /// 「切到 25 条 / 切回 30 条」：25 条时每页 10 条 → 末页仅 5 条不满一屏，
    /// 正是「翻页后滚动条消失、从首条渲染」要实机确认的场景。
    #[callback]
    async fn on_paged_toggle_total(&mut self) {
        self.paged_total = if self.paged_total == 30 { 25 } else { 30 };
        self.paged_toggle_text = if self.paged_total == 30 {
            "切到 25 条（末页 5 条不满屏）".to_string()
        } else {
            "切回 30 条（整三页每页 10 条）".to_string()
        };
        self.repage();
        if let Some(view_id) = global_api::get_current_view_id() {
            global_api::request_data_sync(view_id);
        }
    }

    /// 「本页滚到底」：把当前页滚到最大偏移制造残留态——随后翻到不足一屏的末页，
    /// 换绑即把残留偏移与动画目标一并钳回 0、从首行渲染（修复前该残留会令表体空白/缺行）。
    /// `scroll_to_bottom` 返回 false 即本页无可滚范围（不满一屏），天然分出两个提示分支。
    /// 注：直改 `scroll_offset_y` 的「注入越界偏移」在本框架下行不通——点击派发收尾会
    /// `sync_view_data` 重推数据换绑，越界位当场即被钳制，恰好也是修复生效的旁证。
    #[callback]
    async fn on_paged_scroll_bottom(&mut self) {
        let mut moved = false;
        let hit = global_api::with_widget_by_id::<Table, _>(PAGED_TABLE_ID, |t| {
            moved = t.scroll_to_bottom();
        });
        self.paged_status = if !hit {
            format!("未命中 id={} 的 Table（请确认在「分页表格」分类页）", PAGED_TABLE_ID)
        } else if !moved {
            "本页不满一屏、无可滚范围（offset=0）→ 直接翻页即可验证从首条渲染".to_string()
        } else {
            "已滚到底（残留偏移就位）→ 现在翻到不满一屏的末页，滚动条消失且从首条渲染（残留被换绑钳零）".to_string()
        };
    }

    // ===== MenuBar / ToolBar @click 回调（更新 menu_toolbar_status 状态标签） =====
    /// 「新建」：演示命令式动态编辑 MenuBar 子菜单——每次点击经 with_menu_bar_by_id 定位
    /// DSL 中 `id="main_menu"` 的 MenuBar，向「文件」菜单末尾追加一个「动态项 #N」（带 @click）。
    /// 重新展开「文件」菜单即可看到新项（位于分割线/「退出」之后）。
    #[callback]
    async fn on_menu_new(&mut self) {
        use huiyu_gui::core::component::widget::menu_bar::MenuItem;
        self.menu_dyn_count += 1;
        let n = self.menu_dyn_count;
        let added = global_api::with_menu_bar_by_id("main_menu", move |mb| {
            if let Some(file) = mb.menus_mut().iter_mut().find(|m| m.label == "文件") {
                file.submenu.get_or_insert_with(Vec::new)
                    .push(MenuItem::new(&format!("动态项 #{}", n)).with_click_handler("on_menu_dyn"));
            }
        });
        self.menu_toolbar_status = if added {
            format!("文件/新建 → 已动态追加「动态项 #{}」（重新展开「文件」可见）", n)
        } else {
            "文件/新建（未找到 id=main_menu 的 MenuBar，或该页尚未加载）".to_string()
        };
    }
    #[callback]
    async fn on_menu_open(&mut self) { self.menu_toolbar_status = "MenuBar: 文件 / 打开".to_string(); }
    #[callback]
    async fn on_menu_copy(&mut self) { self.menu_toolbar_status = "MenuBar: 编辑 / 复制".to_string(); }
    #[callback]
    async fn on_menu_paste(&mut self) { self.menu_toolbar_status = "MenuBar: 编辑 / 粘贴".to_string(); }
    /// 「退出」：位于「文件」菜单分割线（MenuSeparator）下方的项，点击分割线/禁用项不收起面板。
    #[callback]
    async fn on_menu_exit(&mut self) { self.menu_toolbar_status = "MenuBar: 文件 / 退出（分割线下方项）".to_string(); }
    /// 动态追加的菜单项被点击：证明代码注入的 MenuItem（带 @click handler）可正常派发回调。
    #[callback]
    async fn on_menu_dyn(&mut self) { self.menu_toolbar_status = "命中动态追加的菜单项（on_menu_dyn）".to_string(); }
    #[callback]
    async fn on_tool_save(&mut self) { self.menu_toolbar_status = "ToolBar: 保存".to_string(); }
    #[callback]
    async fn on_tool_undo(&mut self) { self.menu_toolbar_status = "ToolBar: 撤销".to_string(); }
    #[callback]
    async fn on_tool_redo(&mut self) { self.menu_toolbar_status = "ToolBar: 重做".to_string(); }

    // ===== SpeedDial 悬浮按钮子项 @click 回调（更新 speed_dial_status 状态标签） =====
    #[callback]
    async fn on_sd_fav(&mut self) { self.speed_dial_status = "收藏（on_sd_fav）".to_string(); }

    // =====  下拉菜单 @command 回调（更新 dropdown_status 状态标签） =====
    /// Dropdown 菜单项被点击：@command 携带 value=该项 command 值
    #[callback]
    async fn on_dropdown_command(&mut self, event: &Event) {
        let cmd = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        self.dropdown_status = format!("command={}", cmd);
        debug!("[AllComponents] Dropdown @command -> {}", cmd);
    }
    /// 分割按钮模式主按钮区域 @click
    #[callback]
    async fn on_dropdown_split_main(&mut self) {
        self.dropdown_status = "主按钮点击（split @click）".to_string();
        debug!("[AllComponents] Dropdown split main @click");
    }
    #[callback]
    async fn on_sd_edit(&mut self) { self.speed_dial_status = "编辑（on_sd_edit）".to_string(); }
    #[callback]
    async fn on_sd_top(&mut self) { self.speed_dial_status = "置顶（on_sd_top）".to_string(); }
    #[callback]
    async fn on_sd_share(&mut self) { self.speed_dial_status = "分享（on_sd_share）".to_string(); }
    #[callback]
    async fn on_sd_call(&mut self) { self.speed_dial_status = "呼叫（on_sd_call）".to_string(); }
    #[callback]
    async fn on_sd_menu(&mut self) { self.speed_dial_status = "菜单（on_sd_menu）".to_string(); }

    // ===== 右键菜单 =====
    /// Label 页右键演示：@contextmenu 派发（value="x,y" 窗口坐标），
    /// 写入状态文本并弹通知；真实场景可据坐标弹出菜单（show_popup 等）
    #[callback]
    async fn on_label_ctxmenu(&mut self, event: &Event) {
        let pos = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        self.ctx_status = format!("已触发 @contextmenu，右键坐标 ({})", pos);
        global_api::notification("右键菜单", &format!("右键位置: {}", pos),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    /// 右键菜单页：在光标处弹出真实上下文菜单（命名 ContextMenu "ctx_menu"）。
    /// 从 @contextmenu 事件 value "x,y" 解析窗口坐标，交 WidgetFactory 定位弹出。
    #[callback]
    async fn on_ctx_show_menu(&mut self, event: &Event) {
        let (x, y) = event.value.as_ref().and_then(|v| v.as_str())
            .map(|s| {
                let mut it = s.split(',');
                let px = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                let py = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                (px, py)
            })
            .unwrap_or((0.0, 0.0));
        // 演示命令式动态编辑 ContextMenu 菜单树：每次弹出前，经 with_context_menu_by_name
        // 定位 DSL 中 `name="ctx_menu"` 的 ContextMenu，先移除旧的动态项再追加一个「动态项 #N」，
        // 使本次弹出的菜单末尾出现代码注入的条目（幂等，不随右键次数无限增长）。
        self.ctx_dyn_count += 1;
        let n = self.ctx_dyn_count;
        global_api::with_context_menu_by_name("ctx_menu", move |cm| {
            use huiyu_gui::core::component::widget::context_menu::ContextMenuItem;
            cm.items.retain(|it| !it.label.starts_with("动态项 #"));
            cm.items.push(ContextMenuItem::leaf(format!("动态项 #{}（代码注入）", n)).with_icon("◆"));
        });
        let ok = global_api::show_context_menu("ctx_menu", x, y);
        self.ctx_menu_status = if ok {
            format!("已在 ({:.0}, {:.0}) 弹出上下文菜单（含动态项 #{}）——请点菜单项", x, y, n)
        } else {
            "弹出失败：未找到名为 ctx_menu 的 ContextMenu".to_string()
        };
    }

    /// 上下文菜单项被点击：@select 携带 value=标签、item_index=序号
    #[callback]
    async fn on_ctx_menu_select(&mut self, event: &Event) {
        let label = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?").to_string();
        let idx = event.item_index.map(|i| i.to_string()).unwrap_or_default();
        self.ctx_menu_status = format!("已选择菜单项：{}（索引 {}）", label, idx);
    }

    /// 多组件右键回调演示（标签/按钮/图片）：仅回显坐标 + 通知
    #[callback]
    async fn on_ctx_simple(&mut self, event: &Event) {
        let (x, y) = event.value.as_ref().and_then(|v| v.as_str())
            .map(|s| {
                let mut it = s.split(',');
                let px = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                let py = it.next().and_then(|p| p.trim().parse::<f32>().ok()).unwrap_or(0.0);
                (px, py)
            })
            .unwrap_or((0.0, 0.0));
        self.ctx_menu_status = format!("右键命中，坐标 ({:.0}, {:.0})", x, y);
        global_api::notification("右键回调", &format!("@contextmenu ({:.0},{:.0})", x, y),
            huiyu_gui::core::component::widget::common::MessageType::Info, 1500);
    }

    // ===== 通知 =====
    #[callback]
    async fn notify_info(&mut self) {
        global_api::notification("Info", "这是一条信息通知",
            huiyu_gui::core::component::widget::common::MessageType::Info, 3000);
    }
    #[callback]
    async fn notify_warning(&mut self) {
        global_api::notification("Warning", "这是一条警告通知",
            huiyu_gui::core::component::widget::common::MessageType::Warning, 3000);
    }
    #[callback]
    async fn notify_error(&mut self) {
        global_api::notification("Error", "这是一条错误通知",
            huiyu_gui::core::component::widget::common::MessageType::Error, 5000);
    }
    #[callback]
    async fn notify_success(&mut self) {
        global_api::notification("Success", "这是一条成功通知",
            huiyu_gui::core::component::widget::common::MessageType::Success, 2000);
    }

    // ===== 弹窗 =====
    #[callback]
    async fn show_dialog(&mut self) {
        global_api::show_dialog_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_popup(&mut self) {
        global_api::show_popup_by_ui_name(&self.ui_name);
    }
    /// Popup 点击面板内部（确定）→ 派发 @confirm
    #[callback]
    async fn on_popup_confirm(&mut self) { debug!("[AllComponents] Popup @confirm -> 点击面板内部(确定)"); }
    /// Popup 点击外部关闭 → 派发 @close
    #[callback]
    async fn on_popup_close(&mut self) { debug!("[AllComponents] Popup @close -> 点击外部关闭"); }
    /// 右侧内容插槽 ScrollView 滚动 → 派发 @scroll（event.value 携带新的滚动偏移）
    #[callback]
    async fn on_content_scroll(&mut self, event: &Event) {
        let off = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
        debug!("[AllComponents] content_slot ScrollView @scroll -> offset={:.1}", off);
    }
    #[callback]
    async fn on_dialog_confirm(&mut self) { debug!("[AllComponents] Dialog @confirm -> 确认"); }
    #[callback]
    async fn on_dialog_cancel(&mut self) { debug!("[AllComponents] Dialog @cancel -> 取消"); }
    #[callback]
    async fn on_dialog_close(&mut self) { debug!("[AllComponents] Dialog @close -> 关闭"); }
    /// Dialog @click：任何结果（confirm/cancel/close）关闭时都会额外派发一次 Click 事件，
    /// event.value 携带结果字符串。演示通用点击回调。
    #[callback]
    async fn on_dialog_action(&mut self, event: &Event) {
        let r = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Dialog @click -> result={}", r);
    }
    /// Dialog 自定义内容：内部 Button「内部提交」@click（经事件 value 冒泡命中本回调）。
    /// 读取对话框内 `{{dlg_name}}` / `{{dlg_enabled}}` 双向绑定回写的模型值，演示内容子件交互。
    #[callback]
    async fn on_dlg_inner_submit(&mut self) {
        debug!("[AllComponents] Dialog 内部提交 -> name={:?} enabled={}", self.dlg_name, self.dlg_enabled);
        global_api::notification("Dialog 内部提交",
            &format!("姓名: {}  启用: {}", if self.dlg_name.is_empty() { "(空)" } else { &self.dlg_name }, self.dlg_enabled),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    // ===== 悬浮窗 FloatLayout =====
    /// 切换悬浮窗显隐（按名命中 fl_demo），并更新状态文本回显。
    #[callback]
    async fn on_toggle_float(&mut self) {
        self.float_shown = !self.float_shown;
        global_api::toggle_float_layout_by_name("fl_demo");
        self.float_visible_status = if self.float_shown {
            "悬浮窗：显示中".to_string()
        } else {
            "悬浮窗：隐藏".to_string()
        };
        debug!("[AllComponents] toggle FloatLayout fl_demo -> shown={}", self.float_shown);
    }
    /// 悬浮窗内部 Button「提交」@click（经事件 value 冒泡命中本回调）：
    /// 读取悬浮窗内 `{{float_name}}` / `{{float_checked}}` 回写的模型值，演示内容子件交互。
    #[callback]
    async fn on_float_submit(&mut self) {
        debug!("[AllComponents] FloatLayout 提交 -> name={:?} checked={}", self.float_name, self.float_checked);
        global_api::notification("悬浮窗提交",
            &format!("姓名: {}  同意: {}", if self.float_name.is_empty() { "(空)" } else { &self.float_name }, self.float_checked),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    // ===== 侧滑抽屉 Drawer（浮层声明在 shell 根部） =====
    /// 「打开抽屉」：经全局 API 显示 shell 根部的 Drawer（注册 Overlay 浮层）。
    /// 该 API 忽略 ui_name、遍历各视图注册表取第一个 Drawer，故 Drawer 必须声明在
    /// shell 根（不随 content_slot 局部重建被销毁），本回调直接透传即可。
    #[callback]
    async fn open_drawer(&mut self) {
        global_api::show_drawer_by_ui_name("ui/ac/all_components");
        self.drawer_status = format!(
            "已打开（姓名：{}，接收通知：{}）",
            if self.drawer_name.is_empty() { "(空)" } else { &self.drawer_name },
            self.drawer_enabled
        );
        debug!("[AllComponents] Drawer open");
    }

    /// 「编程关闭」：不经 ✕/遮罩/Esc，由 API 主动隐藏抽屉。
    #[callback]
    async fn close_drawer(&mut self) {
        global_api::hide_drawer_by_ui_name("ui/ac/all_components");
        self.drawer_status = "已关闭（编程关闭）".to_string();
        debug!("[AllComponents] Drawer hide via API");
    }

    /// Drawer @click：任何关闭途径都会额外派发 Click 事件，value 携带 "close"。
    #[callback]
    async fn on_drawer_action(&mut self, event: &Event) {
        let r = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Drawer @click -> result={}", r);
    }

    /// Drawer @close：✕ / 点遮罩 / Esc / API 关闭时派发。
    #[callback]
    async fn on_drawer_close(&mut self) {
        self.drawer_status = "已关闭（✕ / 遮罩 / Esc）".to_string();
        debug!("[AllComponents] Drawer @close");
    }

    /// 抽屉内容子组件：内部 Button「面板内提交」@click（经事件 value 冒泡命中本回调）。
    /// 读取抽屉内 `{{drawer_name}}` / `{{drawer_enabled}}` 双向绑定回写的模型值，演示内容子件交互闭环。
    #[callback]
    async fn on_drawer_submit(&mut self) {
        debug!("[AllComponents] Drawer 内部提交 -> name={:?} enabled={}", self.drawer_name, self.drawer_enabled);
        self.drawer_status = format!(
            "已提交 · 姓名：{}  接收通知：{}",
            if self.drawer_name.is_empty() { "(空)" } else { &self.drawer_name },
            self.drawer_enabled
        );
        global_api::notification("Drawer 内部提交",
            &format!("姓名: {}  通知: {}", if self.drawer_name.is_empty() { "(空)" } else { &self.drawer_name }, self.drawer_enabled),
            huiyu_gui::core::component::widget::common::MessageType::Info, 2000);
    }

    /// 抽屉内容子件（Select / DatePicker / Slider）的 `@change`：这三件都在旧白名单之外，
    /// 能进到这里就说明抽屉的内容子件走通了与顶层组件同一条通用分发链（含子件自身的浮层面板
    /// 展开 / 选项命中 / 落值 / 注销）。事件携带语义 value，实机验收以本行为证据。
    #[callback]
    async fn on_drawer_field(&mut self, event: &Event) {
        debug!(
            "[AllComponents] Drawer 内容子件 @change -> id={} value={:?}",
            event.widget_id, event.value
        );
    }

    // ===== 专用对话框（浮层声明在 shell 根部，点击任意处关闭） =====
    #[callback]
    async fn show_file_dlg(&mut self) {
        // 走 FileDialog 组件的 show() → 系统原生文件选择面板（四端经能力槽异步回投），
        // 选中/取消结果由组件按 token 回投后派发 @confirm / @close 回调（见下方）。
        self.file_status = "正在打开原生文件选择器…".to_string();
        global_api::show_file_dialog_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_msg_box(&mut self) {
        global_api::show_message_box_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_progress_dlg(&mut self) {
        global_api::show_progress_dialog_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_animal_dlg(&mut self) {
        global_api::show_animal_dialog_by_ui_name(&self.ui_name);
    }

    // ===== 专用对话框事件回调（浮层关闭时按组件类型派发） =====
    /// FileDialog 原生面板选中确认 → 派发 @confirm（value=全部选中路径 CSV）
    #[callback]
    async fn on_file_dialog_confirm(&mut self, event: &Event) {
        let paths = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        self.file_status = format!("已选择: {}", paths);
        debug!("[AllComponents] FileDialog @confirm -> paths={}", paths);
    }
    /// FileDialog 面板关闭/取消 → 派发 @close
    #[callback]
    async fn on_file_dialog_close(&mut self) {
        if self.file_status.starts_with("正在打开") {
            self.file_status = "已取消选择".to_string();
        }
        debug!("[AllComponents] FileDialog @close -> 关闭/取消");
    }
    /// MessageBox 确认关闭 → 派发 @confirm
    #[callback]
    async fn on_message_box_confirm(&mut self) { debug!("[AllComponents] MessageBox @confirm -> 确定关闭"); }
    /// ProgressDialog 取消关闭 → 派发 @cancel
    #[callback]
    async fn on_progress_dialog_cancel(&mut self) { debug!("[AllComponents] ProgressDialog @cancel -> 取消关闭"); }
    /// AnimalDialog 关闭浮层 → 派发 @close
    #[callback]
    async fn on_animal_dialog_close(&mut self) { debug!("[AllComponents] AnimalDialog @close -> 关闭"); }

    /// Upload 选图完成 → 派发 @change（value=全部选中路径 CSV，四端原生面板统一回投）。
    /// 桌面为真实绝对路径；Web/Android/iOS 为已注册字节的虚拟路径 `picked://...`。
    #[callback]
    async fn on_upload_change(&mut self, event: &Event) {
        let paths = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
        let count = if paths.is_empty() { 0 } else { paths.split(',').count() };
        debug!("[AllComponents] Upload @change -> {} 个路径: {}", count, paths);
        global_api::notification(
            "Upload 已选择",
            &format!("{} 个文件：{}", count, paths),
            huiyu_gui::core::component::widget::common::MessageType::Success,
            3000,
        );
    }

    // ===== 表单 =====
    #[callback]
    async fn on_form_submit(&mut self) {
        let ok = global_api::validate_form_by_ui_name(&self.ui_name);
        debug!("[AllComponents] Form validate: {}", ok);
    }
    #[callback]
    async fn on_form_reset(&mut self) {
        global_api::reset_form_fields_by_ui_name(&self.ui_name);
        debug!("[AllComponents] Form reset");
    }

    // ===== 音视频 =====
    #[callback]
    async fn audio_play(&mut self) {
        self.audio_status = "播放中...(无实际音频文件)".to_string();
        debug!("[AllComponents] Audio play triggered");
    }
    #[callback]
    async fn audio_pause(&mut self) {
        self.audio_status = "已暂停".to_string();
        debug!("[AllComponents] Audio pause triggered");
    }

    /// Video「选择视频文件」：调起文件选择器（桌面系统对话框 / Web 文件选择 API）选取本地视频，
    /// 选中后让片段内的 Video 组件加载并自动播放（经 [`WidgetFactory::video_load_and_play`] 穿透
    /// 插槽 ScrollView 内部缓存命中 update_region 片段创建的 Video）。
    #[callback]
    async fn video_pick_play(&mut self) {
        use huiyu_gui::core::common::global_api::FileDialogMode;
        let picked = global_api::open_native(
            &FileDialogMode::Open,
            "选择视频文件",
            &[
                ("视频 (MP4/H.264)", &["mp4", "h264", "264", "avc"][..]),
                ("FLV (H.264/AAC)", &["flv"][..]),
                ("WebM/MKV (VP9/MJPEG)", &["webm", "mkv"][..]),
            ][..],
        )
        .await;
        match picked {
            Some(path) => {
                let hit = global_api::video_load_and_play(&path);
                self.video_status = if hit > 0 {
                    format!("正在播放: {path}")
                } else {
                    "未找到 Video 组件（请先切到本页）".to_string()
                };
                debug!("[AllComponents] Video pick+play '{}' -> hit={}", path, hit);
            }
            None => {
                debug!("[AllComponents] Video pick cancelled");
            }
        }
    }
    #[callback]
    async fn video_pause(&mut self) {
        global_api::video_command("pause");
        self.video_status = "已暂停".to_string();
        debug!("[AllComponents] Video pause triggered");
    }
    #[callback]
    async fn video_resume(&mut self) {
        global_api::video_command("play");
        self.video_status = "播放中".to_string();
        debug!("[AllComponents] Video resume triggered");
    }

    // ===== 帧动画 =====
    #[callback]
    async fn on_frame_tick(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    // ===== 定时器 Timer =====
    // @triggered 的 event.value 即组件自身的累计触发次数（fire_count），此处直接镜像到模型；
    // 回调返回后框架自动重放 `{{}}` 绑定，无需手 request_redraw / request_data_sync。
    /// 固定频率定时器到点（animation.ui 中 `interval: 1000` → 每秒一次）
    #[callback]
    async fn on_timer_tick(&mut self, event: &Event) {
        self.timer_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
    }
    /// crontab 定时器到点（animation.ui 中 `cron: "*/5 * * * * *"` → 每 5 秒整点一次）
    #[callback]
    async fn on_cron_fire(&mut self, event: &Event) {
        self.cron_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
    }
}

// ============ 分类内容片段（仅提供 .ui 文本，经 update_region_from_view 注入 content_slot） ============

/// 片段：总览
#[view("ui/ac/overview.ui")]
pub struct AcOverview;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcOverview {}

/// 片段：按钮
#[view("ui/ac/button.ui")]
pub struct AcButton;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcButton {}

/// 片段：标签
#[view("ui/ac/label.ui")]
pub struct AcLabel;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcLabel {}

/// 片段：链接
#[view("ui/ac/link.ui")]
pub struct AcLink;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcLink {}

/// 片段：输入框
#[view("ui/ac/input.ui")]
pub struct AcInput;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcInput {}

/// 片段：多行文本
#[view("ui/ac/textarea.ui")]
pub struct AcTextarea;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTextarea {}

/// 片段：选择控件 CheckBox/Switch/Radio
#[view("ui/ac/choice.ui")]
pub struct AcChoice;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcChoice {}

/// 片段：下拉选择
#[view("ui/ac/select.ui")]
pub struct AcSelect;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcSelect {}

/// 片段：滑块
#[view("ui/ac/slider.ui")]
pub struct AcSlider;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcSlider {}

/// 片段：进度与加载
#[view("ui/ac/progress.ui")]
pub struct AcProgress;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcProgress {}

/// 片段：图片
#[view("ui/ac/image.ui")]
pub struct AcImage;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcImage {}

/// 片段：二维码/条码 QrCode/Barcode
#[view("ui/ac/qrcode.ui")]
pub struct AcCode;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCode {}

/// 片段：徽标
#[view("ui/ac/badge.ui")]
pub struct AcBadge;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcBadge {}

/// 片段：分隔/分栏
#[view("ui/ac/divider.ui")]
pub struct AcDivider;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDivider {}

/// 片段：折叠面板
#[view("ui/ac/collapse.ui")]
pub struct AcCollapse;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCollapse {}

/// 片段：列表/树形（Tree 行模板由外部 tree_item.ui 通过 Include 引入）
#[view("ui/ac/list_tree.ui")]
pub struct AcListTree;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcListTree {}

/// 片段：表格
#[view("ui/ac/table.ui")]
pub struct AcTable;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTable {}

/// 片段：标签页
#[view("ui/ac/tab.ui")]
pub struct AcTab;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTab {}

/// 片段：日期/日历
#[view("ui/ac/date.ui")]
pub struct AcDate;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDate {}

/// 片段：文字提示
#[view("ui/ac/tooltip.ui")]
pub struct AcTooltip;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTooltip {}

/// 片段：悬浮按钮 SpeedDial
#[view("ui/ac/speed_dial.ui")]
pub struct AcSpeedDial;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcSpeedDial {}

/// 片段：悬浮窗 FloatLayout
#[view("ui/ac/float_layout.ui")]
pub struct AcFloatLayout;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcFloatLayout {}

/// 片段：下拉菜单 Dropdown
#[view("ui/ac/dropdown_content.ui")]
pub struct AcDropdown;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDropdown {}

/// 片段：主轴分布与 gravity 简写（并入自独立页 layout_justify，静态无宿主回调）
#[view("ui/ac/ac_layout_justify.ui")]
pub struct AcLayoutJustify;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcLayoutJustify {}

/// 片段：换行 flex-wrap（并入自独立页 flex_wrap，静态无宿主回调）
#[view("ui/ac/ac_flex_wrap.ui")]
pub struct AcFlexWrap;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcFlexWrap {}

/// 片段：文本溢出与测量（并入自独立页 text_overflow；measure_text 读数经宿主 {{to_measure_reading}} 绑定）
#[view("ui/ac/ac_text_overflow.ui")]
pub struct AcTextOverflow;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTextOverflow {}

/// 片段：叠放 StackLayout（并入自独立页 stack_layout；嵌在宿主时解析到宿主，
/// 独立 `--hy-start-view=ui/ac/ac_stack_layout` 启动时用本结构体自身字段与回调）
#[view("ui/ac/ac_stack_layout.ui")]
pub struct AcStackLayout {
    /// 绑定档 `current: {{sl_page}}` 当前页下标
    pub sl_page: i32,
    /// 状态回显（`{{sl_status}}`）
    pub sl_status: String,
}
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcStackLayout {
    async fn on_create(&mut self) {
        self.sl_page = 0;
        self.sl_status = "（当前页 0：只渲染第 0 页，其余页不建控件）".to_string();
    }
    #[callback]
    async fn sl_next_page(&mut self) {
        self.sl_page = (self.sl_page + 1).rem_euclid(3);
        self.sl_status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.sl_page, self.sl_page);
    }
    #[callback]
    async fn sl_prev_page(&mut self) {
        self.sl_page = (self.sl_page - 1).rem_euclid(3);
        self.sl_status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.sl_page, self.sl_page);
    }
}

/// 片段：自绘容器对齐（并入自独立页 layout_selfdraw；子件探针 selfdraw_probe 在宿主）
#[view("ui/ac/ac_layout_selfdraw.ui")]
pub struct AcLayoutSelfDraw;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcLayoutSelfDraw {}

/// 片段：状态机与隐式动画（并入自独立页 state_machine；三态字段与回调在宿主）
#[view("ui/ac/ac_state_machine.ui")]
pub struct AcStateMachine;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcStateMachine {}

/// 片段：侧滑抽屉 Drawer（抽屉本体声明在 shell 根，片段只放说明与触发按钮）
#[view("ui/ac/drawer.ui")]
pub struct AcDrawer;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDrawer {}

/// 片段：代码编辑器 Code（语法高亮/行号/只读 +  残余的选区拖拽）
#[view("ui/ac/code_editor.ui")]
pub struct AcCodeEditor;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCodeEditor {}

/// 片段：分页表格（Pagination 组件驱动翻页 + Table 当前页换绑，回调全部在宿主 AllComponents）
#[view("ui/ac/table_page.ui")]
pub struct AcTablePage;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTablePage {}

/// 片段：画布
#[view("ui/ac/canvas.ui")]
pub struct AcCanvas;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCanvas {}

/// 片段：图表
#[view("ui/ac/chart.ui")]
pub struct AcChart;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcChart {}

/// AcCanvas 片段的绘制逻辑：片段 View 实例不驻留（update_region 仅取 UI 文本），
/// 故重绘由宿主触发（on_update / 按钮回调），具体绘制实现全部写在这里，
/// 按 canvas.id 分发到各自的示例函数。
impl AcCanvas {
    /// 重绘入口：遍历全部 Canvas，按 id 分发到三个示例绘制函数。
    /// 返回三个示例画布是否全部命中并完成绘制。
    pub fn paint_all() -> bool {
        let mut hit = 0usize;
        global_api::update_all_canvases(|canvas| match canvas.id.as_str() {
            "canvas_shapes" => { hit += 1; Self::paint_shapes(canvas); }
            "canvas_dots" => { hit += 1; Self::paint_dots(canvas); }
            "canvas_bars" => { hit += 1; Self::paint_bars(canvas); }
            _ => {}
        });
        hit == 3
    }

    /// 示例 1：基本几何图形（文本 / 填充矩形 / 描边矩形 / 圆 / 直线）
    fn paint_shapes(canvas: &mut Canvas) {
        canvas.clear_shapes();
        if canvas.width < 2.0 || canvas.height < 2.0 {
            return;
        }
        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        let white = Color::rgb(255, 255, 255);

        canvas.draw_text((x + 14.0) as i32, (y + 26.0) as i32, "基本图形".to_string(), 14.0, white);
        canvas.draw_rect((x + 16.0) as i32, (y + 48.0) as i32, 90, 56, Color::rgb(103, 194, 58));
        canvas.draw_rect_with_border(huiyu_gui::core::component::widget::canvas::DrawRectWithBorderArgs { x: (x + 122.0) as i32, y: (y + 48.0) as i32, width: 90, height: 56, fill_color: Color::rgba(245, 108, 108, 60), stroke_color: Color::rgb(245, 108, 108), stroke_width: 2.0 });
        canvas.draw_circle(x + w - 70.0, y + h * 0.45, 34.0, Color::rgba(64, 158, 255, 220));
        canvas.draw_line(
            (x + 16.0) as i32, (y + h - 24.0) as i32,
            (x + w - 16.0) as i32, (y + h - 24.0) as i32,
            Color::rgba(255, 255, 255, 120), 2.0,
        );
    }

    /// 示例 2：彩色点阵（圆点按列从蓝到绿线性过渡，按行逐渐变小）
    fn paint_dots(canvas: &mut Canvas) {
        canvas.clear_shapes();
        if canvas.width < 2.0 || canvas.height < 2.0 {
            return;
        }
        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        canvas.draw_text((x + 14.0) as i32, (y + 24.0) as i32, "点阵色彩过渡".to_string(), 14.0, Color::rgb(255, 255, 255));

        let cols = 12usize;
        let rows = 4usize;
        let mx = 28.0f32;
        let gap_x = (w - mx * 2.0) / (cols as f32 - 1.0);
        let top = y + 48.0f32;
        let gap_y = (h - 68.0).max(1.0) / (rows as f32 - 1.0);
        for c in 0..cols {
            // 颜色从蓝 #409EFF 过渡到绿 #67C23A
            let t = c as f32 / (cols as f32 - 1.0);
            let r = (64.0 + (103.0 - 64.0) * t) as u8;
            let g = (158.0 + (194.0 - 158.0) * t) as u8;
            let b = (255.0 + (58.0 - 255.0) * t) as u8;
            for row in 0..rows {
                canvas.draw_circle(
                    x + mx + c as f32 * gap_x,
                    top + row as f32 * gap_y,
                    5.5 - row as f32 * 0.8,
                    Color::rgb(r, g, b),
                );
            }
        }
    }

    /// 示例 3：柱状图（基线 + 不等高矩形 + 数值/坐标轴文本）
    fn paint_bars(canvas: &mut Canvas) {
        canvas.clear_shapes();
        if canvas.width < 2.0 || canvas.height < 2.0 {
            return;
        }
        let (x, y, w, h) = (canvas.x, canvas.y, canvas.width, canvas.height);
        let white = Color::rgb(255, 255, 255);
        canvas.draw_text((x + 14.0) as i32, (y + 24.0) as i32, "柱状图".to_string(), 14.0, white);

        let data: [(&str, u32); 6] = [("一", 60), ("二", 110), ("三", 80), ("四", 140), ("五", 95), ("六", 125)];
        let base = (y + h - 34.0) as i32;
        let max_v = 150.0f32;
        let mx = 30.0f32;
        let bw = 34.0f32;
        let gap = (w - mx * 2.0 - bw * data.len() as f32) / (data.len() as f32 - 1.0);
        // 基线
        canvas.draw_line(x as i32 + 12, base, (x + w - 12.0) as i32, base, Color::rgba(255, 255, 255, 90), 1.0);
        for (i, (label, v)) in data.iter().enumerate() {
            let bx = (x + mx + i as f32 * (bw + gap)) as i32;
            let bh = (*v as f32 / max_v * (h - 86.0)) as i32;
            canvas.draw_rect(bx, base - bh, bw as i32, bh, Color::rgb(230, 162, 60));
            canvas.draw_text(bx + (bw / 2.0) as i32 - 9, base - bh - 7, v.to_string(), 11.0, white);
            canvas.draw_text(bx + (bw / 2.0) as i32 - 5, base + 16, label.to_string(), 11.0, Color::rgba(255, 255, 255, 160));
        }
    }
}

/// 片段：曲面 Surface
#[view("ui/ac/surface.ui")]
pub struct AcSurface;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcSurface {}

/// AcSurface 片段的绘制逻辑：同 Canvas，片段 View 实例不驻留，
/// 提交由宿主触发（on_update / 按钮回调）。演示 SurfaceView 式的
/// lock → 绘制 → unlockAndPost 双缓冲提交，按 surface.id 分发到各自示例。
impl AcSurface {
    /// 重绘入口：遍历全部 Surface，按 id 分发到两个示例提交函数。
    /// 返回两个示例曲面是否全部命中并完成提交。
    pub fn paint_all() -> bool {
        let mut hit = 0usize;
        global_api::update_all_surfaces(|surface| match surface.id.as_str() {
            "surface_wave" => { hit += 1; Self::paint_wave(surface); }
            "surface_scatter" => { hit += 1; Self::paint_scatter(surface); }
            _ => {}
        });
        hit == 2
    }

    /// 示例 1：正弦波形（逐段连线模拟连续曲线）
    fn paint_wave(surface: &mut Surface) {
        if !surface.is_valid() {
            surface.create();
        }
        if !surface.lock_canvas() {
            return;
        }
        let (x, y, w, h) = (surface.x, surface.y, surface.width, surface.height);
        if w < 2.0 || h < 2.0 {
            surface.unlock_canvas_and_post();
            return;
        }
        surface.draw_text((x + 14.0) as i32, (y + 22.0) as i32, "波形曲线 (lock→draw→post)".to_string(), 13.0, Color::rgb(255, 255, 255));
        let mid = y + h * 0.6;
        let amp = (h * 0.28).max(1.0);
        let steps = 60usize;
        let left = x + 16.0;
        let right = x + w - 16.0;
        let blue = Color::rgb(64, 158, 255);
        let mut prev = (left as i32, (mid + (0.0) * amp) as i32);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let px = left + (right - left) * t;
            let py = mid + (t * std::f32::consts::PI * 4.0).sin() * amp;
            surface.draw_line(prev.0, prev.1, px as i32, py as i32, blue, 2.0);
            prev = (px as i32, py as i32);
        }
        surface.unlock_canvas_and_post();
    }

    /// 示例 2：网格 + 彩色散点（独立缓冲，与波形曲面互不干扰）
    fn paint_scatter(surface: &mut Surface) {
        if !surface.is_valid() {
            surface.create();
        }
        if !surface.lock_canvas() {
            return;
        }
        let (x, y, w, h) = (surface.x, surface.y, surface.width, surface.height);
        if w < 2.0 || h < 2.0 {
            surface.unlock_canvas_and_post();
            return;
        }
        surface.draw_text((x + 14.0) as i32, (y + 22.0) as i32, "网格散点 (独立缓冲)".to_string(), 13.0, Color::rgb(255, 255, 255));
        let grid = Color::rgba(255, 255, 255, 30);
        // 纵向网格线
        let cols = 8;
        for c in 1..cols {
            let gx = (x + 16.0 + (w - 32.0) * c as f32 / cols as f32) as i32;
            surface.draw_line(gx, (y + 34.0) as i32, gx, (y + h - 14.0) as i32, grid, 1.0);
        }
        // 横向网格线
        let rows = 4;
        for r in 1..rows {
            let gy = (y + 34.0 + (h - 48.0) * r as f32 / rows as f32) as i32;
            surface.draw_line((x + 16.0) as i32, gy, (x + w - 16.0) as i32, gy, grid, 1.0);
        }
        // 伪随机彩色散点（固定序列，保证每次提交一致）
        let dots: [(f32, f32); 14] = [
            (0.10, 0.70), (0.20, 0.35), (0.30, 0.55), (0.38, 0.20), (0.46, 0.80),
            (0.55, 0.45), (0.62, 0.65), (0.70, 0.30), (0.78, 0.58), (0.85, 0.25),
            (0.15, 0.50), (0.50, 0.15), (0.68, 0.78), (0.92, 0.42),
        ];
        for (i, (fx, fy)) in dots.iter().enumerate() {
            let t = i as f32 / (dots.len() as f32 - 1.0);
            let r = (230.0 * (1.0 - t) + 103.0 * t) as u8;
            let g = (162.0 * (1.0 - t) + 194.0 * t) as u8;
            let b = (60.0 * (1.0 - t) + 58.0 * t) as u8;
            let dx = x + 16.0 + (w - 32.0) * fx;
            let dy = y + 34.0 + (h - 48.0) * fy;
            surface.draw_circle(dx, dy, 4.5, Color::rgb(r, g, b));
        }
        surface.unlock_canvas_and_post();
    }
}

/// 片段：网格布局
#[view("ui/ac/grid.ui")]
pub struct AcGrid;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcGrid {}

/// 片段：弹窗与通知
#[view("ui/ac/dialog.ui")]
pub struct AcDialog;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDialog {}

/// 片段：轮播
#[view("ui/ac/carousel.ui")]
pub struct AcCarousel;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCarousel {}

/// 片段：表单
#[view("ui/ac/form.ui")]
pub struct AcForm;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcForm {}

/// 片段：嵌套滚动
#[view("ui/ac/nested_scrollview.ui")]
pub struct AcNestedScrollview;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcNestedScrollview {}

/// 片段：音视频
#[view("ui/ac/media.ui")]
pub struct AcMedia;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcMedia {}

/// 片段：动画（嵌在宿主时字段与回调解析到 AllComponents；
/// 独立 `--hy-start-view=ui/ac/animation` 启动时用本结构体自身字段与回调）
#[view("ui/ac/animation.ui")]
pub struct AcAnimation {
    /// FrameAnimation 帧计数
    pub frame_count: u64,
    /// Timer 固定频率模式累计触发次数
    pub timer_count: u64,
    /// Timer crontab 模式累计触发次数
    pub cron_count: u64,
}
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcAnimation {
    #[callback]
    async fn on_frame_tick(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);
    }
    #[callback]
    async fn on_timer_tick(&mut self, event: &Event) {
        self.timer_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
    }
    #[callback]
    async fn on_cron_fire(&mut self, event: &Event) {
        self.cron_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
    }
}

/// 片段：导航与步骤 API
#[view("ui/ac/nav_api.ui")]
pub struct AcNavApi;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcNavApi {}

/// 片段：菜单栏 MenuBar / 工具栏 ToolBar API
#[view("ui/ac/menu_toolbar_api.ui")]
pub struct AcMenuToolbarApi;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcMenuToolbarApi {}

/// 片段：上传 Upload API
#[view("ui/ac/upload.ui")]
pub struct AcDataApi;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDataApi {}

/// 片段：专用对话框 API
#[view("ui/ac/dialog_api.ui")]
pub struct AcDialogApi;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcDialogApi {}

/// 片段：遮罩
#[view("ui/ac/mask.ui")]
pub struct AcMask;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcMask {}

/// 片段：分页 Pagination
#[view("ui/ac/pagination.ui")]
pub struct AcPagination;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcPagination {}

/// 片段：颜色选择 ColorPicker
#[view("ui/ac/color_picker.ui")]
pub struct AcColorPicker;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcColorPicker {}

/// 片段：级联选择 Cascader
#[view("ui/ac/cascader.ui")]
pub struct AcCascader;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcCascader {}

/// 片段：右键菜单 ContextMenu
#[view("ui/ac/context_menu.ui")]
pub struct AcContextMenu;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcContextMenu {}

/// 片段：键盘事件 Keyboard（组合键 / 快捷键）
#[view("ui/ac/keyboard.ui")]
pub struct AcKeyboard;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcKeyboard {}

/// 片段：下拉树选择 TreeSelect
#[view("ui/ac/tree_select.ui")]
pub struct AcTreeSelect;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcTreeSelect {}

/// 片段：三维场景 Scene3D（wgpu PBR 渲染；需 --features 3d，否则显示占位提示）
#[view("ui/ac/scene3d.ui")]
pub struct AcScene3D;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcScene3D {}

/// 片段： 路径动画 PathAnimation
#[view("ui/ac/path_animation.ui")]
pub struct AcPathAnimation;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcPathAnimation {}

/// 片段： 路径布局 PathLayout
#[view("ui/ac/path_layout.ui")]
pub struct AcPathLayout;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcPathLayout {}

/// 片段： 滑动操作 SwipeLayout
#[view("ui/ac/swipe_layout.ui")]
pub struct AcSwipeLayout;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcSwipeLayout {}

/// 片段： 行为联动动画 BehaviorAnimation
#[view("ui/ac/behavior_animation.ui")]
pub struct AcBehaviorAnimation;
#[huiyu_gui::huiyu_gui_macros::view_impl]
impl AcBehaviorAnimation {}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    /// 所有分类片段与宿主 shell 都应注册到视图工厂
    #[test]
    fn ac_views_are_registered() {
        let names = [
            "ui/ac/all_components",
            "ui/ac/overview", "ui/ac/button", "ui/ac/label", "ui/ac/link", "ui/ac/input", "ui/ac/textarea",
            "ui/ac/choice", "ui/ac/select", "ui/ac/slider", "ui/ac/progress", "ui/ac/image", "ui/ac/qrcode",
            "ui/ac/badge", "ui/ac/divider", "ui/ac/collapse", "ui/ac/list_tree", "ui/ac/table", "ui/ac/tab",
            "ui/ac/date", "ui/ac/tooltip", "ui/ac/canvas", "ui/ac/chart", "ui/ac/grid", "ui/ac/dialog",
            "ui/ac/carousel", "ui/ac/form", "ui/ac/nested_scrollview", "ui/ac/media", "ui/ac/animation",
            "ui/ac/nav_api", "ui/ac/menu_toolbar_api", "ui/ac/upload", "ui/ac/dialog_api",
            "ui/ac/surface", "ui/ac/mask", "ui/ac/pagination", "ui/ac/color_picker", "ui/ac/cascader",
            "ui/ac/context_menu",
            "ui/ac/keyboard",
            "ui/ac/tree_select",
            "ui/ac/scene3d",
            "ui/ac/path_animation",
            "ui/ac/path_layout",
            "ui/ac/swipe_layout",
            "ui/ac/behavior_animation",
            "ui/ac/speed_dial",
            "ui/ac/float_layout",
            "ui/ac/drawer",
            "ui/ac/code_editor",
            "ui/ac/dropdown_content",
            "ui/ac/table_page",
        ];
        for name in names {
            assert!(global_api::create_view(name).is_some(), "view '{}' not registered", name);
        }
    }

    /// **宏真身**守护：`#[view_impl]` 派生的视图必须自带类型识别口，
    /// 业务零代码即可被跨视图门面 downcast 回具体类型并改写 `Vec<T>` 绑定字段。
    ///
    /// 为什么落在 example 而不是 core：core 侧只能验 trait 缺省（手写视图返 `None`）与手写覆写，
    /// 真正服务业务的**宏展开产物**在 core 里造不出来。若 `view_impl` 漏生成 `as_any`，
    /// 跨视图写会静默退化成 `ViewAccessError::NoTypeIdentity`（编译照过、页面照跑），
    /// 只有这里能抓到。顺带守住「新增口子不得干扰 `set_field` 既有回写」。
    #[test]
    fn macro_derived_views_offer_type_identity_for_cross_view_write() {
        // ① 集合字段（`set_field` 对 `Vec<T>` 是空臂、到不了）只能经 `as_any_mut` 写进去
        let mut view = global_api::create_view("ui/ac/all_components").unwrap();
        let any = view.as_any().expect("#[view_impl] 应代生 as_any，不该落到 trait 缺省的 None");
        let rows_before = any
            .downcast_ref::<super::AllComponents>()
            .expect("downcast 应命中具体视图类型")
            .list_data
            .len();

        {
            let model = view
                .as_any_mut()
                .expect("宏同样应代生 as_any_mut")
                .downcast_mut::<super::AllComponents>()
                .expect("可变 downcast 应命中同一类型");
            model.list_data.push(super::AcListItem::new("跨视图写入的行"));
        }

        let model = view.as_any().unwrap().downcast_ref::<super::AllComponents>().unwrap();
        assert_eq!(model.list_data.len(), rows_before + 1, "跨视图写应落到模型本体，而非临时副本");
        assert_eq!(model.list_data.last().map(|r| r.value.as_str()), Some("跨视图写入的行"));

        // ② 标量回写通道不因本口子改变（两条路各司其职，无耦合）
        view.set_field("badge_count", "9");
        assert_eq!(
            view.as_any().unwrap().downcast_ref::<super::AllComponents>().unwrap().badge_count,
            "9",
            "as_any 不应影响 set_field 的既有回写行为"
        );

        // ③ 单元结构体视图（无任何字段）也应代生成功——覆盖宏对「空字段」形态的处理
        let bare = global_api::create_view("ui/ac/behavior_animation").unwrap();
        assert!(
            bare.as_any()
                .and_then(|a| a.downcast_ref::<super::AcBehaviorAnimation>().map(|_| ()))
                .is_some(),
            "单元结构体视图同样应可被识别并 downcast"
        );
    }

    /// 全量无头自测：以**实际工厂注册表**为准，逐个建视图实例并把整段 DSL 交给解析器走一遍。
    ///
    /// 存在理由：上面的 `ac_views_are_registered` 用的是手写名单，会与实际注册的页面漂移
    /// （新增示例忘了登记，门禁照样绿）。这里改成枚举 `VIEW_FACTORY_REGISTRY`，覆盖 launcher
    /// 各独立页（camera/microphone/html/richtext/custom_component/network/usb/permissions/…）、
    /// exam 全套与所有 ac 片段——任何一页「建实例 panic」或「DSL 解析失败」都会被本测试抓到。
    /// 这是「example 全部组件功能」在无 OS 输入合成条件下可证的最低口径（可建 + 语法/结构可解析）。
    #[test]
    fn every_registered_view_creates_and_parses() {
        use huiyu_gui::core::ui::builder::UiBuilder;

        let names = global_api::registered_view_names();
        // 下限守住「枚举真的生效」：至少覆盖上面手写清单里的全部 ac 页。
        assert!(
            names.len() >= 48,
            "注册视图仅 {} 个，枚举可能未取到工厂表",
            names.len()
        );
        eprintln!("全量自测覆盖已注册视图 {} 个", names.len());
        for name in &names {
            let view = global_api::create_view(name)
                .unwrap_or_else(|| panic!("view '{name}' 在工厂表里却建不出实例"));
            let ui = view.get_ui_content();
            UiBuilder::parse(ui).unwrap_or_else(|e| panic!("{name} DSL 解析失败：{e}"));
        }
    }

    /// 全部分类片段的语法守护：片段只在宏展开期被内嵌为字符串，语法问题（如串内裸写
    /// `\"` 转义——词法器的字符串规则不支持转义、会在运行期切页时 panic）要到运行期才暴露。
    /// 这里按 `PAGES` 逐页解析一遍，把问题前移到测试。
    #[test]
    fn all_snippets_parse() {
        for name in super::PAGES {
            let view = global_api::create_view(name)
                .unwrap_or_else(|| panic!("view '{name}' 未注册"));
            let ui = view.get_ui_content();
            huiyu_gui::core::ui::builder::UiBuilder::parse(ui)
                .unwrap_or_else(|e| panic!("{name} 片段解析失败：{e}"));
        }
    }

    /// 片段语法守护：`.ui` 在宏展开期只被内嵌为字符串，语法/属性写法错误要等运行期
    /// `update_region_from_view` 才暴露，故把「片段能被 DSL 解析器接受」前移到测试。
    /// 这里盯的是 choice 片段里新增的 Switch 颜色 / 尺寸写法。
    #[test]
    fn choice_snippet_parses() {
        let view = global_api::create_view("ui/ac/choice").unwrap();
        let ui = view.get_ui_content();
        huiyu_gui::core::ui::builder::UiBuilder::parse(ui)
            .unwrap_or_else(|e| panic!("ui/ac/choice 片段解析失败：{e}"));
    }

    /// slider 片段的垂直示例守护：先确认整段仍可解析，再走「解析 → 布局 → 建控件」全链路，
    /// 确认 `orientation: vertical` 真的落到控件上。`orientation` 是 `LayoutDirection`，
    /// 不在派生宏支持的类型表里，运行期 `set_attr` 无效——只有 widget_factory 建控件时读取
    /// 才生效，若不校验，示例写成「看着对但方向没变」也不会被发现。
    #[test]
    fn slider_snippet_applies_vertical_orientation() {
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

        /// 递归统计真正带 `orientation: vertical` 的 Slider 节点
        /// （不复用说明文案里的同名字样，只看解析结果）。
        fn count_vertical_sliders(nodes: &[Component]) -> usize {
            nodes
                .iter()
                .map(|n| {
                    let here = usize::from(
                        n.tag == "Slider"
                            && matches!(
                                n.attributes.get("orientation"),
                                Some(AttrValue::String(s)) if s == "vertical"
                            ),
                    );
                    here + count_vertical_sliders(&n.children)
                })
                .sum()
        }

        let view = global_api::create_view("ui/ac/slider").unwrap();
        let ui = view.get_ui_content();
        huiyu_gui::core::ui::builder::UiBuilder::parse(ui)
            .unwrap_or_else(|e| panic!("ui/ac/slider 片段解析失败：{e}"));
        assert_eq!(
            count_vertical_sliders(&parse_layout(ui)),
            4,
            "片段应保留 4 个垂直方向示例"
        );

        let comps = parse_layout(
            r#"Slider { width: 32px height: 140px orientation: vertical min: 0 max: 200
                       value: 120 step: 10 track-thickness: 6px show-value: true }"#,
        );
        assert_eq!(comps.len(), 1, "DSL 应解析出单个 Slider");
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Slider 应被工厂创建");
        let w = ptr.lock().unwrap();
        let slider = w
            .as_any()
            .downcast_ref::<huiyu_gui::core::component::widget::slider::Slider>()
            .expect("应可 downcast 回 Slider");
        assert_eq!(
            slider.orientation,
            huiyu_gui::core::component::widget::common::LayoutDirection::Vertical,
            "orientation: vertical 必须由工厂在创建期读入"
        );
        assert_eq!(slider.track_thickness, 6.0);
        assert_eq!(slider.value, 120.0);
    }

    /// badge 片段的示例守护：先确认整段仍可解析，再核对「偏移与字号 / 隐藏与零值 /
    /// 包裹图标」三段示例都还在，并走一遍「解析 → 布局 → 建控件」确认属性真的落到控件上。
    /// 这些属性只由工厂在创建期读取，DSL 里写成错的属性名不会报错、只会在页面上「没效果」，
    /// 故需要测试盯住。
    #[test]
    fn badge_snippet_examples_apply() {
        use huiyu_gui::core::component::widget::badge::Badge;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, Component};

        /// 递归统计满足条件的 Badge 节点（说明文案里的同名字样不参与，只看解析结果）
        fn count_badges(nodes: &[Component], pred: &dyn Fn(&Component) -> bool) -> usize {
            nodes
                .iter()
                .map(|n| {
                    let here = usize::from(n.tag == "Badge" && pred(n));
                    here + count_badges(&n.children, pred)
                })
                .sum()
        }
        let has_attr = |n: &Component, key: &str| n.attributes.contains_key(key);

        let view = global_api::create_view("ui/ac/badge").unwrap();
        let ui = view.get_ui_content();
        huiyu_gui::core::ui::builder::UiBuilder::parse(ui)
            .unwrap_or_else(|e| panic!("ui/ac/badge 片段解析失败：{e}"));
        let comps = parse_layout(ui);
        assert!(
            count_badges(&comps, &|n| has_attr(n, "offset-x")) >= 3,
            "片段应保留偏移示例（正/负偏移 + 图标偏移）"
        );
        assert!(
            count_badges(&comps, &|n| has_attr(n, "hidden")) >= 2,
            "片段应保留 hidden 示例"
        );
        assert!(
            count_badges(&comps, &|n| has_attr(n, "show-zero")) >= 2,
            "片段应保留 show-zero 示例"
        );
        assert!(
            count_badges(&comps, &|n| has_attr(n, "font-size")) >= 2,
            "片段应保留标记字号示例"
        );
        assert_eq!(
            count_badges(&comps, &|n| n.children.iter().any(|c| c.tag == "Image")),
            4,
            "片段应保留 4 个包裹 Image 的示例"
        );

        // 属性 → 控件：负偏移、字号、隐藏与零值都必须由工厂读入
        let comps = parse_layout(
            r#"Badge { width: 60px height: 32px value: "0" show-zero: false hidden: true
                       offset-x: -6px offset-y: 4px font-size: 16px
                       Image { src: "assets/image/bubble.png" width: 40px height: 40px } }"#,
        );
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Badge 应被工厂创建");
        let w = ptr.lock().unwrap();
        let badge = w
            .as_any()
            .downcast_ref::<Badge>()
            .expect("应可 downcast 回 Badge");
        assert!(badge.hidden, "hidden: true 只隐藏标记、内容照常绘制");
        assert!(!badge.show_zero);
        assert_eq!(badge.offset_x, -6.0, "负偏移应原样保留");
        assert_eq!(badge.offset_y, 4.0);
        assert_eq!(badge.font_size, 16.0);
        assert_eq!(badge.content_count(), 1, "包裹的 Image 应作为内容子件被创建");
    }

    /// List 点击后「选中行 == 悬停行」守护：`draw_item_background` 对 selected 与 hovered
    /// 各画一次，悬停索引一旦陈旧（ScrollView 滚动只移内容、不产生 MouseMoveEvent）就会
    /// 出现「点 A 亮 A、另一行也亮」。这里锁定按下/提交会把行级悬停钉到命中行，
    /// 且行高取行模板高度（85px 落第 2 行而非按默认 50px 算出的第 1 行）。
    #[test]
    fn list_click_pins_hover_to_clicked_row() {
        use huiyu_gui::core::component::widget::list::List;
        use huiyu_gui::core::operation::hoverable::Hoverable;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"List { width: 300px height: 200px item-count: 5
                      ListItemLayout { HLayout { height: 40px width: match_parent } } }"#,
        );
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        // 建控件阶段不落布局，命中前先给出与绘制一致的几何
        w.set_position(0.0, 0.0);
        w.set_size(300.0, 200.0);
        let list = w
            .as_any_mut()
            .downcast_mut::<List>()
            .expect("应可 downcast 回 List");

        list.handle_mouse_move(10.0, 5.0);
        assert_eq!(list.get_hovered_index(), Some(0), "光标在第 0 行");
        // 第 2 行占 [80,120)
        list.handle_mouse_pressed(10.0, 85.0);
        assert_eq!(
            list.get_hovered_index(),
            Some(2),
            "按下即把行级悬停钉到命中行（否则旧悬停行会一起亮）"
        );
        let _ = list.build_pending_click_events(1);
        assert_eq!(list.get_selected_index(), Some(2), "行高按模板 40px 命中，应选中第 2 行");
        assert_eq!(
            list.get_hovered_index(),
            Some(2),
            "提交后悬停必须归到选中行，否则会多亮一行"
        );
    }

    /// 数据换源后行级状态必须失效：行数一变，同一索引就指向另一项，旧选中/悬停会「串」到
    /// 新数据的同号行；越界滚动偏移还会让命中行整体错位（点这行、亮别的行）。
    #[test]
    fn list_data_reload_resets_stale_row_state() {
        use huiyu_gui::core::component::widget::list::List;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"List { width: 300px height: 100px item-count: 8
                      ListItemLayout { HLayout { height: 40px width: match_parent } } }"#,
        );
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        w.set_position(0.0, 0.0);
        w.set_size(300.0, 100.0);
        let list = w
            .as_any_mut()
            .downcast_mut::<List>()
            .expect("应可 downcast 回 List");

        // 选中第 2 行并滚到内容底部（8×40=320 > 100，可滚 220）
        list.handle_mouse_pressed(10.0, 85.0);
        let _ = list.build_pending_click_events(1);
        assert_eq!(list.get_selected_index(), Some(2));
        list.scroll_offset = 220.0;

        // 行数变化（8 → 3）：旧索引已指向别的项 → 选中与悬停一并作废
        list.set_data(vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(
            list.get_selected_index(),
            None,
            "换数据后旧选中不得串到新数据的同号行"
        );
        assert_eq!(list.get_hovered_index(), None);
        // 内容缩为 3×40=120（可滚 20）：越界偏移必须钳回，否则命中行整体上移错位
        assert_eq!(list.scroll_offset, 20.0, "越界滚动偏移应钳回新内容的可滚上限");

        // 行数不变视为原地刷新：保留高亮（仅防越界）
        list.handle_mouse_pressed(10.0, 45.0);
        let _ = list.build_pending_click_events(1);
        let selected = list.get_selected_index();
        assert!(selected.is_some(), "按下应命中一行");
        list.set_data(vec!["x".to_string(), "y".to_string(), "z".to_string()]);
        assert_eq!(
            list.get_selected_index(),
            selected,
            "行数不变视为原地刷新，选中应保留"
        );
    }

    /// 行高口径唯一：模板 40px 时，命中、拖动行框、插入线、落点插入位全部按 40px 计算。
    /// 退回 `item_height`（陈旧值 50）会让拖动行框/插入线整体偏一行，落点也插错位置。
    #[test]
    fn list_row_geometry_follows_template_height() {
        use huiyu_gui::core::component::widget::list::List;
        use huiyu_gui::core::component::widget::widget_trait::Widget;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"List { width: 300px height: 100px item-count: 8
                      ListItemLayout { HLayout { height: 40px width: match_parent } } }"#,
        );
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        w.set_position(0.0, 0.0);
        w.set_size(300.0, 100.0);
        let list = w
            .as_any_mut()
            .downcast_mut::<List>()
            .expect("应可 downcast 回 List");
        // 模拟几何分叉：item_height 仍是默认 50，绘制/命中口径是模板的 40
        list.item_height = 50.0;

        let (idx, _, (_, ry, rw, rh)) = list.hit_drag_item(10.0, 45.0).expect("第 1 行应命中");
        assert_eq!(idx, 1);
        assert_eq!((ry, rh), (40.0, 40.0), "拖动行框应按模板行高 40px 定位与取高");
        assert_eq!(rw, 300.0);
        assert_eq!(
            list.drag_insert_rect(2).map(|r| r.1),
            Some(79.0),
            "插入线画在第 2 行上沿（2×40-1）"
        );
        assert_eq!(
            list.drop_index_at(10.0, 95.0),
            Some(2),
            "落点插入位按 40px 行高换算，不应按 50px 算成第 1 行"
        );
    }

    /// CheckBox 的文字样式由属性决定、与勾选态无关：创建期 font-size / font-family /
    /// font-weight / color 都要落到控件字段上，且勾选/取消勾选不得改动它们。
    #[test]
    fn checkbox_text_style_attrs_reach_component() {
        use huiyu_gui::core::component::widget::check_box::CheckBox;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"CheckBox { width: 200px height: 32px text: "选项" checked: true
                          font-size: 18px font-family: "SimSun" font-weight: bold color: #f56c6c }"#,
        );
        let layouts = huiyu_gui::huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("CheckBox 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        let cb = w
            .as_any_mut()
            .downcast_mut::<CheckBox>()
            .expect("应可 downcast 回 CheckBox");

        assert_eq!(cb.label, "选项");
        assert!(cb.checked);
        assert_eq!(cb.font_size, 18.0, "font-size 应落到字段");
        assert_eq!(cb.font_family, "SimSun", "font-family 应落到字段");
        assert_eq!(cb.font_weight, "bold", "font-weight 应落到字段");
        assert_eq!(cb.color.as_deref(), Some("#f56c6c"), "color 应落到字段");

        // 取消勾选只切状态位，文字样式字段保持原值
        cb.toggle();
        assert!(!cb.checked);
        assert_eq!(cb.font_size, 18.0);
        assert_eq!(cb.font_weight, "bold");
        assert_eq!(cb.color.as_deref(), Some("#f56c6c"));
    }

    // ----------  演示页守护（五处同步的 ⑤） ----------
    //
    // 与 `g3_grid_page_*` 同族：演示页是这套语义的第一手示范，改版时声明会漏、数字会漂，
    // 而「漏一档」（比如两段网格只写了一段、委托模板掉了）在肉眼截图里几乎看不出来。
    // 这里既钉**覆盖面**（D4 两档列数语义 + D5 三个代理属性都真写在页面上），也钉**落位关系**
    // （把页面 DSL 直接喂给 `locate` → `create_widget`，只比页内自洽的关系量，
    // 不抄组件金标的绝对数字——抄来的数字会随改版失效）。

    /// 取 `ui/ac/list_tree` 片段，包一层 Window 后走真实布局管线，返回 (DSL 节点, 布局结果) 双树。
    fn list_tree_page() -> (Vec<Component>, Vec<huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult>) {
        use huiyu_gui::huiyu_gui_ui::tree::locate::locate;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;
        let view = global_api::create_view("ui/ac/list_tree").unwrap();
        let ui = view.get_ui_content();
        let dsl = format!("Window {{ width: 900 height: 700 {ui} }}");
        let comps = parse_layout(&dsl);
        (comps.clone(), locate(&comps))
    }

    /// 并行下钻收集指定 tag 的 (声明节点, 几何结果) 对（两者按子序 1:1 对齐）。
    fn collect_nodes<'a>(
        nodes: &'a [Component],
        layouts: &'a [huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult],
        tag: &str,
        out: &mut Vec<(&'a Component, &'a huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult)>,
    ) {
        for (n, l) in nodes.iter().zip(layouts.iter()) {
            if n.tag == tag {
                out.push((n, l));
            }
            collect_nodes(&n.children, &l.children, tag, out);
        }
    }

    /// 覆盖面 + 落位：两段 GridView 都得绑数据、带委托模板，且两档列数语义与「模板高度优先」
    /// 在走完整链路（解析 → 布局 → 建控件）后仍然成立。
    #[test]
    fn d4_grid_demo_page_wires_delegate_and_columns() {
        use huiyu_gui::core::component::widget::grid_view::GridView;
        use huiyu_gui::core::component::widget::widget_trait::create_widget;
        let (comps, layouts) = list_tree_page();
        let mut grids = Vec::new();
        collect_nodes(&comps, &layouts, "GridView", &mut grids);
        assert_eq!(grids.len(), 2, "演示页应有「固定列数」与「列数自适应」两段 GridView");

        for (node, _) in &grids {
            assert!(
                matches!(node.attributes.get("data"), Some(AttrValue::Interpolation(f)) if f == "grid_data"),
                "GridView 未绑 data: {{{{grid_data}}}}（改用静态 count 会让演示脱离模型）"
            );
            assert!(
                node.children.iter().any(|c| c.tag == "GridItemLayout"),
                "GridView 缺 GridItemLayout 委托模板 ⇒ 页面上会是清一色空格"
            );
        }

        // 建控件时按 DSL 声明灌 200 格（真机上这个数来自 `data:` 绑定回填，此处等价）。
        let measure = |node: &Component, l: &huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult| -> (usize, f32, usize) {
            let ptr = create_widget(node, l, 1.0).expect("GridView 应被工厂创建");
            let mut w = ptr.lock().unwrap();
            let g = w
                .as_any_mut()
                .downcast_mut::<GridView>()
                .expect("应可 downcast 回 GridView");
            g.set_item_count(200);
            let vr = g.visible_cells();
            (g.column_count(), g.row_pitch(), vr.end - vr.start)
        };

        // ① 显式档：写了 `columns` 就说了算，与宽度无关；行步进 = 模板自报高 76 + cell-gap 8。
        let fixed = grids.iter().find(|(n, _)| n.attributes.contains_key("columns")).expect("固定列数那段");
        let (cols, pitch, walked) = measure(fixed.0, fixed.1);
        assert_eq!(cols, 4, "`columns: 4` 应压过宽度反推");
        assert_eq!(pitch, 84.0, "行步进应取委托模板的 height 76 + gap 8（模板高优先于 cell-height）");
        assert!(walked < 4 * 8, "视口 220px 只该走屏上几行，实测每帧遍历 {walked} 格");

        // ② 自适应档：列数由宽度反推，且「再加一列就放不下」——用实测盒宽自检，与窗口尺寸无关。
        let auto = grids.iter().find(|(n, _)| n.attributes.contains_key("min-cell-width")).expect("自适应那段");
        assert!(!auto.0.attributes.contains_key("columns"), "自适应那段不该再写 columns");
        let ptr = create_widget(auto.0, auto.1, 1.0).expect("GridView 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        let g = w.as_any_mut().downcast_mut::<GridView>().unwrap();
        let min_w = g.min_cell_width;
        let gap = g.cell_gap;
        let cols = g.column_count();
        assert!(cols >= 2, "900px 宽的页面上自适应档至少该有两列，got {cols}");
        assert!(
            (cols as f32) * (min_w + gap) - gap <= g.width + 0.5
                && (cols as f32 + 1.0) * (min_w + gap) - gap > g.width,
            "自适应列数 {cols} 与宽度 {} 不自洽（min={min_w}, gap={gap}）",
            g.width
        );
        // 模板是个没写 height 的 Label ⇒ 行步进回落到 cell-height 56 + gap 6
        assert_eq!(g.row_pitch(), 62.0, "模板未自报高度时应回落 cell-height");
    }

    /// D5：演示列表必须把 `sort-by` / `sort-order` / `filter-by` 写在 DSL 上，
    /// 而关键词走命令式 `set_filter`（不占模型字段）⇒ 页面上不该出现 `filter-text`。
    /// 再验一遍「代理生效时源序不动」：按 value 降序建表后，源第 0 项仍在表里、
    /// 但它的视图行号已不是 0——这正是业务侧 @click 拿到源下标的依据。
    #[test]
    fn d5_proxy_demo_page_declares_sort_and_filter() {
        use huiyu_gui::core::component::widget::list::List;
        use huiyu_gui::core::component::widget::widget_trait::create_widget;
        let (comps, layouts) = list_tree_page();
        let mut lists = Vec::new();
        collect_nodes(&comps, &layouts, "List", &mut lists);
        let proxy = lists
            .iter()
            .find(|(n, _)| matches!(n.attributes.get("id"), Some(AttrValue::String(s)) if s == "ac_proxy_list"))
            .expect("演示页缺少 id=\"ac_proxy_list\" 的 D5 代理列表");
        for key in ["sort-by", "sort-order", "filter-by", "data"] {
            assert!(proxy.0.attributes.contains_key(key), "D5 演示列表缺属性 {key}");
        }
        assert!(
            !proxy.0.attributes.contains_key("filter-text"),
            "过滤关键词由搜索框经 set_filter 命令式下发，不该绑成模型字段"
        );

        let ptr = create_widget(proxy.0, proxy.1, 1.0).expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        let list = w.as_any_mut().downcast_mut::<List>().expect("应可 downcast 回 List");
        // 与 proxy_data 同源的一组乱序文本（首项「葡萄」在升序表里必不在第 0 行）
        let items: Vec<String> = ["葡萄", "苹果", "樱桃", "香蕉", "枇杷", "橙子"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        list.set_data(items.clone());
        list.set_sort("value", "asc");
        let asc_head = list.get_item_display_value(0).unwrap_or_default();
        let view_of_first_source = list.view_index_of(0);
        assert_ne!(asc_head, items[0], "升序后视图首行不该还是源第 0 项");
        assert_ne!(view_of_first_source, Some(0), "源第 0 项在升序视图里已不在第 0 行");
        assert_eq!(list.effective_row_count(), items.len(), "未过滤 ⇒ 视图行数 = 源条数");

        // 过滤：清关键词必须回到全量（不是白屏），这是 D5 判据里最容易写反的一条
        list.set_filter("value", "子");
        let hit = list.effective_row_count();
        assert!(hit > 0 && hit < items.len(), "「子」应筛掉一部分而非全灭/全留，got {hit}");
        list.set_filter("value", "");
        assert_eq!(list.effective_row_count(), items.len(), "清空关键词后必须回到全量");
        // 源始终没被改动：数据侧仍是灌进去的那个序
        for (i, want) in items.iter().enumerate() {
            assert_eq!(list.get_item_display_value(list.view_index_of(i).unwrap()), Some(want.clone()), "源第 {i} 项内容应保持不变");
        }
    }

    // ----------  网格四项增强的演示页守护（五处同步的 ⑤） ----------
    //
    // 存在理由与 `g1c_page_*` 同族：演示页是用户对这套语义的第一手示范，页面改版时
    // 数字会漂、声明会漏，而「漏一档」在肉眼截图里几乎看不出来。故这里既钉**覆盖面**
    // （四项都得真的写在页面上），也钉**落位关系**（把页面 DSL 直接喂给 `locate`，
    // 只比页内自洽的关系量，不抄 `locate.rs` 金标的绝对数字——抄来的数字会随改版失效）。

    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    /// 取 `ui/ac/grid` 片段，包一层 Window 后走真实布局管线，返回 (DSL 节点, 布局结果) 双树。
    /// 两者按子序 1:1 对齐（`locate` 对每个子节点恰产出一个结果，含 hidden 占位），
    /// 因此可以边读声明边读几何，无需靠下标猜哪块网格是哪块。
    fn grid_page() -> (Vec<Component>, Vec<huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult>) {
        use huiyu_gui::huiyu_gui_ui::tree::locate::locate;
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;
        let view = global_api::create_view("ui/ac/grid").unwrap();
        let ui = view.get_ui_content();
        let dsl = format!("Window {{ width: 1080 height: 720 {ui} }}");
        let comps = parse_layout(&dsl);
        (comps.clone(), locate(&comps))
    }

    /// 并行下钻收集所有 `GridLayout` 节点对（声明 + 几何）。
    fn collect_grids<'a>(
        nodes: &'a [Component],
        layouts: &'a [huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult],
        out: &mut Vec<(&'a Component, &'a huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult)>,
    ) {
        for (n, l) in nodes.iter().zip(layouts.iter()) {
            if n.tag == "GridLayout" {
                out.push((n, l));
            }
            collect_grids(&n.children, &l.children, out);
        }
    }

    /// 数值属性取值（未写 / 非数值都按 0，与各消费点同口径）；`space: 10px` → 10.0。
    fn grid_num(node: &Component, key: &str) -> f32 {
        match node.attributes.get(key) {
            Some(AttrValue::Number(v, _)) => *v,
            _ => 0.0,
        }
    }

    /// 覆盖面：四项能力必须逐个出现在页面上，且既有的三个老网格一字未改（零回归的现场证据）。
    #[test]
    fn g3_grid_page_declares_every_delivered_semantics() {
        let view = global_api::create_view("ui/ac/grid").unwrap();
        let ui = view.get_ui_content();
        for form in [
            "col-span: 2",
            "row-span: 2",
            "flow: column",
            "auto-fit: true",
            "min-cell-width: 120px",
            "h-align: center",
            "v-align: top",
        ] {
            assert!(ui.contains(form), "G3 演示页缺少声明: {form}");
        }
        // 3 个既有网格 + 4 个 G3 新网格
        assert_eq!(ui.matches("GridLayout {").count(), 7, "网格总数应为 3 旧 + 4 新");
        // 老网格一字未改：既有标题与 8 枚可点 Button（3 列网格 6 枚 + 两列网格 2 枚）都还在
        assert!(ui.contains("GridLayout 网格布局（3 列）"), "既有 3 列网格标题被改动");
        assert_eq!(ui.matches("@click: \"on_button_click\"").count(), 8, "既有网格里的可点按钮数不应变化");
    }

    /// 落位关系：跨格、列优先、auto-fit、单元格内对齐各钉一条页内自洽的量。
    #[test]
    fn g3_grid_page_places_items_per_the_delivered_semantics() {
        use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;
        let (comps, layouts) = grid_page();
        let mut grids = Vec::new();
        collect_grids(&comps, &layouts, &mut grids);
        assert_eq!(grids.len(), 7, "页面应有 7 个 GridLayout");

        // 通用不变式（判据 6 的布局侧代偿）：任何格子都不得越出所在网格的盒外
        for (_, grid) in &grids {
            for ch in &grid.children {
                assert!(
                    ch.x + ch.width <= grid.x + grid.width + 0.5 && ch.y + ch.height <= grid.y + grid.height + 0.5,
                    "网格子件越界: box=({},{},{},{}) grid=({},{},{},{})",
                    ch.x, ch.y, ch.width, ch.height, grid.x, grid.y, grid.width, grid.height
                );
            }
        }

        let approx = |a: f32, b: f32| (a - b).abs() < 0.5;
        let find = |pred: &dyn Fn(&Component) -> bool| -> (Component, LayoutResult) {
            grids
                .iter()
                .find(|(n, _)| pred(n))
                .map(|(n, l)| ((*n).clone(), (*l).clone()))
                .expect("缺少对应的 G3 演示网格")
        };

        // ① 跨格：col-span:2 的宽 == 2×单格宽 + 1×space；row-span:2 同理（判据 4 口径）
        let (span_node, span_grid) = find(&|n| n.children.iter().any(|c| c.attributes.contains_key("col-span")));
        let space = grid_num(&span_node, "space");
        let cell_w = span_grid.children.iter().map(|c| c.width).fold(f32::INFINITY, f32::min);
        let cell_h = span_grid.children.iter().map(|c| c.height).fold(f32::INFINITY, f32::min);
        let wide = span_grid.children.iter().map(|c| c.width).fold(0.0f32, f32::max);
        let tall = span_grid.children.iter().map(|c| c.height).fold(0.0f32, f32::max);
        assert!(approx(wide, 2.0 * cell_w + space), "col-span:2 宽应 2×{cell_w}+{space}, got {wide}");
        assert!(approx(tall, 2.0 * cell_h + space), "row-span:2 高应 2×{cell_h}+{space}, got {tall}");

        // ② 列优先：第 1、2 件同列不同行（行优先下这两件必同行），且第 3 件起新列
        let (flow_node, flow_grid) = find(&|n| n.attributes.contains_key("flow"));
        assert_eq!(flow_node.attributes.get("flow"), Some(&AttrValue::String("column".to_string())));
        let (c0, c1, c2) = (&flow_grid.children[0], &flow_grid.children[1], &flow_grid.children[2]);
        assert!(approx(c0.x, c1.x) && c1.y > c0.y, "flow: column 下第 2 件应落在第 1 件正下方: {c0:?} {c1:?}");
        assert!(c2.x > c0.x && approx(c2.y, c0.y), "泳道装满后第 3 件应起新列且回到首行: {c0:?} {c2:?}");

        // ③ auto-fit：列数 = floor((内容宽 + space) / (min + space))，且每格宽 ≥ min-cell-width
        //    内容宽取**实测**网格宽 ⇒ 与宿主窗口宽度无关（页面在 shell 里被换入时同样成立）
        let (fit_node, fit_grid) = find(&|n| n.attributes.contains_key("auto-fit"));
        let min_w = grid_num(&fit_node, "min-cell-width");
        let fspace = grid_num(&fit_node, "space");
        // 反推用的宽度口径与 locate 一致：网格盒宽再扣自身左右内边距
        let fit_pad = grid_num(&fit_node, "padding");
        let available = fit_grid.width - 2.0 * fit_pad;
        let expect_cols = (((available + fspace) / (min_w + fspace)).floor() as usize).max(1);
        let mut xs: Vec<f32> = fit_grid.children.iter().map(|c| c.x).collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        xs.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        assert_eq!(xs.len(), expect_cols, "auto-fit 反推列数与实际占用的列数不一致（可用宽 {available}）");
        let fit_cell = fit_grid.children.iter().map(|c| c.width).fold(0.0f32, f32::max);
        assert!(fit_cell >= min_w - 0.5, "auto-fit 的单元格宽 {fit_cell} 不应低于 min-cell-width {min_w}");

        // ④ 单元格内对齐：三枚子件同处一行的三个列 ⇒ 第 i 件的**本格**左缘 = 内容左缘 + i×(格宽+space)
        //    容器 `h-align/v-align: center` 作整格缺省（余量分一半），子件 `left/top` 覆盖（余量为零），
        //    `match_parent` 子件 free≡0 ⇒ 位移恒零（这条正是既有页面不变的结构性保证）。
        let (align_node, align_grid) = find(&|n| n.attributes.contains_key("h-align"));
        assert_eq!(align_grid.children.len(), 3, "对齐演示网格应有三枚子件");
        // 单行三列的**声明侧**证明：columns 3 + 3 枚子件 ⇒ rows = ceil(3/3) = 1，
        // 于是 DSL 顺序即列序，第 i 件的本格左缘可直接按列换算得出。
        // （不能反过来用「三件 y 相同」当前提——纵向对齐本身就会把它们移出各自的格顶。）
        assert_eq!(grid_num(&align_node, "columns"), 3.0, "对齐演示网格应声明 3 列");
        let aspace = grid_num(&align_node, "space");
        let apad = grid_num(&align_node, "padding");
        let start_x = align_grid.x + apad;
        let start_y = align_grid.y + apad;
        // 格宽/格高取 match_parent 那枚的盒尺寸：它恰好铺满整格，是页内可测的轨道基准
        let cell_w = align_grid.children.iter().map(|c| c.width).fold(0.0f32, f32::max);
        let cell_h = align_grid.children.iter().map(|c| c.height).fold(0.0f32, f32::max);
        let offs_x: Vec<f32> = align_grid
            .children
            .iter()
            .enumerate()
            .map(|(i, c)| c.x - (start_x + i as f32 * (cell_w + aspace)))
            .collect();
        assert!(
            approx(offs_x[0], (cell_w - align_grid.children[0].width) / 2.0),
            "容器 h-align: center 应把本格余量分一半, got {}",
            offs_x[0]
        );
        assert!(
            approx(offs_x[1], 0.0),
            "子件 h-align: left 应压过容器缺省贴**本格**左缘, got {}",
            offs_x[1]
        );
        assert!(approx(offs_x[2], 0.0), "match_parent 子件的横向位移应恒 0, got {}", offs_x[2]);
        assert!(
            approx(
                align_grid.children[0].y - start_y,
                (cell_h - align_grid.children[0].height) / 2.0
            ),
            "容器 v-align: center 应把本格余量分一半, got {}",
            align_grid.children[0].y - start_y
        );
        assert!(
            approx(align_grid.children[1].y, start_y),
            "子件 v-align: top 应贴本格上缘, got {}",
            align_grid.children[1].y - start_y
        );
    }

    /// shell 必须含 content_slot 插槽；每个片段必须有非空内容
    #[test]
    fn shell_has_slot_and_snippets_parse() {
        let shell = global_api::create_view("ui/ac/all_components").unwrap();
        let ui = shell.get_ui_content();
        assert!(ui.contains("content_slot"), "all_components missing content_slot");
        assert!(!ui.contains("StackedWidget"), "all_components shell should not use StackedWidget");
        // content_slot 首帧默认内容已由 Include 内联「总览」片段：总览专有文本与回调应出现在 shell 烤入内容中，
        // 从而首屏直接完整呈现（旧稀疏占位写法此处只会「欢迎来到」、无分组按钮）。
        assert!(ui.contains("on_overview_jump"), "overview not inlined into shell slot");
        assert!(ui.contains("基础组件"), "overview groups not inlined into shell slot");
        for name in ["ui/ac/button", "ui/ac/canvas", "ui/ac/dialog"] {
            let v = global_api::create_view(name).unwrap();
            assert!(!v.get_ui_content().trim().is_empty(), "snippet '{}' empty content", name);
        }
    }

    ///  回灌节流**惰性 opt-in** 的三态守护：宏视图默认必须交出 `None`（「未知」⇒ 框架全量），
    /// 只有显式 `mark_dirty` 到**集合类绑定字段**（`Vec<T>`）才转入 `Some(..)`。
    ///
    /// 存在理由： 的宏生成实现曾无条件返回 `Some(&self.dirty_fields)`，而 `Some(&[])` 的
    /// 语义是「本轮无字段变 ⇒ 整轮回灌跳过」——于是每一个忘了登记脏字段的视图都稳定复现
    /// 「换页码高亮会动、行数据不变」（高亮走标量快照自动重放、行集走脏集，而脏集从未被填过）。
    /// 这条判据只能钉在**宏生成物**上：core 侧单测只看得到手写 `impl View` 替身，测不到真正的
    /// 默认结局。故用本仓自带的最坏现场（分页演示：`paged_current` 标量 + `paged_data` 行集）做锚。
    #[test]
    fn collection_throttle_is_lazy_opt_in() {
        use huiyu_gui::core::ui::view::View;

        // ① 默认：从未标脏 ⇒ `None` ⇒ 框架走全量回灌（与  之前逐字一致）。
        let mut v = super::AllComponents::new();
        assert!(v.dirty_fields().is_none(), "宏视图默认不该参与节流");

        // ② 标量字段的标脏与 widget→model 回写都**不**打开开关：这正是报障场景的两条入口
        //    （Pagination 回写 `paged_current` 后，`paged_data` 的切片必须仍能被回灌）。
        v.mark_dirty("paged_current");
        v.set_field("paged_status", "共 30 条");
        assert!(v.dirty_fields().is_none(), "标量属性不该把视图拖进节流");

        // ③ 显式标到 `Vec<T>` 绑定字段 ⇒ 参与，脏集按登记顺序原样交出。
        v.mark_dirty("paged_data");
        let names: Vec<String> = v.dirty_fields().expect("标过集合字段后应参与节流").to_vec();
        assert_eq!(
            names, ["paged_current", "paged_status", "paged_data"],
            "脏集应逐条保留此前登记的字段名（多标只是多回灌一条）"
        );

        // ④ opt-in 粘住：清脏后回到「参与且本轮无改动」（⇒ Skip），不再静默退回全量。
        v.clear_dirty();
        assert!(
            v.dirty_fields().is_some_and(|d| d.is_empty()),
            "清脏后应留在节流态，而非静默退回全量"
        );
    }

    /// 无集合字段的视图（单元结构体 + 空 `impl`）：判定函数恒 `false`，标脏也不会误开节流。
    ///
    /// 存在理由：`collection_names` 为空时宏走的是另一条生成分支（`matches!` 不接受空模式列表），
    /// 没件跑那条分支就等于让一个只在「零字段视图」上坏掉的错误长期隐身。
    #[test]
    fn view_without_vec_fields_never_opts_in() {
        use huiyu_gui::core::ui::view::View;

        let mut v = super::AcBehaviorAnimation::new();
        assert!(
            !super::AcBehaviorAnimation::__hyui_is_collection_field("anything"),
            "无 `Vec<T>` 字段的视图其集合名单应为空"
        );
        v.mark_dirty("whatever");
        assert!(v.dirty_fields().is_none(), "无集合字段的视图不该进入节流");
    }
}
