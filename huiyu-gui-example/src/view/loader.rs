//! 动态装载 Loader 演示视图模型（-L5，五处同步的 ⑤）
//!
//! 补齐 [`loader.md`] 里 **Loader** 的实机语义：运行期按 `active` 装载/卸载一段 `.ui` 片段，
//! 装载前那块界面**根本不存在**（不建控件、不进布局内容、不请求片段资源），Loader 自身按
//! 声明尺寸占位；`source` 也可写 `{{}}` 绑定 ⇒ 同一块位置能换挂另一份片段。
//!
//! 与三个近亲的分工（一句话）：`Include` 解析期内联不可撤；`Repeater` 按数据条数展开；
//! `if/else` 是兄弟互斥折叠到 `hidden`（件早就建好）；**只有 Loader 是运行期净增删整棵子树**。
//!
//! 六个分区对着 Roadmap  的判据：
//! 1. **静态档**：字面 `source`、没写 `active` ⇒ 缺省即挂（首帧就是内容）。
//! 2. **绑定档** `active: {{show_detail}}`：随字段装载/卸载，并带 `on-loaded` / `on-unloaded`
//!    边沿计数（判据 1、L5）——同值重跑不重派，切换才 +1。
//! 3. **换源档** `source: {{tab == 0 ? A : B}}`：路径由表达式求出；换源只派 `on-loaded`，
//!    **不虚构卸载边沿**（口径见文档「边沿回调」）。
//! 4. **失败档**：`source` 指向不存在的片段 ⇒ 去重告警一次 + 占位保留 + 不 panic，
//!    同一个坏源不会再读盘，**换源才会重试**（判据 5）。
//! 5. **占位对比**：同尺寸两枚 Loader，一枚 `active: false` 一枚 `active: true` ⇒ 未装载那枚
//!    只是中间空着，位置照占（不是 `hidden` 的「零尺寸 + 兄弟补位」，L4）。
//! 6. **同源两处**：同一片段挂两条 Loader ⇒ 解析缓存回同一批 id，撞宿主 id 时统一换发，
//!    两份都是活件、id 互不重叠（判据 3）。
//!
//! 懒装载的账目判据（未激活不建件 / 反复装卸 1000 轮不留残账 / 失败只落一条账 / 回调只在边沿 /
//! 自引用片段链被拦停）由 `huiyu-gui-core` 的 `widget_factory::loader_criteria_tests` 端到端钉住；
//! 本页只做**覆盖面**校验（六档真的落进 `.ui`、回调齐备、根为 VLayout 原地进入/返回）。
//!
//! [`loader.md`]: ../../huiyu-gui/documents/loader.md

use tracing::debug;
use huiyu_gui::common::asset::register_dynamic_asset;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 片段资源路径：DSL 里写的就是这三个串，注册键与它们**逐字相同**。
pub const FRAGMENT_HEADER: &str = "assets/ui/part/loader_header.ui";
pub const FRAGMENT_A: &str = "assets/ui/part/loader_a.ui";
pub const FRAGMENT_B: &str = "assets/ui/part/loader_b.ui";

/// 把三份演示片段登记进**动态资源表**（与 `view::custom_component::register()` 同一装配时机）。
///
/// 为什么示例要显式登记、而不只靠 `assets/` 里的文件：`build.rs` 的内嵌白名单**有意排除** `.ui`
/// （视图 DSL 由 `#[view]` 宏单独烤入），Web/Android 因此没有运行期文件系统可读 ⇒ 片段会
/// 恒失败。这里用 `include_str!` 把片段随应用编译期烘进动态表，四端取到的是同一份字节；
/// 桌面仍然保留磁盘上的 `.ui` 供设计器与编辑使用（动态表优先，行为一致）。
/// 真实项目二选一即可：随产物分发 `.ui`（改片段不必重编），或像这样编译期内联（产物自足）。
pub fn register_fragments() {
    register_dynamic_asset(FRAGMENT_HEADER, include_str!("../../assets/ui/part/loader_header.ui").as_bytes().to_vec());
    register_dynamic_asset(FRAGMENT_A, include_str!("../../assets/ui/part/loader_a.ui").as_bytes().to_vec());
    register_dynamic_asset(FRAGMENT_B, include_str!("../../assets/ui/part/loader_b.ui").as_bytes().to_vec());
}

