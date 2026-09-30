//! StackedWidget（堆叠页面）示例视图模块
//!
//! 演示 Qt `QStackedWidget` 风格容器：
//! - 左侧 `List` 点选切换右侧 `StackedWidget` 的当前页（命令式 API + `current` 声明式绑定双通道）；
//! - 页面一切换前后 `ScrollView` 滚动位置被记住（会话保活 + 跨 resize/reload 重建持久化）；
//! - 页面二 `Table` 支持双击编辑可编辑列，提交时发 `@change` 事件并回写模型。

use tracing::debug;
use huiyu_gui_common::value;
use huiyu_gui_core::event::Event;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_macros::view;

/// 左侧导航列表项（StackedWidget 一页对应一项）
/// 字段名必须为 `value`：List 模板 `$name` 取 `display_value()`，而 `display_value()`
/// 约定读取 `value` 字段（见 list.rs），故列表文本由此渲染。
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct PageItem {
    /// 列表显示文本
    pub value: String,
}

impl PageItem {
    pub fn new(title: &str) -> PageItem {
        PageItem { value: title.to_string() }
    }
}

/// 可编辑表格行数据
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct StudentRow {
    /// 姓名（不可编辑列）
    pub name: String,
    /// 分数（可编辑列，均为字符串便于直接回写）
    pub score: String,
    /// 城市（可编辑列）
    pub city: String,
}

impl StudentRow {
    pub fn new(name: &str, score: &str, city: &str) -> StudentRow {
        StudentRow { name: name.to_string(), score: score.to_string(), city: city.to_string() }
    }
}

/// StackedWidget 示例视图模型
#[view("stacked.ui")]
pub struct StackedModel {
    /// 左侧导航列表数据
    pub pages: Vec<PageItem>,
    /// 页面二表格数据（含可编辑列）
    pub students: Vec<StudentRow>,
    /// StackedWidget 当前页索引（`current` 声明式绑定，切页后同步回模型）
    pub current_page: String,
    /// 最近一次表格编辑的展示文本（`@change` 回写后由 Label 绑定显示）
    pub last_edit: String,
}

#[huiyu_gui_macros::view_impl]
impl StackedModel {
    /// 视图创建：初始化导航项、表格数据与默认页
    async fn on_create(&mut self) {
        debug!("[Stacked] View created, initializing data...");

        self.pages.push(PageItem::new("页面一：可滚动内容"));
        self.pages.push(PageItem::new("页面二：可编辑表格"));
        self.pages.push(PageItem::new("页面三：关于"));

        self.students.push(StudentRow::new("张三", "90", "北京"));
        self.students.push(StudentRow::new("李四", "85", "上海"));
        self.students.push(StudentRow::new("王五", "78", "广州"));

        self.current_page = "0".to_string();
        self.last_edit = "无".to_string();
    }

    /// 左侧列表点选回调：切换 StackedWidget 当前页
    /// 同时演示两条切页通道：
    /// 1. 命令式 API `set_stacked_page_by_ui_name`（立即切页 + 标脏重绘）；
    /// 2. 声明式 `current: {{current_page}}` 绑定（回调后由 apply_attr_bindings 推送）。
    #[callback]
    async fn on_select_page(&mut self, index: usize, _item_value: value::ItemValue<PageItem>) {
        debug!("[Stacked] select page {} via list", index);
        // 命令式：直接定位当前视图内的 StackedWidget 切页
        WidgetFactory::set_stacked_page_by_ui_name(&self.ui_name, index);
        // 声明式：同步模型字段，回调结束后 current 绑定会再次推送（幂等）
        self.current_page = index.to_string();
    }

    /// 表格可编辑列提交回调（`@change`）
    /// 事件 `item_index` 为行号，`value` 形如 "字段=新值"；解析后回写模型对应字段，
    /// 更新 `last_edit` 绑定文本以证明编辑结果已落到模型（重建后仍可恢复）。
    #[callback]
    async fn on_table_change(&mut self, event: &Event) {
        let row = event.item_index.unwrap_or(0);
        let payload = event.value.as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        if let Some((field, new_value)) = payload.split_once('=') {
            debug!("[Stacked] table commit row={} field={} value={}", row, field, new_value);
            if let Some(stu) = self.students.get_mut(row) {
                match field {
                    "score" => stu.score = new_value.to_string(),
                    "city" => stu.city = new_value.to_string(),
                    "name" => stu.name = new_value.to_string(),
                    _ => {}
                }
            }
            let name = self.students.get(row).map(|s| s.name.clone()).unwrap_or_default();
            self.last_edit = format!("第 {} 行 [{}] {} = {}", row, name, field, new_value);
        } else {
            debug!("[Stacked] table change (no payload): {:?}", event.item_index);
        }
    }
}
