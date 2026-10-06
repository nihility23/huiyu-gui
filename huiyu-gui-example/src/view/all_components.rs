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
//! `Application::navigate_to_view("ac/all_components")` 在当前窗口内原地进入。

use tracing::debug;
use huiyu_gui_common::{value, Value};
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::component::widget::canvas::Canvas;
use huiyu_gui_core::component::widget::surface::Surface;
use huiyu_gui_core::event::Event;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_macros::{SelectOption, view};

/// 左侧分类导航项。字段名须为 `value`：List 模板 `$name` 取 `display_value()`，
/// 而后者约定读取 `value` 字段（见 list.rs）。
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ComponentItem {
    pub value: String,
}
impl ComponentItem {
    pub fn new(title: &str) -> ComponentItem {
        ComponentItem { value: title.to_string() }
    }
}

/// Select 下拉选项
#[derive(SelectOption, Clone)]
pub struct AcOption {
    #[label]
    pub label: String,
    #[value]
    pub value: String,
}
impl AcOption {
    pub fn new(value: &str, label: &str) -> AcOption {
        AcOption { label: label.to_string(), value: value.to_string() }
    }
}

/// 「列表与树」页的 List 演示数据（`$name` 读取 `value` 字段）
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct AcListItem {
    pub value: String,
}
impl AcListItem {
    pub fn new(title: &str) -> AcListItem {
        AcListItem { value: title.to_string() }
    }
}

