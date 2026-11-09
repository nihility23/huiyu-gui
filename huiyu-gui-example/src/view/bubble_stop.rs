//! 事件冒泡与阻断演示页（bubble / stop-propagation）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/bubble_stop`），配合
//! [`bubble_stop.ui`] 现场核对 M24（Option C 真父链冒泡 + 阻断）的真实手感。
//!
//! 外层卡片 `VLayout` 声明 `@click: on_card_click`。点它内部的按钮时，命中事件会经
//! `WidgetRegistry::bubble_events` 沿父链「自内向外」补齐到卡片，连带触发卡片 `@click`；
//! 给内层按钮加阻断后，点它只触发按钮自身、不再上抛卡片。三个按钮各演示一条阻断通道，
//! 但都折叠进同一份 `stop_propagation_config`、判据唯一：
//! - ① `on_plain_click`：不写 `stop-propagation` → 冒泡，按钮 + 卡片计数一起 ++；
//! - ② `on_blocked_click`：DSL 静态 `stop-propagation: true`（E2 构建期）→ 仅按钮 ++；
//! - ③ `on_toggle_click`：`stop-propagation: {{block}}`（E2 运行期绑定经 `set_widget_attr`
//!   双路径折叠）→ 由卡片外的开关按钮实时切换 `block` 字段决定。
//!
//! 计数经 `{{}}` 属性绑定回灌到各 `Label`（与 [`crate::view::mouse_area_demo`] 的
//! `{{status_label}}` 同款）：回调改完模型字段后，框架在本链派发收尾自动重放绑定，无需手动刷新。
//!
//! [`bubble_stop.ui`]: ../../assets/ui/ac/bubble_stop.ui

use std::cell::Cell;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 事件冒泡与阻断演示视图模型。
///
/// 绑定字段（无 `#[state]`）经 `{{}}` 回灌到 `.ui` 里的 `Label`/按钮文本；计数用 `#[state]`
/// `Cell<u32>` 承载（纯内部态，不参与任何 DSL 绑定臂）。
#[view("ui/ac/bubble_stop.ui")]
pub struct BubbleStop {
    /// 外层卡片 `@click` 累计触发的描述（`{{card_info}}`）。
    pub card_info: String,
    /// ① 会冒泡按钮的点击描述（`{{plain_info}}`）。
    pub plain_info: String,
    /// ② 已阻断按钮的点击描述（`{{blocked_info}}`）。
    pub blocked_info: String,
    /// ③ 可切换按钮的点击描述（`{{toggle_info}}`）。
    pub toggle_info: String,
    /// ③ 按钮 `stop-propagation: {{block}}` 的驱动字段（`"true"`/`"false"`）。
    pub block: String,
    /// 卡片外开关按钮的文本（`{{block_label}}`）。
    pub block_label: String,
    /// 开关旁的即时提示（`{{hint}}`）。
    pub hint: String,