/// Loader 演示视图模型
#[view("ui/ac/loader.ui")]
pub struct LoaderDemo {
    /// ② 绑定档装载开关：驱动 `active: {{show_detail}}`
    pub show_detail: bool,
    /// ③ 换源档下标：0 → loader_a.ui，1 → loader_b.ui
    pub tab: i32,
    /// ④ 失败档开关：true ⇒ source 求出的是**不存在**的片段路径
    pub bad_source: bool,
    /// `on-loaded` 实际派发次数（边沿判据的回显：同值重跑不该涨）
    pub loaded_count: i32,
    /// `on-unloaded` 实际派发次数
    pub unloaded_count: i32,
    /// 片段内 `{{frag_title}}` 读的宿主字段（证明装载进去的是**活件**，不是一次性快照）
    pub frag_title: String,
    /// 底部状态回显
    pub status: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LoaderDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值（② 默认装载、③ 挂 A、④ 先给好源）
    async fn on_create(&mut self) {
        debug!("[LoaderDemo] View created");
        self.show_detail = true;
        self.tab = 0;
        self.bad_source = false;
        self.loaded_count = 0;
        self.unloaded_count = 0;
        self.frag_title = "片段标题（宿主字段 {{frag_title}} 回灌）".to_string();
        self.status = "六档演示就绪：② 装载中；点「active 取反」看装载/卸载与边沿计数".to_string();
    }

    /// ② 切换 `active` ⇒ 装载或卸载整棵子树（回调收尾那次 `sync_loaders` 落地）
    #[callback]
    async fn toggle_active(&mut self) {
        self.show_detail = !self.show_detail;
        self.status = if self.show_detail {
            "② active = true ⇒ 已发起装载：读片段 → 解析 → 建件 → 挂进 Loader.children → 重排".to_string()
        } else {
            format!(
                "② active = false ⇒ 已反向销毁：子树件从注册表摘除、绑定表 retain、装载账清空（loaded={} / unloaded={}）",
                self.loaded_count, self.unloaded_count
            )
        };
    }

    /// ③ 换源 ⇒ 只派 `on-loaded`；换源期间这块界面一直都在
    #[callback]
    async fn swap_source(&mut self) {
        self.tab = 1 - self.tab;
        self.status = format!(
            "③ source 换成 {} ⇒ 只派 on-loaded（不虚构卸载边沿），unloaded 计数仍为 {}",
            if self.tab == 0 { "loader_a.ui" } else { "loader_b.ui" },
            self.unloaded_count
        );
    }

    /// ④ 把 `source` 求成不存在的片段 ⇒ 告警一次 + 占位保留 + 不 panic（判据 5）
    #[callback]
    async fn break_source(&mut self) {
        self.bad_source = true;
        self.status = "④ 已换成坏源：装载失败只告警一次、占位保留、不 panic；同一个坏源不会再读盘".to_string();
    }

    /// ④ 换回好源 ⇒ 失败结论被新源顶掉，立刻重试装载（判据 5 的「换源才会再试」）
    #[callback]
    async fn fix_source(&mut self) {
        self.bad_source = false;
        self.status = "④ 换回好源 ⇒ 重新尝试装载（失败不是本页永久禁用）".to_string();
    }

    /// 片段内按钮：装载进来的件与手写在宿主里的件**毫无二致**（回调登记在宿主路由表）
    #[callback]
    async fn on_fragment_clicked(&mut self) {
        self.frag_title = format!("片段回调已打进来（第 {} 次）", self.loaded_count.max(1));
        self.status = "①② 片段里的 @click 打到宿主 #[callback] ⇒ 装载产物是活件，不是快照".to_string();
    }

