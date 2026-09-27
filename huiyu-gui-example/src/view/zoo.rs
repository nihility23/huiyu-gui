//! 组件动物园示例视图模块
//!
//! 展示所有已实现的 UI 组件，包括按钮、输入框、选择器、
//! 滑块、进度条、加载指示器、日历、折叠面板、通知等。
//! 每个组件的交互回调都会打印对应的日志信息。

use tracing::debug;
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
    /// 动态滑块：默认图标（{{field}} 绑定初始值，@change 时动态切换）
    pub slider_icon: String,
    /// 动态滑块：滑轨颜色
    pub slider_track_color: String,
    /// 动态滑块：填充颜色
    pub slider_fill_color: String,
    /// 动态滑块：手柄颜色
    pub slider_handle_color: String,
    /// Badge 徽标计数（{{badge_count}} 绑定，点击 Badge 内的 Button 递增）
    pub badge_count: String,
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    /// 视图创建回调，初始化数据
    async fn on_create(&mut self) {
        debug!("[Zoo] View created, initializing data...");

        // 初始化选择器选项
        self.options.push(ZooOption::new("1", "Option A"));
        self.options.push(ZooOption::new("2", "Option B"));
        self.options.push(ZooOption::new("3", "Option C"));

        // 初始化列表数据
        self.data.push(ZooData::new(1, "Apple"));
        self.data.push(ZooData::new(2, "Banana"));
        self.data.push(ZooData::new(3, "Cherry"));
        self.data.push(ZooData::new(4, "Date"));
        self.data.push(ZooData::new(5, "Elderberry"));
        self.data.push(ZooData::new(6, "Fig"));
        self.data.push(ZooData::new(7, "Grape"));
        self.data.push(ZooData::new(8, "Honeydew"));

        // 初始化树形数据 - 文件系统示例
        let root = ZooTreeData::new(1, "Documents")
            .with_children(vec![
                ZooTreeData::new(2, "Work")
                    .with_children(vec![
                        ZooTreeData::new(3, "Reports")
                            .with_children(vec![
                                ZooTreeData::new(4, "Q1 Report.docx"),
                                ZooTreeData::new(5, "Q2 Report.docx"),
                            ]),
                        ZooTreeData::new(6, "Presentations")
                            .with_children(vec![
                                ZooTreeData::new(7, "Pitch Deck.pptx"),
                                ZooTreeData::new(8, "Team Update.pptx"),
                            ]),
                        ZooTreeData::new(9, "meeting-notes.txt"),
                    ]),
                ZooTreeData::new(10, "Personal")
                    .with_children(vec![
                        ZooTreeData::new(11, "Resume.pdf"),
                        ZooTreeData::new(12, "Cover Letter.docx"),
                        ZooTreeData::new(13, "Photos")
                            .with_children(vec![
                                ZooTreeData::new(14, "vacation.jpg"),
                                ZooTreeData::new(15, "family.png"),
                            ]),
                    ]),
                ZooTreeData::new(16, "readme.txt"),
            ]);
        self.tree_data = root;

        // 初始化表格数据
        self.table_data.push(ZooTableData::new("Alice", 28, "Beijing"));
        self.table_data.push(ZooTableData::new("Bob", 35, "Shanghai"));
        self.table_data.push(ZooTableData::new("Charlie", 22, "Guangzhou"));
        self.table_data.push(ZooTableData::new("Diana", 30, "Shenzhen"));

        // 初始化动态滑块样式（初始主题：绿色系，{{field}} 绑定推送到组件）
        self.slider_icon = "assets/b.png".to_string();
        self.slider_track_color = "#3a3a44".to_string();
        self.slider_fill_color = "#4caf7d".to_string();
        self.slider_handle_color = "#e0e0e0".to_string();

        // 初始化 Badge 徽标计数（{{badge_count}} 绑定推送到 Badge.value）
        self.badge_count = "0".to_string();

        debug!("[Zoo] Data initialized: {} options, {} list items, tree ready, {} table rows",
            self.options.len(), self.data.len(), self.table_data.len());
    }

    // ===== Button 回调 =====
    #[callback]
    async fn on_button_click(&mut self) {
        debug!("[Zoo] Button clicked!");
    }

    // ===== Input 回调 =====
    #[callback]
    async fn on_input_change(&mut self, _event: &Event) {
        debug!("[Zoo] Input changed");
    }

    // ===== CheckBox 回调 =====
    #[callback]
    async fn on_checkbox_change(&mut self) {
        debug!("[Zoo] CheckBox changed");
    }

    // ===== Switch 回调 =====
    #[callback]
    async fn on_switch_change(&mut self) {
        debug!("[Zoo] Switch toggled");
    }

    // ===== Slider 回调 =====
    #[callback]
    async fn on_slider_change(&mut self, _event: &Event) {
        debug!("[Zoo] Slider value changed");
    }

    /// Slider 拖动过程中的实时值回调（@input）
    #[callback]
    async fn on_slider_input(&mut self, event: &Event) {
        let value = event.value.as_ref()
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0);
        debug!("[Zoo] Slider input (real-time): {}", value);
    }

    /// 动态滑块回调：根据数值区间切换图标与配色主题
    /// 低（<33）→ 蓝色系 / 中（33-66）→ 橙色系 / 高（>66）→ 绿色系
    /// 验证 set_widget_attr 运行时动态更新组件属性（图标 + 颜色 + 尺寸）
    #[callback]
    async fn on_dynamic_slider_change(&mut self, event: &Event) {
        let value = event.value.as_ref()
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0);
        let widget_id = event.widget_id;

        // 根据数值区间选择主题：图标 + 滑轨/填充/手柄颜色
        let (icon, track, fill, handle, thickness, handle_w) = if value < 33.0 {
            ("assets/b.png", "#1e293b", "#3b82f6", "#93c5fd", "3", "16")
        } else if value < 66.0 {
            ("assets/a.jpg", "#451a03", "#f59e0b", "#fcd34d", "5", "24")
        } else {
            ("assets/b.png", "#14351f", "#4caf7d", "#a7f3d0", "8", "32")
        };

        // 同步更新模型字段（视图重建时保持当前主题）
        self.slider_icon = icon.to_string();
        self.slider_track_color = track.to_string();
        self.slider_fill_color = fill.to_string();
        self.slider_handle_color = handle.to_string();

        debug!("[Zoo] Dynamic slider: value={} → icon={}, fill={}, handle={}", value, icon, fill, handle);

        // 通过视图注册表定位当前视图，动态更新该 Slider 的属性并标记脏（触发增量重渲染）
        let view_registry = huiyu_gui_core::ui::widget_factory::WidgetFactory::get_view_registry();
        let registry = view_registry.lock().await;
        if let Some(view_info) = registry.get_by_ui_name("zoo.ui") {
            let widget_registry = view_info.get_widget_registry();
            drop(registry);
            if let Ok(mut reg) = widget_registry.lock() {
                reg.set_widget_attr(widget_id, "icon", icon);
                reg.set_widget_attr(widget_id, "track-color", track);
                reg.set_widget_attr(widget_id, "fill-color", fill);
                reg.set_widget_attr(widget_id, "handle-color", handle);
                reg.set_widget_attr(widget_id, "track-thickness", thickness);
                reg.set_widget_attr(widget_id, "handle-width", handle_w);
                debug!("[Zoo] Applied dynamic attrs to widget {}", widget_id);
            }
        } else {
            debug!("[Zoo] WARNING: view 'zoo.ui' not found in registry");
        }
    }

    // ===== Select 回调 =====
    #[callback]
    async fn on_select_change(&mut self, _event: &Event) {
        debug!("[Zoo] Select option changed");
    }

    // ===== Badge 回调 =====
    /// Badge 包裹的 Button 点击（事件经 Badge 内部转发链路冒泡：Button 按下 → Click(badge子件id) → 此回调）
    /// 计数递增后 {{badge_count}} 绑定自动同步到 Badge.value，验证徽标动态更新
    #[callback]
    async fn on_badge_click(&mut self) {
        let count: i64 = self.badge_count.parse().unwrap_or(0);
        self.badge_count = (count + 1).to_string();
        debug!("[Zoo] Badge button clicked, count = {}", self.badge_count);
    }

    // ===== List 点击回调 =====
    #[callback]
    async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
        debug!("[Zoo] List item {} clicked, value: {:?}", index, item_value.as_struct());
    }

    // ===== Tree 点击回调 =====
    #[callback]
    async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
        debug!("[Zoo] Tree item key={:?}, value: {:?}", key, item_value.as_struct());
    }

    // ===== Notification 回调 =====
    #[callback]
    async fn notify_info(&mut self) {
        debug!("[Zoo] Notify Info button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Info", "This is an info notification",
            huiyu_gui_core::component::widget::common::MessageType::Info, 3000
        );
    }

    #[callback]
    async fn notify_warning(&mut self) {
        debug!("[Zoo] Notify Warning button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Warning", "This is a warning notification",
            huiyu_gui_core::component::widget::common::MessageType::Warning, 3000
        );
    }

    #[callback]
    async fn notify_error(&mut self) {
        debug!("[Zoo] Notify Error button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Error", "This is an error notification",
            huiyu_gui_core::component::widget::common::MessageType::Error, 5000
        );
    }

    #[callback]
    async fn notify_success(&mut self) {
        debug!("[Zoo] Notify Success button clicked");
        huiyu_gui_core::app::app::Application::notification(
            "Success", "This is a success notification",
            huiyu_gui_core::component::widget::common::MessageType::Success, 2000
        );
    }

    // ===== Dialog / Popup 回调 =====
    #[callback]
    async fn show_dialog(&mut self) {
        debug!("[Zoo] Show Dialog button clicked");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
    }

    #[callback]
    async fn show_popup(&mut self) {
        debug!("[Zoo] Show Popup button clicked");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_popup_by_ui_name(&self.ui_name);
    }

    /// Dialog 确认按钮回调（@confirm）
    #[callback]
    async fn on_dialog_confirm(&mut self) {
        debug!("[Zoo] Dialog confirmed");
    }

    /// Dialog 取消按钮回调（@cancel）
    #[callback]
    async fn on_dialog_cancel(&mut self) {
        debug!("[Zoo] Dialog cancelled");
    }

    /// Dialog 关闭回调（@close，点击关闭按钮或模态蒙版）
    #[callback]
    async fn on_dialog_close(&mut self) {
        debug!("[Zoo] Dialog closed");
    }
}
