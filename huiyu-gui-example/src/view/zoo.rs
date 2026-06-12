//! 组件动物园示例视图模块
//!
//! 展示所有已实现的 UI 组件，包括按钮、输入框、选择器、
//! 滑块、进度条、加载指示器、日历、折叠面板、通知等。
//! 每个组件的交互回调都会打印对应的日志信息。

use tracing::info;
use huiyu_gui_common::{value, Value};
use huiyu_gui_macros::{SelectOption, view};
use huiyu_gui_core::event::Event;

/// 选择器选项结构体
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label]
    pub label: String,
    #[value]
    pub value: String,
}

impl ZooOption {
    pub fn new(value: &str, label: &str) -> ZooOption {
        ZooOption {
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

/// 数据项结构体
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

impl ZooData {
    pub fn new(id: u64, name: &str) -> ZooData {
        ZooData {
            id,
            name: name.to_string(),
        }
    }
}

/// 树形数据结构体
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<ZooTreeData>,
}

impl ZooTreeData {
    pub fn new(id: u64, name: &str) -> ZooTreeData {
        ZooTreeData {
            id,
            name: name.to_string(),
            children: Vec::new(),
        }
    }

    pub fn with_children(mut self, children: Vec<ZooTreeData>) -> ZooTreeData {
        self.children = children;
        self
    }
}

impl std::fmt::Display for ZooTreeData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ZooTreeData(id={}, name={})", self.id, self.name)
    }
}

impl std::str::FromStr for ZooTreeData {
    type Err = std::convert::Infallible;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(ZooTreeData::default())
    }
}

/// 表格数据结构体
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTableData {
    pub name: String,
    pub age: u32,
    pub city: String,
}

impl ZooTableData {
    pub fn new(name: &str, age: u32, city: &str) -> ZooTableData {
        ZooTableData {
            name: name.to_string(),
            age,
            city: city.to_string(),
        }
    }
}

/// 组件动物园视图模型
#[view("zoo.ui")]
pub struct ZooModel {
    /// 下拉选择器选项
    pub options: Vec<ZooOption>,
    /// 列表数据
    pub data: Vec<ZooData>,
    /// 树形数据
    pub tree_data: ZooTreeData,
    /// 表格数据
    pub table_data: Vec<ZooTableData>,
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    /// 视图创建回调，初始化数据
    async fn on_create(&mut self) {
        info!("[Zoo] View created, initializing data...");

        // 初始化选择器选项
        self.options.push(ZooOption::new("1", "Option A"));
        self.options.push(ZooOption::new("2", "Option B"));
        self.options.push(ZooOption::new("3", "Option C"));

        // 初始化列表数据
        for i in 1..=6 {
            self.data.push(ZooData::new(i, &format!("Item {}", i)));
        }

        // 初始化树形数据
        let root = ZooTreeData::new(1, "Root")
            .with_children(vec![
                ZooTreeData::new(2, "Child 1"),
                ZooTreeData::new(3, "Child 2")
                    .with_children(vec![
                        ZooTreeData::new(4, "Grandchild 1"),
                        ZooTreeData::new(5, "Grandchild 2"),
                    ]),
            ]);
        self.tree_data = root;

        // 初始化表格数据
        self.table_data.push(ZooTableData::new("Alice", 28, "Beijing"));
        self.table_data.push(ZooTableData::new("Bob", 35, "Shanghai"));
        self.table_data.push(ZooTableData::new("Charlie", 22, "Guangzhou"));
        self.table_data.push(ZooTableData::new("Diana", 30, "Shenzhen"));

        info!("[Zoo] Data initialized: {} options, {} list items, tree ready, {} table rows",
            self.options.len(), self.data.len(), self.table_data.len());
    }

    // ===== Button 回调 =====
    #[callback]
    async fn on_button_click(&mut self) {
        info!("[Zoo] Button clicked!");
    }

    // ===== Input 回调 =====
    #[callback]
    async fn on_input_change(&mut self, _event: &Event) {
        info!("[Zoo] Input changed");
    }

    // ===== CheckBox 回调 =====
    #[callback]
    async fn on_checkbox_change(&mut self) {
        info!("[Zoo] CheckBox changed");
    }

    // ===== Switch 回调 =====
    #[callback]
    async fn on_switch_change(&mut self) {
        info!("[Zoo] Switch toggled");
    }

    // ===== Slider 回调 =====
    #[callback]
    async fn on_slider_change(&mut self, _event: &Event) {
        info!("[Zoo] Slider value changed");
    }

    // ===== Select 回调 =====
    #[callback]
    async fn on_select_change(&mut self, _event: &Event) {
        info!("[Zoo] Select option changed");
    }

    // ===== List 点击回调 =====
    #[callback]
    async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
        info!("[Zoo] List item {} clicked, value: {:?}", index, item_value.as_struct());
    }

    // ===== Tree 点击回调 =====
    #[callback]
    async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
        info!("[Zoo] Tree item key={:?}, value: {:?}", key, item_value.as_struct());
    }

    // ===== Notification 回调 =====
    #[callback]
    async fn notify_info(&mut self) {
        info!("[Zoo] Notify Info button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Info", "This is an info notification",
            huiyu_gui_core::component::widget::common::MessageType::Info, 3000
        );
    }

    #[callback]
    async fn notify_warning(&mut self) {
        info!("[Zoo] Notify Warning button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Warning", "This is a warning notification",
            huiyu_gui_core::component::widget::common::MessageType::Warning, 3000
        );
    }

    #[callback]
    async fn notify_error(&mut self) {
        info!("[Zoo] Notify Error button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Error", "This is an error notification",
            huiyu_gui_core::component::widget::common::MessageType::Error, 5000
        );
    }

    #[callback]
    async fn notify_success(&mut self) {
        info!("[Zoo] Notify Success button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Success", "This is a success notification",
            huiyu_gui_core::component::widget::common::MessageType::Success, 2000
        );
    }

    // ===== Dialog / Popup 回调 =====
    #[callback]
    async fn show_dialog(&mut self) {
        info!("[Zoo] Show Dialog button clicked");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
    }

    #[callback]
    async fn show_popup(&mut self) {
        info!("[Zoo] Show Popup button clicked");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_popup_by_ui_name(&self.ui_name);
    }
}
