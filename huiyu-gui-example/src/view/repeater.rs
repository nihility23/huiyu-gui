//! Repeater 重复器示例（从启动中心 `ac/launcher` 卡片进入的独立演示页 `ac/repeater`）
//!
//! Repeater 是**非可视化容器**：绑定视图 `Vec<T>` 字段（`model` / `data` 皆可），按数据项数
//! 把「委托模板」（Repeater 的**直接子节点**）克隆若干份，把 `{{字段}}` / `{{index}}` 烘成当前项
//! 字面值后**注入父布局容器的 children**——展开项就是父容器的兄弟节点，原生参与布局与事件派发，
//! 无需专用行协议（对比 [List](super::all_components) 自绘行、行内子件由 List 内部管理）。
//!
//! 本页演示三条主用法：
//! 1. **静态展开**：`on_create` 预置 3 条数据，首帧即得 3 行。
//! 2. **反查当前项**：注入项里的「选中」按钮 `@click: click_repeater_item`，回调经
//!    `global_api::repeater_context(event.widget_id)` 拿到 `(repeater_id, item_index)`，
//!    经 `global_api::repeater_item_field(event.widget_id, "name")` 读出该项的 `name` 字段
//!    ——反查通道对注入项本身或其任意后代 id 均可命中（框架按 expand 时的登记表回溯）。
//! 3. **数据变化 & 增量复用**：`append_item` / `remove_last` / `reset_items` 改写 `items`，
//!    框架按 index 增量复用原有节点（保留 id 与交互态），只在尾部补 / 截；项数与模板引用字段
//!    同值时整次跳过重建，点击等高频路径不会反复重排一个内容稳定的 Repeater。
//!
//! 根为 `VLayout`（非 `Window`）：进入本页面为原地替换，「← 返回首页」按钮走
//! `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口，与其他示例入口一致。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// Repeater 演示数据项：字段名 `name` 对应委托模板里的 `{{name}}`
/// （展开时按当前项烘成字面值）；`#[key]` 标记的 `id` 供反查/稳定标识。
#[derive(Clone, Debug, Default, huiyu_gui::huiyu_gui_macros::FieldAccessor)]
pub struct RepeaterItem {
    #[key]
    pub id: u64,
    pub name: String,
}
impl RepeaterItem {
    pub fn new(id: u64, name: &str) -> RepeaterItem {
        RepeaterItem { id, name: name.to_string() }
    }
}

/// Repeater 演示视图模型
#[view("ui/ac/repeater.ui")]
pub struct RepeaterDemo {
    /// Repeater `model: {{items}}` 绑定的数据源；委托按此数量克隆展开并注入父布局
    pub items: Vec<RepeaterItem>,
    /// 反查回显（`{{status_label}}` 绑定）：点第几项、该项 name；数据变化时的当前项数
    pub status_label: String,
    /// 当前项数（`{{item_count}}` 绑定），与 `items.len()` 同步，便于在页头读数显示
    pub item_count: usize,
}

/// 初始三条演示数据的 `(id, name)` 表
const SEED_ITEMS: [(u64, &str); 3] = [
    (1, "第一项"),
    (2, "第二项"),
    (3, "第三项"),
];

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl RepeaterDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：预置 3 条演示数据，页头读数与状态标签一并初始化
    async fn on_create(&mut self) {
        debug!("[RepeaterDemo] View created, seeding {} items", SEED_ITEMS.len());
        self.items = SEED_ITEMS.iter().map(|(id, name)| RepeaterItem::new(*id, name)).collect();
        self.item_count = self.items.len();
        self.status_label = "（尚未点击任何 Repeater 项）".to_string();
    }

    /// Repeater 委托内「选中」按钮 `@click`：注入子项各持全新 id，框架按被点按钮的
    /// `event.widget_id` 经 `global_api::repeater_context` 反查「点是第几项」、经
    /// `repeater_item_field` 读出该项 `name`，回显到底部 `{{status_label}}` 标签。
    #[callback]
    async fn click_repeater_item(&mut self, event: &Event) {
        let widget_id = event.widget_id;
        match global_api::repeater_context(widget_id) {
            Some((_repeater_id, index)) => {
                let name = global_api::repeater_item_field(widget_id, "name").unwrap_or_default();
                self.status_label = format!("点击了第 {} 项：{}", index + 1, name);
                debug!("[RepeaterDemo] Repeater item {} (name={}) clicked", index, name);
            }
            None => {
                self.status_label = "未反查到 Repeater 项（该按钮不是注入子件？）".to_string();
                debug!("[RepeaterDemo] reverse lookup missed widget_id={}", widget_id);
            }
        }
    }

    /// 追加一项：演示「按 index 增量复用」——项数 3→4 时前 3 项复用原节点（保留 id），
    /// 只在末尾补 1 份；新节点的 id 与旧节点不同、事件互不冲突。
    #[callback]
    async fn append_item(&mut self) {
        let next_id = self.items.len() as u64 + 1;
        self.items.push(RepeaterItem::new(next_id, &format!("新增第 {} 项", next_id)));
        self.item_count = self.items.len();
        self.status_label = format!("已追加：现共 {} 项（前 {} 项复用原节点）", self.item_count, self.item_count - 1);
        debug!("[RepeaterDemo] append -> {} items", self.item_count);
    }

    /// 移除末项：演示「截断尾部」——项数 4→3 时末尾节点被丢弃，其余保留。
    #[callback]
    async fn remove_last(&mut self) {
        if self.items.pop().is_some() {
            self.item_count = self.items.len();
            self.status_label = format!("已移除末项：现共 {} 项", self.item_count);
        } else {
            self.status_label = "数据已为空".to_string();
        }
        debug!("[RepeaterDemo] remove_last -> {} items", self.item_count);
    }

    /// 复位为初始 3 条：演示同值跳过——若已处于初值（项数与字段值都未变），
    /// 下一次 sync_view_data 会跳过重建。
    #[callback]
    async fn reset_items(&mut self) {
        self.items = SEED_ITEMS.iter().map(|(id, name)| RepeaterItem::new(*id, name)).collect();
        self.item_count = self.items.len();
        self.status_label = format!("已重置为 {} 项", self.item_count);
        debug!("[RepeaterDemo] reset -> {} items", self.item_count);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn repeater_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/repeater")
            .expect("view 'ac/repeater' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "repeater empty content");
        // 根为 VLayout（非 Window）：与 launcher 里其他组件示例入口一致，原地替换。
        assert!(!global_api::check_ui_is_window_root("ui/ac/repeater"));
        // Repeater 标签、model 绑定与关键回调齐备
        assert!(ui.contains("Repeater {"), "missing Repeater tag");
        assert!(ui.contains("model: {{items}}"), "missing model binding");
        for h in ["click_repeater_item", "append_item", "remove_last", "reset_items", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }
}