    /// 外层卡片被触发次数（仅经内层冒泡命中，非直接点击卡片空白）。
    #[state]
    pub card_n: Cell<u32>,
    /// ① 会冒泡按钮点击次数。
    #[state]
    pub plain_n: Cell<u32>,
    /// ② 已阻断按钮点击次数。
    #[state]
    pub blocked_n: Cell<u32>,
    /// ③ 可切换按钮点击次数。
    #[state]
    pub toggle_n: Cell<u32>,
    /// ③ 按钮当前是否开启阻断（驱动 `block` 字段）。
    #[state]
    pub blocking: Cell<bool>,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl BubbleStop {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    async fn on_create(&mut self) {
        // 复位到初始态：计数归零、③ 按钮默认「不阻断」（冒泡），绑定字段给出可读初值。
        self.card_n.set(0);
        self.plain_n.set(0);
        self.blocked_n.set(0);
        self.toggle_n.set(0);
        self.blocking.set(false);
        self.block = "false".to_string();
        self.refresh_labels();
        self.hint = "点上面的按钮试试：① 会让卡片计数一起涨，② 不会。".to_string();
    }

    /// 外层卡片 `@click`：只会因内层件冒泡命中而触发（点卡片自身空白不产件级命中）。
    /// 计数涨 = 「有内层件没阻断、事件上抛到了这里」。
    #[callback]
    async fn on_card_click(&mut self) {
        self.card_n.set(self.card_n.get() + 1);
        self.refresh_labels();
    }

    /// ① 会冒泡按钮：无 `stop-propagation`，点击后事件继续上抛触发卡片 `on_card_click`。
    #[callback]
    async fn on_plain_click(&mut self) {
        self.plain_n.set(self.plain_n.get() + 1);
        self.refresh_labels();
    }

    /// ② 已阻断按钮：DSL 静态 `stop-propagation: true`，点击后不再上抛卡片。
    #[callback]
    async fn on_blocked_click(&mut self) {
        self.blocked_n.set(self.blocked_n.get() + 1);
        self.refresh_labels();
    }

    /// ③ 可切换按钮：是否上抛取决于当前 `block`（运行期由开关设定）。
    /// 阻断在「命中展开」阶段按当前配置判定，故开关对本按钮的下一次点击生效（先切后点的直觉）。
    #[callback]
    async fn on_toggle_click(&mut self) {
        self.toggle_n.set(self.toggle_n.get() + 1);
        self.refresh_labels();
        let now = if self.blocking.get() { "阻断" } else { "冒泡" };
        self.hint = format!("③ 本次按「{}」处理：{}。", now,
            if self.blocking.get() { "卡片计数未涨（已拦下）" } else { "卡片计数同步上涨（已上抛）" });
    }

    /// 卡片外开关：翻转 `block`，经运行期绑定把③ 按钮的 `stop-propagation` 实时开/关。
    /// 本按钮在卡片之外，自身点击不会冒泡进卡片，故不影响卡片计数。
    #[callback]
    async fn on_toggle_block(&mut self) {
        let on = !self.blocking.get();
        self.blocking.set(on);
        self.block = if on { "true".to_string() } else { "false".to_string() };
        self.refresh_labels();
        self.hint = format!(
            "③ 按钮阻断已「{}」。现在再点③：{}。",
            if on { "开" } else { "关" },
            if on { "只涨③ 计数、卡片计数不动" } else { "③ 与卡片计数一起涨" }
        );
    }

    /// 把各计数器格式化成绑定字段文本（`{{}}` 回灌由框架在回调收尾统一执行）。
    fn refresh_labels(&mut self) {
        self.card_info = format!("外层卡片 @click 累计：{} 次", self.card_n.get());
        self.plain_info = format!("① 会冒泡按钮：{} 次（连同卡片一起涨）", self.plain_n.get());
        self.blocked_info = format!("② 已阻断按钮（DSL true）：{} 次（卡片不受影响）", self.blocked_n.get());
        self.toggle_info = format!("③ 可切换按钮：{} 次（当前阻断＝{}）", self.toggle_n.get(),
            if self.blocking.get() { "开" } else { "关" });
        self.block_label = format!("切换③ 阻断：当前{}", if self.blocking.get() { "【开】" } else { "【关】" });
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    /// 视图已注册、根为 VLayout（非 Window）——原地进入/返回，且内容不落宿主才有真父链。
    #[test]
    fn bubble_stop_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/bubble_stop")
            .expect("view 'ac/bubble_stop' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "bubble_stop empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/bubble_stop"));
    }

    /// 结构钉住三通道 + 冒泡靶：卡片 @click、① 无阻断、② DSL 静态阻断、③ 运行期绑定阻断，
    /// 且运行期字段 `block` 经 `{{block}}` 绑定驱动——防演示页被误改致冒泡/阻断语义不再可观测。
    #[test]
    fn page_wires_card_click_and_three_stop_channels() {
        let v = global_api::create_view("ui/ac/bubble_stop")
            .expect("view 'ac/bubble_stop' not registered");
        let ui = v.get_ui_content();
        // 外层卡片冒泡靶
        assert!(ui.contains("@click: \"on_card_click\""), "missing card @click bubble target");
        // ① 会冒泡：无阻断属性
        assert!(ui.contains("@click: \"on_plain_click\""), "missing plain (bubbling) button");
        // ② DSL 静态阻断：stop-propagation: true
        assert!(ui.contains("stop-propagation: true"), "missing DSL static stop-propagation: true");
        assert!(ui.contains("@click: \"on_blocked_click\""), "missing blocked button");
        // ③ 运行期绑定阻断：stop-propagation: {{block}}
        assert!(ui.contains("stop-propagation: {{block}}"), "missing runtime-binding stop-propagation");
        assert!(ui.contains("@click: \"on_toggle_click\""), "missing toggle button click");
        // 卡片外开关驱动 block
        assert!(ui.contains("@click: \"on_toggle_block\""), "missing block toggle handler");
        // 返回按钮（VLayout 根统一回启动中心）
        assert!(ui.contains("goto_examples_home"), "missing back callback");
    }
}