    /// `on-loaded`：Loader 挂上内容时派一次（事件类型为既有 `VisibleChange`，不新造）
    #[callback]
    async fn on_fragment_loaded(&mut self) {
        self.loaded_count += 1;
        self.status = format!("on-loaded 派发 #{}（边沿触发，同值重跑不重派）", self.loaded_count);
    }

    /// `on-unloaded`：Loader 撤下内容时派一次
    #[callback]
    async fn on_fragment_unloaded(&mut self) {
        self.unloaded_count += 1;
        self.status = format!("on-unloaded 派发 #{}（子树已反向销毁）", self.unloaded_count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui::core::common::global_api;

    const PAGE: &str = "ui/ac/loader";

    /// 门禁侧钉子：片段必须先登记（否则桌面之外恒失败），且本页六档真的落进 `.ui`、回调齐备；
    /// 根为 VLayout（原地进入/返回）。
    #[test]
    fn loader_view_is_registered_and_layout_root() {
        register_fragments();
        assert!(
            huiyu_gui::common::asset::dynamic_asset(FRAGMENT_HEADER).is_some(),
            "片段 {FRAGMENT_HEADER} 未登记进动态资源表"
        );
        let v = global_api::create_view(PAGE).expect("view 'ac/loader' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "loader empty content");
        assert!(!global_api::check_ui_is_window_root(PAGE), "Loader 演示根应为 VLayout（原地导航）");
    }

    /// **覆盖面**判据：L1（source/active/as 与 `{{}}` 换源）、L4（未激活占位）、L5（两个边沿回调）
    /// 都写进了页面 DSL，且控制回调齐备。
    #[test]
    fn g_page_declares_every_loader_mode() {
        register_fragments();
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        // L1：静态档字面 source + 绑定档 active + 换源档三元 + 命名句柄
        assert!(ui.contains(&format!("source: \"{FRAGMENT_HEADER}\"")), "缺少静态档字面 source 演示");
        assert!(ui.contains("active: {{show_detail}}"), "缺少绑定档 active: {{{{show_detail}}}} 演示");
        assert!(ui.contains("source: {{tab == 0 ?"), "缺少换源档 source 绑定演示");
        assert!(ui.contains("as: \"detail\""), "缺少 as 命名句柄演示");
        // L5：两个边沿回调属性都在
        for h in ["on-loaded: \"on_fragment_loaded\"", "on-unloaded: \"on_fragment_unloaded\""] {
            assert!(ui.contains(h), "缺少 {h} 声明");
        }
        // L4：未装载占位那枚（active: false）必须显式声明，与 active: true 同尺寸对照
        assert!(ui.contains("active: false"), "缺少 active: false 的占位对照");
        // 控制回调都在页面里有落点
        for h in ["toggle_active", "swap_source", "break_source", "fix_source", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
        // 六档分区齐备：① 静态 1 + ② 绑定 1 + ③ 换源 1 + ④ 失败 1 + ⑤ 占位对照 2 + ⑥ 同源两处 2
        assert_eq!(ui.matches("Loader {").count(), 8, "页面应声明八条 Loader（六档 + 两枚对照 + 同源两处）");
    }

    /// 入口是 launcher **GridLayout + Repeater 卡片网格**数据源中的一张卡（统一 @click: "goto_card"）。
    #[test]
    fn loader_entry_is_a_card_in_the_launcher_grid() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert!(ui.contains("GridLayout {") && ui.contains("model: {{cards}}"), "启动中心应为 GridLayout + Repeater 网格");
        assert!(ui.contains("@click: \"goto_card\""), "卡片应走统一导航回调");
        assert!(
            crate::view::launcher::CARD_SEEDS.iter().any(|c| c.4 == "ui/ac/loader"),
            "Loader 页需要网格卡片入口一项"
        );
    }
}