/// 「列表与树」页的 Tree 演示数据
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct AcTreeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcTreeData>,
}
impl AcTreeData {
    pub fn new(id: u64, name: &str) -> AcTreeData {
        AcTreeData { id, name: name.to_string(), children: Vec::new() }
    }
    pub fn with_children(mut self, children: Vec<AcTreeData>) -> AcTreeData {
        self.children = children;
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

/// 「表格」页的 Table 演示数据（列 field 对应结构体字段名）
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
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

/// 分类索引 → 右侧内容片段 ui_name（顺序与左侧 categories 一一对应，共 35 页）
const PAGES: [&str; 35] = [
    "ac/overview",
    "ac/button",
    "ac/label",
    "ac/link",
    "ac/input",
    "ac/textarea",
    "ac/choice",
    "ac/select",
    "ac/slider",
    "ac/progress",
    "ac/image",
    "ac/code",
    "ac/badge",
    "ac/divider",
    "ac/collapse",
    "ac/list_tree",
    "ac/table",
    "ac/tab",
    "ac/date",
    "ac/tooltip",
    "ac/canvas",
    "ac/chart",
    "ac/grid",
    "ac/dialog",
    "ac/carousel",
    "ac/form",
    "ac/nested_scrollview",
    "ac/media",
    "ac/animation",
    "ac/nav_api",
    "ac/menu_toolbar_api",
    "ac/data_api",
    "ac/dialog_api",
    "ac/surface",
    "ac/mask",
];

/// 「画布」分类的索引（切到该页后需要在片段重建完成时绘制一次 Canvas）
const CANVAS_PAGE_INDEX: usize = 20;

/// 「曲面」分类的索引（切到该页后需在片段重建完成时提交一次 Surface 帧）
const SURFACE_PAGE_INDEX: usize = 33;

/// 全部组件示例视图模型
#[view("ac/all_components.ui")]
pub struct AllComponents {
    /// 左侧分类导航数据（顺序须与 `PAGES` 一致）
    pub categories: Vec<ComponentItem>,
    /// Select 演示选项
    pub options: Vec<AcOption>,
    /// 表单「性别」下拉选项
    pub gender_options: Vec<AcOption>,
    /// 表单「爱好」多选下拉选项
    pub hobby_options: Vec<AcOption>,
    /// List 演示数据
    pub list_data: Vec<AcListItem>,
    /// Tree 演示数据
    pub tree_data: AcTreeData,
    /// Table 演示数据
    pub table_data: Vec<AcTableData>,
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
    /// FileDialog 原生文件选择结果（`{{file_status}}` 绑定）
    pub file_status: String,
    /// MenuBar/ToolBar 最近一次 @click 触发状态（`{{menu_toolbar_status}}` 绑定）
    pub menu_toolbar_status: String,
}

#[huiyu_gui_macros::view_impl]
impl AllComponents {
    /// 视图创建：初始化分类项与各组件演示数据
    async fn on_create(&mut self) {
        debug!("[AllComponents] View created, initializing data...");

        // 分类项顺序 == PAGES 顺序（共 33 页）
        for title in [
            "总览 Overview",
            "按钮 Button",
            "标签 Label",
            "链接 Link",
            "输入框 Input",
            "多行文本 TextArea",
            "选择控件 Check/Switch/Radio",
            "下拉选择 Select",
            "滑块 Slider",
            "进度与加载 Progress/Loading",
            "图片 Image",
            "二维码/条码 Code",
            "徽标 Badge",
            "分隔/分栏 Divider/Splitter",
            "折叠面板 Collapse",
            "列表与树 List/Tree",
            "表格 Table",
            "标签页 Tab",
            "日期/日历 DatePicker",
            "文字提示 Tooltip",
            "画布 Canvas",
            "图表 Chart",
            "网格布局 GridLayout",
            "弹窗与通知 Dialog/Popup",
            "轮播 Carousel",
            "表单 Form",
            "嵌套滚动 ScrollView",
            "音视频 Audio/Video",
            "动画 Animation",
            "面包屑/步骤条 Breadcrumb/Steps",
            "菜单/工具栏 Menu/Tool",
            "上传 Upload",
            "专用对话框 Dialogs",
            "曲面 Surface",
            "遮罩 Mask",
        ] {
            self.categories.push(ComponentItem::new(title));
        }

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

        // List 演示数据
        for n in ["Apple", "Banana", "Cherry", "Date", "Elderberry"] {
            self.list_data.push(AcListItem::new(n));
        }

        // Tree 演示数据
        self.tree_data = AcTreeData::new(1, "根节点")
            .with_children(vec![
                AcTreeData::new(2, "子节点 A")
                    .with_children(vec![
                        AcTreeData::new(4, "叶子 A-1"),
                        AcTreeData::new(5, "叶子 A-2"),
                    ]),
                AcTreeData::new(3, "子节点 B"),
            ]);

        // Table 演示数据（行0-1 同城、行3-4 同城/同状态，用于演示合并列效果）
        self.table_data.push(AcTableData::new("张三", 28, "北京", "在职"));
        self.table_data.push(AcTableData::new("李四", 35, "北京", "在职"));
        self.table_data.push(AcTableData::new("王五", 22, "上海", "离职"));
        self.table_data.push(AcTableData::new("赵六", 41, "上海", "在职"));
        self.table_data.push(AcTableData::new("孙七", 30, "深圳", "在职"));
        self.table_data.push(AcTableData::new("周八", 26, "深圳", "休假"));
        self.table_data.push(AcTableData::new("吴九", 33, "南京", "离职"));
        self.table_data.push(AcTableData::new("郑十", 29, "武汉", "在职"));

        self.badge_count = "0".to_string();
        self.canvas_dirty = false;
        self.surface_dirty = false;
        self.canvas_win_w = 0.0;
        self.canvas_win_h = 0.0;
        self.surface_win_w = 0.0;
        self.surface_win_h = 0.0;
        self.audio_status = "就绪".to_string();
        self.video_status = "尚未选择视频".to_string();
        self.frame_count = 0;
        self.file_status = "尚未选择文件".to_string();
        self.menu_toolbar_status = "未触发".to_string();
    }

    /// 每次脏渲染收尾：兼顾两条重绘触发路径。
    /// 1) **片段就绪**：切到画布/曲面页时置 dirty 标志，update_region 消息在回调返回后才处理，
    ///    故 Canvas/Surface 要到片段重建后的渲染收尾才存在，绘制命中才复位标志，避免过早清空导致空白。
    /// 2) **resize 重绘**：窗口最大化/拖拽会经 handle_window_resize 整树重建、清空画布 shapes；
    ///    而这些画布是固定尺寸（`canvas.width/height` 不随窗口变），只能靠**窗口尺寸变化**识别 resize。
    ///    命中画布/曲面页时 paint_all 返回 true 才重绘并刷新尺寸快照；不在该页时 paint_all 返回 false，
    ///    不产生任何重绘，快照滞后也无妨（回到该页会经路径 1 重新绘制并刷新快照）。
    async fn on_update(&mut self) {
        let win = Application::get_current_view_size();

        // 画布：片段就绪 或 窗口尺寸变化（resize 重建清空）→ 重绘
        let canvas_resize = win
            .map_or(false, |(w, h)| (w - self.canvas_win_w).abs() > 0.5 || (h - self.canvas_win_h).abs() > 0.5);
        if (self.canvas_dirty || canvas_resize) && AcCanvas::paint_all() {
            self.canvas_dirty = false;
            if let Some((w, h)) = win {
                self.canvas_win_w = w;
                self.canvas_win_h = h;
            }
            Application::get_instance().request_redraw();
        }

        // 曲面：同理
        let surface_resize = win
            .map_or(false, |(w, h)| (w - self.surface_win_w).abs() > 0.5 || (h - self.surface_win_h).abs() > 0.5);
        if (self.surface_dirty || surface_resize) && AcSurface::paint_all() {
            self.surface_dirty = false;
            if let Some((w, h)) = win {
                self.surface_win_w = w;
                self.surface_win_h = h;
            }
            Application::get_instance().request_redraw();
        }
    }

    /// 左侧分类点选：经 update_region 局部重建右侧 content_slot 子树（单层 ScrollView，
    /// 内部完整支持点击/悬停/聚焦/输入；片段内 {{}} 绑定在重建后由框架重新推送数据）。
    #[callback]
    async fn on_select_category(&mut self, index: usize, _item_value: value::ItemValue<ComponentItem>) {
        debug!("[AllComponents] select category {} -> {}", index, PAGES.get(index).copied().unwrap_or("?"));
        if PAGES.get(index).is_some() {
            if index == CANVAS_PAGE_INDEX {
                self.canvas_dirty = true;
            }
            if index == SURFACE_PAGE_INDEX {
                self.surface_dirty = true;
            }
            Application::get_instance().update_region_from_view("content_slot", PAGES[index]);
        }
    }

    /// 返回首页（回到启动时的首页 ac/launcher，当前窗口内原地替换，不新建窗口）
    #[callback]
    pub async fn goto_examples_home(&mut self) {
        debug!("[AllComponents] Button[返回首页] @click -> goto_examples_home");
        Application::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    /// 「画布」页按钮：手动重绘全部示例画布（实现在 AcCanvas::paint_all）
    #[callback]
    async fn draw_demo_canvas(&mut self) {
        if AcCanvas::paint_all() {
            self.canvas_dirty = false;
            Application::get_instance().request_redraw();
        }
    }

    /// 「曲面」页按钮：手动重新提交全部示例曲面帧（实现在 AcSurface::paint_all）
    #[callback]
    async fn draw_demo_surface(&mut self) {
        if AcSurface::paint_all() {
            self.surface_dirty = false;
            Application::get_instance().request_redraw();
        }
    }

    // ===== 组件交互回调（仅日志演示） =====
    #[callback]
    async fn on_button_click(&mut self) { debug!("[AllComponents] Button clicked"); }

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

    /// Input 聚焦时任意按键按下 → `@keydown`（event.value=按键名，如 "a"/"Enter"/"ArrowUp"）。
    /// 与文本是否改变无关，一次按键只触发一次（适合快捷键/实时拦截）。
    #[callback]
    async fn on_input_keydown(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Input @keydown -> key={:?}", k);
    }

    /// Input 聚焦时松键 → `@keyup`（event.value=按键名）。
    #[callback]
    async fn on_input_keyup(&mut self, event: &Event) {
        let k = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("?");
        debug!("[AllComponents] Input @keyup -> key={:?}", k);
    }

    #[callback]
    async fn on_checkbox_change(&mut self) { debug!("[AllComponents] CheckBox changed"); }

    #[callback]
    async fn on_switch_change(&mut self) { debug!("[AllComponents] Switch toggled"); }

    #[callback]
    async fn on_select_change(&mut self, _event: &Event) { debug!("[AllComponents] Select changed"); }

    #[callback]
    async fn on_slider_change(&mut self, _event: &Event) { debug!("[AllComponents] Slider changed"); }

    #[callback]
    async fn on_slider_input(&mut self, event: &Event) {
        let v = event.value.as_ref().and_then(|x| x.as_f32()).unwrap_or(0.0);
        debug!("[AllComponents] Slider input: {}", v);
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
        WidgetFactory::with_tree_by_id("ac_tree", move |tree| tree.set_search_keyword(&kw));
    }

    // ===== MenuBar / ToolBar @click 回调（更新 menu_toolbar_status 状态标签） =====
    #[callback]
    async fn on_menu_new(&mut self) { self.menu_toolbar_status = "MenuBar: 文件 / 新建".to_string(); }
    #[callback]
    async fn on_menu_open(&mut self) { self.menu_toolbar_status = "MenuBar: 文件 / 打开".to_string(); }
    #[callback]
    async fn on_menu_copy(&mut self) { self.menu_toolbar_status = "MenuBar: 编辑 / 复制".to_string(); }
    #[callback]
    async fn on_menu_paste(&mut self) { self.menu_toolbar_status = "MenuBar: 编辑 / 粘贴".to_string(); }
    #[callback]
    async fn on_tool_save(&mut self) { self.menu_toolbar_status = "ToolBar: 保存".to_string(); }
    #[callback]
    async fn on_tool_undo(&mut self) { self.menu_toolbar_status = "ToolBar: 撤销".to_string(); }
    #[callback]
    async fn on_tool_redo(&mut self) { self.menu_toolbar_status = "ToolBar: 重做".to_string(); }

    // ===== 通知 =====
    #[callback]
    async fn notify_info(&mut self) {
        Application::notification("Info", "这是一条信息通知",
            huiyu_gui_core::component::widget::common::MessageType::Info, 3000);
    }
    #[callback]
    async fn notify_warning(&mut self) {
        Application::notification("Warning", "这是一条警告通知",
            huiyu_gui_core::component::widget::common::MessageType::Warning, 3000);
    }
    #[callback]
    async fn notify_error(&mut self) {
        Application::notification("Error", "这是一条错误通知",
            huiyu_gui_core::component::widget::common::MessageType::Error, 5000);
    }
    #[callback]
    async fn notify_success(&mut self) {
        Application::notification("Success", "这是一条成功通知",
            huiyu_gui_core::component::widget::common::MessageType::Success, 2000);
    }

    // ===== 弹窗 =====
    #[callback]
    async fn show_dialog(&mut self) {
        WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_popup(&mut self) {
        WidgetFactory::show_popup_by_ui_name(&self.ui_name);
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

    // ===== 专用对话框（浮层声明在 shell 根部，点击任意处关闭） =====
    #[callback]
    async fn show_file_dlg(&mut self) {
        // 调起操作系统**原生**文件选择器（取代应用内自绘的假浮层），选中路径回填到界面显示
        use huiyu_gui_core::component::widget::file_dialog::{FileDialogMode, open_native};
        let picked = open_native(
            &FileDialogMode::Open,
            "选择文件",
            &[("文本/图片", &["txt", "png", "jpg"][..])][..],
        )
        .await;
        match picked {
            Some(path) => {
                self.file_status = format!("已选择: {path}");
                debug!("[AllComponents] native file picked: {path}");
            }
            None => {
                self.file_status = "已取消选择".to_string();
                debug!("[AllComponents] native file pick cancelled");
            }
        }
        Application::get_instance().request_redraw();
    }
    #[callback]
    async fn show_msg_box(&mut self) {
        WidgetFactory::show_message_box_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_progress_dlg(&mut self) {
        WidgetFactory::show_progress_dialog_by_ui_name(&self.ui_name);
    }
    #[callback]
    async fn show_animal_dlg(&mut self) {
        WidgetFactory::show_animal_dialog_by_ui_name(&self.ui_name);
    }

    // ===== 专用对话框事件回调（浮层关闭时按组件类型派发） =====
    /// FileDialog 关闭浮层（点击任意处）→ 派发 @close
    #[callback]
    async fn on_file_dialog_close(&mut self) { debug!("[AllComponents] FileDialog @close -> 关闭/取消"); }
    /// MessageBox 确认关闭 → 派发 @confirm
    #[callback]
    async fn on_message_box_confirm(&mut self) { debug!("[AllComponents] MessageBox @confirm -> 确定关闭"); }
    /// ProgressDialog 取消关闭 → 派发 @cancel
    #[callback]
    async fn on_progress_dialog_cancel(&mut self) { debug!("[AllComponents] ProgressDialog @cancel -> 取消关闭"); }
    /// AnimalDialog 关闭浮层 → 派发 @close
    #[callback]
    async fn on_animal_dialog_close(&mut self) { debug!("[AllComponents] AnimalDialog @close -> 关闭"); }

    // ===== 表单 =====
    #[callback]
    async fn on_form_submit(&mut self) {
        let ok = WidgetFactory::validate_form_by_ui_name(&self.ui_name);
        debug!("[AllComponents] Form validate: {}", ok);
    }
    #[callback]
    async fn on_form_reset(&mut self) {
        WidgetFactory::reset_form_fields_by_ui_name(&self.ui_name);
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

    /// Video「选择视频文件」：调起操作系统原生文件选择器选取本地视频，选中后让片段内的
    /// Video 组件加载并自动播放（经 [`WidgetFactory::video_load_and_play`] 穿透插槽 ScrollView
    /// 内部缓存命中 update_region 片段创建的 Video）。
    #[callback]
    async fn video_pick_play(&mut self) {
        use huiyu_gui_core::component::widget::file_dialog::{FileDialogMode, open_native};
        let picked = open_native(
            &FileDialogMode::Open,
            "选择视频文件",
            &[("视频 (MP4/H.264)", &["mp4", "h264", "264", "avc"][..])][..],
        )
        .await;
        match picked {
            Some(path) => {
                let hit = WidgetFactory::video_load_and_play(&path);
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
        Application::get_instance().request_redraw();
    }
    #[callback]
    async fn video_pause(&mut self) {
        WidgetFactory::video_command("pause");
        self.video_status = "已暂停".to_string();
        debug!("[AllComponents] Video pause triggered");
        Application::get_instance().request_redraw();
    }
    #[callback]
    async fn video_resume(&mut self) {
        WidgetFactory::video_command("play");
        self.video_status = "播放中".to_string();
        debug!("[AllComponents] Video resume triggered");
        Application::get_instance().request_redraw();
    }

    // ===== 帧动画 =====
    #[callback]
    async fn on_frame_tick(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);
    }
}

// ============ 分类内容片段（仅提供 .ui 文本，经 update_region_from_view 注入 content_slot） ============

/// 片段：总览
#[view("ac/overview.ui")]
pub struct AcOverview;
#[huiyu_gui_macros::view_impl]
impl AcOverview {}

/// 片段：按钮
#[view("ac/button.ui")]
pub struct AcButton;
#[huiyu_gui_macros::view_impl]
impl AcButton {}

/// 片段：标签
#[view("ac/label.ui")]
pub struct AcLabel;
#[huiyu_gui_macros::view_impl]
impl AcLabel {}

/// 片段：链接
#[view("ac/link.ui")]
pub struct AcLink;
#[huiyu_gui_macros::view_impl]
impl AcLink {}

/// 片段：输入框
#[view("ac/input.ui")]
pub struct AcInput;
#[huiyu_gui_macros::view_impl]
impl AcInput {}

/// 片段：多行文本
#[view("ac/textarea.ui")]
pub struct AcTextarea;
#[huiyu_gui_macros::view_impl]
impl AcTextarea {}

/// 片段：选择控件 CheckBox/Switch/Radio
#[view("ac/choice.ui")]
pub struct AcChoice;
#[huiyu_gui_macros::view_impl]
impl AcChoice {}

/// 片段：下拉选择
#[view("ac/select.ui")]
pub struct AcSelect;
#[huiyu_gui_macros::view_impl]
impl AcSelect {}

/// 片段：滑块
#[view("ac/slider.ui")]
pub struct AcSlider;
#[huiyu_gui_macros::view_impl]
impl AcSlider {}

/// 片段：进度与加载
#[view("ac/progress.ui")]
pub struct AcProgress;
#[huiyu_gui_macros::view_impl]
impl AcProgress {}

/// 片段：图片
#[view("ac/image.ui")]
pub struct AcImage;
#[huiyu_gui_macros::view_impl]
impl AcImage {}

/// 片段：二维码/条码
#[view("ac/code.ui")]
pub struct AcCode;
#[huiyu_gui_macros::view_impl]
impl AcCode {}

/// 片段：徽标
#[view("ac/badge.ui")]
pub struct AcBadge;
#[huiyu_gui_macros::view_impl]
impl AcBadge {}

/// 片段：分隔/分栏
#[view("ac/divider.ui")]
pub struct AcDivider;
#[huiyu_gui_macros::view_impl]
impl AcDivider {}

/// 片段：折叠面板
#[view("ac/collapse.ui")]
pub struct AcCollapse;
#[huiyu_gui_macros::view_impl]
impl AcCollapse {}

/// 片段：列表与树
#[view("ac/list_tree.ui")]
pub struct AcListTree;
#[huiyu_gui_macros::view_impl]
impl AcListTree {}

/// 片段：表格
#[view("ac/table.ui")]
pub struct AcTable;
#[huiyu_gui_macros::view_impl]
impl AcTable {}

/// 片段：标签页
#[view("ac/tab.ui")]
pub struct AcTab;
#[huiyu_gui_macros::view_impl]
impl AcTab {}

/// 片段：日期/日历
#[view("ac/date.ui")]
pub struct AcDate;
#[huiyu_gui_macros::view_impl]
impl AcDate {}

/// 片段：文字提示
#[view("ac/tooltip.ui")]
pub struct AcTooltip;
#[huiyu_gui_macros::view_impl]
impl AcTooltip {}

/// 片段：画布
#[view("ac/canvas.ui")]
pub struct AcCanvas;
#[huiyu_gui_macros::view_impl]
impl AcCanvas {}

/// 片段：图表
#[view("ac/chart.ui")]
pub struct AcChart;
#[huiyu_gui_macros::view_impl]
impl AcChart {}

/// AcCanvas 片段的绘制逻辑：片段 View 实例不驻留（update_region 仅取 UI 文本），
/// 故重绘由宿主触发（on_update / 按钮回调），具体绘制实现全部写在这里，
/// 按 canvas.id 分发到各自的示例函数。
impl AcCanvas {
    /// 重绘入口：遍历全部 Canvas，按 id 分发到三个示例绘制函数。
    /// 返回三个示例画布是否全部命中并完成绘制。
    pub fn paint_all() -> bool {
        let mut hit = 0usize;
        WidgetFactory::update_all_canvases(|canvas| match canvas.id.as_str() {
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
        canvas.draw_rect_with_border(
            (x + 122.0) as i32, (y + 48.0) as i32, 90, 56,
            Color::rgba(245, 108, 108, 60), Color::rgb(245, 108, 108), 2.0,
        );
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
#[view("ac/surface.ui")]
pub struct AcSurface;
#[huiyu_gui_macros::view_impl]
impl AcSurface {}

/// AcSurface 片段的绘制逻辑：同 Canvas，片段 View 实例不驻留，
/// 提交由宿主触发（on_update / 按钮回调）。演示 SurfaceView 式的
/// lock → 绘制 → unlockAndPost 双缓冲提交，按 surface.id 分发到各自示例。
impl AcSurface {
    /// 重绘入口：遍历全部 Surface，按 id 分发到两个示例提交函数。
    /// 返回两个示例曲面是否全部命中并完成提交。
    pub fn paint_all() -> bool {
        let mut hit = 0usize;
        WidgetFactory::update_all_surfaces(|surface| match surface.id.as_str() {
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
#[view("ac/grid.ui")]
pub struct AcGrid;
#[huiyu_gui_macros::view_impl]
impl AcGrid {}

/// 片段：弹窗与通知
#[view("ac/dialog.ui")]
pub struct AcDialog;
#[huiyu_gui_macros::view_impl]
impl AcDialog {}

/// 片段：轮播
#[view("ac/carousel.ui")]
pub struct AcCarousel;
#[huiyu_gui_macros::view_impl]
impl AcCarousel {}

/// 片段：表单
#[view("ac/form.ui")]
pub struct AcForm;
#[huiyu_gui_macros::view_impl]
impl AcForm {}

/// 片段：嵌套滚动
#[view("ac/nested_scrollview.ui")]
pub struct AcNestedScrollview;
#[huiyu_gui_macros::view_impl]
impl AcNestedScrollview {}

/// 片段：音视频
#[view("ac/media.ui")]
pub struct AcMedia;
#[huiyu_gui_macros::view_impl]
impl AcMedia {}

/// 片段：动画
#[view("ac/animation.ui")]
pub struct AcAnimation;
#[huiyu_gui_macros::view_impl]
impl AcAnimation {}

/// 片段：导航与步骤 API
#[view("ac/nav_api.ui")]
pub struct AcNavApi;
#[huiyu_gui_macros::view_impl]
impl AcNavApi {}

/// 片段：菜单栏 MenuBar / 工具栏 ToolBar API
#[view("ac/menu_toolbar_api.ui")]
pub struct AcMenuToolbarApi;
#[huiyu_gui_macros::view_impl]
impl AcMenuToolbarApi {}

/// 片段：上传 Upload API
#[view("ac/data_api.ui")]
pub struct AcDataApi;
#[huiyu_gui_macros::view_impl]
impl AcDataApi {}

/// 片段：专用对话框 API
#[view("ac/dialog_api.ui")]
pub struct AcDialogApi;
#[huiyu_gui_macros::view_impl]
impl AcDialogApi {}

/// 片段：遮罩
#[view("ac/mask.ui")]
pub struct AcMask;
#[huiyu_gui_macros::view_impl]
impl AcMask {}

#[cfg(test)]
mod tests {
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    /// 所有分类片段与宿主 shell 都应注册到视图工厂
    #[test]
    fn ac_views_are_registered() {
        let names = [
            "ac/all_components",
            "ac/overview", "ac/button", "ac/label", "ac/link", "ac/input", "ac/textarea",
            "ac/choice", "ac/select", "ac/slider", "ac/progress", "ac/image", "ac/code",
            "ac/badge", "ac/divider", "ac/collapse", "ac/list_tree", "ac/table", "ac/tab",
            "ac/date", "ac/tooltip", "ac/canvas", "ac/chart", "ac/grid", "ac/dialog",
            "ac/carousel", "ac/form", "ac/nested_scrollview", "ac/media", "ac/animation",
            "ac/nav_api", "ac/menu_toolbar_api", "ac/data_api", "ac/dialog_api",
            "ac/surface", "ac/mask",
        ];
        for name in names {
            assert!(WidgetFactory::create_view(name).is_some(), "view '{}' not registered", name);
        }
    }

    /// shell 必须含 content_slot 插槽；每个片段必须有非空内容
    #[test]
    fn shell_has_slot_and_snippets_parse() {
        let shell = WidgetFactory::create_view("ac/all_components").unwrap();
        let ui = shell.get_ui_content();
        assert!(ui.contains("content_slot"), "all_components missing content_slot");
        assert!(!ui.contains("StackedWidget"), "all_components shell should not use StackedWidget");
        for name in ["ac/button", "ac/canvas", "ac/dialog"] {
            let v = WidgetFactory::create_view(name).unwrap();
            assert!(!v.get_ui_content().trim().is_empty(), "snippet '{}' empty content", name);
        }
    }
}
