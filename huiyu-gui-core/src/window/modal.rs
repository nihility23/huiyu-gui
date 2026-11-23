//! 跨窗模态（M67·H27，advice §31 建议 2/3）。
//!
//! ## 缺口原文
//! 「模态」过去只属于**浮层对话框一族**（`Dialog` / `MessageBox` / `ProgressDialog` …）：
//! `modal` 的唯一解析点在 `widget_trait.rs` 的 Dialog 工厂臂，`window/window.rs` 与 `app/app.rs`
//! 零命中；`Window` 是 [`RESERVED_TAGS`](crate::catalog::RESERVED_TAGS) 里的框架特殊节点、
//! 根本不进 `ATTRS` ⇒ 给 `Window { modal: true }` 写了等于没写。开新窗的入口
//! （`Application::navigate_to_view` → `UiMessage::NavigateToView` → `platform::open_view_window`）
//! 也没有 owner / 父窗 / 模态任何入参 ⇒ 新窗与父窗之间连「归属关系」都没表达。
//! 业务因此只能把每个框逐页内联成页内 `Dialog`（ecg-mis 实测 9 页 24 处 + 2 份公共片段）。
//!
//! ## 本模块交付的是「最小组合」，不是系统级模态
//! 按 advice **建议 2** 的口径：`modal` + 父窗 id + **输入拦截**，明确**不要求**真系统级
//! `EnableWindow(parent, FALSE)` / GTK modal hint。三件事：
//! 1. **归属**：一条 [`ModalLink`] 记住「子视图 ↔ 父窗 / 父视图」，父窗由发起导航那一刻的
//!    活跃窗口确定（也可由 DSL `owner:` 指名）；
//! 2. **输入拦截**：[`is_input_blocked`] 在 `Application::handle_inner_event` 与 IME 入口
//!    这两个**唯一漏斗**上短路，父窗的鼠标/键盘/滚轮/IME 一律吞掉（画面照旧渲染，不灰显）；
//! 3. **结果回抛**（建议 3）：子窗关闭时向父视图派发 `on_modal_result`，`event.value` = 结果串、
//!    `event.item_data` = 子视图 `ui_name`。
//!
//! ## 边界（写死，免得每个业务项目各自试一遍）
//! - 只挡**父窗**。其它独立顶层窗（如业务里豁免的「申请单详情 / 既往病例」）不受影响 ——
//!   这正是「窗级模态」与「应用级模态」的区别，本模块取前者。
//! - 只在**真新开窗口**时成立。Android 单窗口（`platform::supports_multi_window()` 为假）与
//!   `navigate_to_view_in_place` 都是原地替换 ⇒ 无「父窗」可挡，[`note_in_place_modal`] 去重告警
//!   一次并忽略该声明（要模态请用页内 `Dialog`，见 `documents/dialog.md`）。
//! - Web 的 `Window` 根导航被平台后端接管成**新浏览器标签页**（`open_view_window` 返 true），
//!   两页不共享内存 ⇒ 同样无从拦截，走同一条告警。
//! - 拦截是**框架输入链**层面的：OS 仍会把焦点/点击派给父窗，只是本框架不再把它交给组件。
//!   父窗标题栏的系统按钮（最小化/关闭）不在拦截范围内。

use std::collections::HashMap;
use std::sync::RwLock;

use once_cell::sync::Lazy;

use crate::event::event::{Event, EventType};
use crate::ui::{ViewId, WidgetFactory};

/// 结果回抛的固定 handler 名（advice §31 建议 3 的 `on_modal_result(view_id, value)`）。
///
/// 不走 `callback_handlers` 路由表登记，而是由
/// [`WidgetFactory::dispatch_named_callback`] 按名直投：路由表会在视图整体重建
/// （resize / 热重载）时被 `clear()` 抹掉，父窗在模态期间恰好 resize 一次就会静默丢结果。
pub const MODAL_RESULT_HANDLER: &str = "on_modal_result";

/// 结果事件的合成 widget id：与真实组件 `layout.id`（低位递增）和全局快捷键合成 id
/// （`0x0000_FFFF_FFFF_FFFF` 起递减）两个区间都不重叠。业务不需要按它寻址，仅作事件来源标记。
pub const MODAL_RESULT_WIDGET_ID: u64 = 0x0000_F000_0000_0001;

/// 一条模态归属：子视图挂在哪个父窗上、结果串是什么。
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModalLink {
    /// 模态子窗当前承载的视图 id（关窗即失效）。
    pub child_view_id: ViewId,
    /// 子视图 `ui_name`（回抛时交给父视图辨认「是哪个框回来了」）。
    pub child_ui_name: String,
    /// 发起导航那一刻父窗承载的视图 id —— 结果回抛的收件人。
    pub owner_view_id: ViewId,
    /// 父窗 id：输入拦截按它命中。0 = 未知（headless / 反查失败）⇒ 不拦截任何窗。
    pub owner_window_id: u64,
    /// 子窗自报的结果串（`close_modal_view_with_result`）；`None` = 用户直接 ✕ 关窗。
    pub result: Option<String>,
}

/// 已建立的模态归属表（进程级；同一时刻可有多条，各自挡各自的父窗）。
static LINKS: Lazy<RwLock<Vec<ModalLink>>> = Lazy::new(|| RwLock::new(Vec::new()));

/// 开窗口**之前**记下的模态意图：`ui_name → 发起时的父窗/父视图`。
///
/// 为什么需要它：`Application::open_modal_view` 在调用方线程上发起，而「新视图 id」要到
/// UI 消息泵的 `NavigateToView` 臂里才诞生，两处之间隔着一条异步消息。父窗身份必须在
/// **发起那一刻**定格 —— 等建窗完成时焦点早已落到新窗上，再取「当前活跃窗口」就取错了。
static PENDING: Lazy<RwLock<HashMap<String, PendingModal>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 一次待兑现的模态意图。
#[derive(Clone, Copy, Debug)]
struct PendingModal {
    owner_window_id: u64,
    owner_view_id: ViewId,
}

/// 「原地导航却声明了模态」的去重告警表（键只取 `ui_name`，不含 id ⇒ 不会无界增长）。
static IN_PLACE_WARNED: Lazy<RwLock<std::collections::HashSet<String>>> =
    Lazy::new(|| RwLock::new(std::collections::HashSet::new()));

// ==================== 纯判定（可单测，不碰全局表） ====================

/// 归属判定：本次新开窗口是否该建立模态、父窗/父视图取谁。
///
/// 优先级（advice 建议 1 的两种形态在此合流）：
/// 1. **API 意图**（`open_modal_view` 记下的 pending）—— 调用方显式要求模态，压过 DSL；
/// 2. **DSL `owner:`** 指名的视图 —— 按 `ui_name` 反查它当前所在的窗与视图 id；
/// 3. **发起导航的窗口**（fallback）—— 绝大多数情形就是它。
///
/// 返回 `None` = 不模态（DSL 没写 `modal: true` 且无 API 意图）。
fn decide_modal(
    dsl_modal: bool,
    dsl_owner: Option<&str>,
    pending: Option<PendingModal>,
    fallback_owner_window: u64,
    fallback_owner_view: ViewId,
    resolve_by_ui_name: impl Fn(&str) -> Option<(u64, ViewId)>,
) -> Option<(u64, ViewId)> {
    if !dsl_modal && pending.is_none() {
        return None;
    }
    if let Some(p) = pending {
        return Some((p.owner_window_id, p.owner_view_id));
    }
    if let Some(name) = dsl_owner {
        if let Some(found) = resolve_by_ui_name(name) {
            return Some(found);
        }
        tracing::warn!(
            "M67·H27: Window 的 owner `{name}` 未命中任何存活视图，模态归属回落发起窗口"
        );
    }
    Some((fallback_owner_window, fallback_owner_view))
}

/// 输入拦截判定：`window_id` 是否正被某条模态归属挡住。
///
/// 只比父窗 id，故模态子窗自己与其它独立窗天然放行。`owner_window_id == 0`（未知）不拦截 ——
/// 宁可漏挡也不要把一个来路不明的 id 当成「挡所有窗」。
fn blocks(links: &[ModalLink], window_id: u64) -> bool {
    links.iter().any(|l| l.owner_window_id != 0 && l.owner_window_id == window_id)
}

// ==================== 对外出口 ====================

/// 记下「以 `owner_window_id` 为父窗，模态打开 `ui_name`」的意图（`Application::open_modal_view`）。
///
/// 同名重复发起按**覆盖**处理（后一次发起的父窗才是用户正在交互的那个）。
pub(crate) fn request_open(ui_name: &str, owner_window_id: u64, owner_view_id: ViewId) {
    PENDING
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(ui_name.to_string(), PendingModal { owner_window_id, owner_view_id });
}

/// 新窗口视图诞生后兑现模态意图：读 DSL 声明 + 取 pending，命中则建立归属。
///
/// 调用点在 `app::handle_ui_message` 的 `NavigateToView` **新窗分支**（`CreateWindowForView`
/// 投递之前）—— 此刻 `new_view_id` 已登记进 `VIEW_REGISTRY`，DSL 与 `ui_name` 都读得到。
/// 返回是否建立了模态归属（供日志/单测）。
pub(crate) fn attach_if_modal(
    child_view_id: ViewId,
    child_ui_name: &str,
    fallback_owner_window: u64,
    fallback_owner_view: ViewId,
) -> bool {
    let pending = PENDING
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .remove(child_ui_name);
    let (dsl_modal, dsl_owner) = WidgetFactory::view_window_modal_decl(child_view_id);
    let Some((owner_window_id, owner_view_id)) = decide_modal(
        dsl_modal,
        dsl_owner.as_deref(),
        pending,
        fallback_owner_window,
        fallback_owner_view,
        |name| {
            // 按 ui_name 反查存活视图 → 其所在窗。用**非阻塞**版反查：本函数在导航链上，
            // 阻塞版会与正持窗口锁的渲染/resize 路径构成 ABBA（本仓 M19 铁律）。
            let vid = WidgetFactory::all_view_ids()
                .into_iter()
                .find(|v| WidgetFactory::view_ui_name(*v).as_deref() == Some(name))?;
            let wid = crate::app::app::Application::try_window_id_of_view(vid)?;
            Some((wid, vid))
        },
    ) else {
        return false;
    };
    let link = ModalLink {
        child_view_id,
        child_ui_name: child_ui_name.to_string(),
        owner_view_id,
        owner_window_id,
        result: None,
    };
    tracing::debug!(
        "M67·H27: 模态归属建立 child={}({}) owner_window={} owner_view={}",
        child_view_id, child_ui_name, owner_window_id, owner_view_id
    );
    LINKS.write().unwrap_or_else(|p| p.into_inner()).push(link);
    true
}

/// 父窗输入是否应被拦截（`handle_inner_event` / `ime_event_to_window` 两个漏斗的唯一判据）。
///
/// 顺带**惰性清账**：子视图已从注册表消失（关窗 / 导航注销）的归属就地摘除 —— 否则父窗会被
/// 一条早已死掉的模态永久挡死。这比在四端 backend 的关窗路径上逐处挂钩子可靠得多。
pub fn is_input_blocked(window_id: u64) -> bool {
    let mut links = LINKS.write().unwrap_or_else(|p| p.into_inner());
    links.retain(|l| WidgetFactory::get_widget_registry_sync(l.child_view_id).is_some());
    blocks(&links, window_id)
}

/// 原地导航（Android 单窗口 / `navigate_to_view_in_place` / Web 新标签页）却声明了模态：
/// 消费掉 pending 并去重告警一次，**不改变任何既有行为**。
///
/// `view_id` 为 `None` 用于 Web 接管分支（新视图根本不在本进程诞生），此时改按 `ui_name`
/// 读 DSL 声明，保证「写了 modal 却静默无效」在两条路径上都能被诊断到。
pub(crate) fn note_in_place_modal(ui_name: &str, view_id: Option<ViewId>) {
    let pending = PENDING.write().unwrap_or_else(|p| p.into_inner()).remove(ui_name);
    let dsl_modal = match view_id {
        Some(vid) => WidgetFactory::view_window_modal_decl(vid).0,
        None => WidgetFactory::ui_window_modal_decl(ui_name).0,
    };
    if pending.is_none() && !dsl_modal {
        return;
    }
    let first = IN_PLACE_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(ui_name.to_string());
    if first {
        tracing::warn!(
            "M67·H27: 视图 `{ui_name}` 声明了模态，但本次是**原地替换**（单窗口平台 / \
             navigate_to_view_in_place / Web 新标签页），没有可拦截的父窗 ⇒ 模态声明被忽略。\
             需要「挡住底层操作」请改用页内 Dialog（modal: true），见 documents/dialog.md"
        );
    }
}

/// 子窗自报结果（`Application::close_modal_view_with_result`）：写进归属，等关窗时回抛。
/// 返回是否命中一条存活归属（`false` = 调用方不在模态子窗里）。
pub(crate) fn set_result(child_view_id: ViewId, value: &str) -> bool {
    let mut links = LINKS.write().unwrap_or_else(|p| p.into_inner());
    match links.iter_mut().find(|l| l.child_view_id == child_view_id) {
        Some(l) => {
            l.result = Some(value.to_string());
            true
        }
        None => false,
    }
}

/// 摘出某子视图的归属（关窗回抛用）。摘出即失效，父窗随即恢复输入。
pub(crate) fn take_by_child(child_view_id: ViewId) -> Option<ModalLink> {
    let mut links = LINKS.write().unwrap_or_else(|p| p.into_inner());
    let idx = links.iter().position(|l| l.child_view_id == child_view_id)?;
    Some(links.remove(idx))
}

/// 关窗钩子：`CloseRequested` 臂已读出本窗承载的 `view_id`，据此摘出归属供回抛。
///
/// 与 [`take_by_child`] 同一张表、同一判据（子视图 id），单独立一个名字只为把调用场景写清：
/// OS ✕ 与 `Application::close_window` 汇流于 `UiMessage::CloseRequested`，故只需这一处钩子。
pub(crate) fn take_by_window(view_id: Option<ViewId>) -> Option<ModalLink> {
    take_by_child(view_id?)
}

/// 把结果回抛给父视图（advice §31 建议 3）。
///
/// 载荷口径：`event.value` = 结果串（子窗没自报时为 `""`）、`event.item_data` = 子视图 `ui_name`、
/// `event.widget_id` = [`MODAL_RESULT_WIDGET_ID`]、`event_type` = `Close`。
/// 走的是与真实点击**同一条**回调执行链（含三级回落 / 限流 / 收尾回灌），故父视图既可用
/// `#[callback] async fn on_modal_result(&mut self, event: &Event)` 成员方法接，也可用
/// `register_global_callback` 的共享实现接。
pub(crate) async fn deliver_result(link: &ModalLink) {
    let event = Event::new(EventType::Close, MODAL_RESULT_WIDGET_ID)
        .with_value(link.result.clone().unwrap_or_default())
        .with_item_data(link.child_ui_name.clone());
    let hit = WidgetFactory::dispatch_named_callback(link.owner_view_id, MODAL_RESULT_HANDLER, event).await;
    if !hit {
        tracing::debug!(
            "M67·H27: 模态结果已回抛但父视图 {} 未实现 `{}`（子窗={}）",
            link.owner_view_id, MODAL_RESULT_HANDLER, link.child_ui_name
        );
    }
}

/// 当前存活的模态归属条数（诊断与单测）。
pub fn active_count() -> usize {
    LINKS.read().unwrap_or_else(|p| p.into_inner()).len()
}

/// 指定 `ui_name` 是否留下一条**待兑现**的模态意图（`PENDING`，诊断与单测）。
///
/// advice §50 建议 3 的门禁靠它钉死「未登记目标应在入口同步早退、绝不在 `PENDING` 里留悬挂意图」：
/// 悬挂的 `PENDING` 若配上一条真正建成却非 Window 根的视图，会让 `note_in_place_modal` 迟到的消费
/// 与父窗拦截判定错位；而在最坏情形（视图彻底没登记、`NavigateToView` 深处返回 `None`）里，这条
/// 意图永不兑现，是「点退出无反应」最难查的形态。同名去重（后发起覆盖），与 [`request_open`] 同表。
pub(crate) fn has_pending(ui_name: &str) -> bool {
    PENDING
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(ui_name)
}

/// 清空全部归属与待兑现意图（热重载 / 单测拆除现场）。
pub fn clear() {
    LINKS.write().unwrap_or_else(|p| p.into_inner()).clear();
    PENDING.write().unwrap_or_else(|p| p.into_inner()).clear();
    IN_PLACE_WARNED.write().unwrap_or_else(|p| p.into_inner()).clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(child: ViewId, owner_window: u64, owner_view: ViewId) -> ModalLink {
        ModalLink {
            child_view_id: child,
            child_ui_name: format!("ui/child{child}"),
            owner_view_id: owner_view,
            owner_window_id: owner_window,
            result: None,
        }
    }

    /// 门禁①（advice §31 建议 2）：拦截**只**命中父窗，子窗与其它独立窗一律放行。
    /// 这条是「窗级模态 ≠ 应用级模态」的判据，写错就会把业务豁免的两个独立窗一起挡死。
    #[test]
    fn input_block_hits_owner_window_only() {
        let links = vec![link(10, 1, 5)];
        assert!(blocks(&links, 1), "父窗应被挡");
        assert!(!blocks(&links, 2), "其它独立窗不受影响");
        assert!(!blocks(&links, 3), "模态子窗自己必须能交互");
        assert!(!blocks(&[], 1), "无归属 ⇒ 零拦截（未声明模态的既有应用逐字不变）");

        // owner_window_id == 0（反查失败）不得当成「挡所有窗」
        let unknown = vec![link(10, 0, 5)];
        assert!(!blocks(&unknown, 0));
        assert!(!blocks(&unknown, 1));

        // 多条归属各挡各自的父窗
        let two = vec![link(10, 1, 5), link(11, 2, 6)];
        assert!(blocks(&two, 1));
        assert!(blocks(&two, 2));
        assert!(!blocks(&two, 3));
    }

    /// 门禁②（advice 建议 1）：DSL `modal: true` 与 API 意图两条入口都能建立归属，
    /// 且**没写就是非模态**（零回归护栏）。
    #[test]
    fn modal_decl_and_api_intent_both_link() {
        let noop = |_: &str| None;
        // 未声明 + 无意图 ⇒ 不模态
        assert_eq!(decide_modal(false, None, None, 1, 5, noop), None);
        // DSL 声明 ⇒ 归属回落发起窗口
        assert_eq!(decide_modal(true, None, None, 1, 5, noop), Some((1, 5)));
        // API 意图压过 DSL：即便 DSL 没写 modal 也模态，父窗取发起那一刻定格的值
        let pending = Some(PendingModal { owner_window_id: 7, owner_view_id: 70 });
        assert_eq!(decide_modal(false, None, pending, 1, 5, noop), Some((7, 70)));
        // DSL owner 指名 ⇒ 按 ui_name 反查到的窗/视图优先于 fallback
        let resolve = |n: &str| if n == "ui/main" { Some((9, 90)) } else { None };
        assert_eq!(decide_modal(true, Some("ui/main"), None, 1, 5, resolve), Some((9, 90)));
        // owner 指了个不存在的视图 ⇒ 回落发起窗口（而不是静默不模态）
        assert_eq!(decide_modal(true, Some("ui/ghost"), None, 1, 5, resolve), Some((1, 5)));
        // 空 owner 串由读取口归一为 None，这里再兜一层：反查不中即回落
        assert_eq!(decide_modal(true, Some(""), None, 1, 5, resolve), Some((1, 5)));
    }

    /// 门禁③（advice 建议 3）：结果串与子视图名分别落在 `value` / `item_data`，
    /// 未自报结果（用户直接 ✕）时 value 为空串而非 panic。
    #[test]
    fn result_payload_carries_value_and_child_name() {
        let mut l = link(10, 1, 5);
        l.result = Some("ok:42".to_string());
        let ev = Event::new(EventType::Close, MODAL_RESULT_WIDGET_ID)
            .with_value(l.result.clone().unwrap_or_default())
            .with_item_data(l.child_ui_name.clone());
        assert_eq!(ev.text(), "ok:42");
        assert_eq!(ev.item_data.as_deref(), Some("ui/child10"));
        assert_eq!(ev.widget_id, MODAL_RESULT_WIDGET_ID);

        let bare = link(11, 1, 5);
        let ev2 = Event::new(EventType::Close, MODAL_RESULT_WIDGET_ID)
            .with_value(bare.result.clone().unwrap_or_default());
        assert_eq!(ev2.text(), "", "✕ 直接关窗 ⇒ 空结果串");
    }

    /// 门禁④：合成 id 不与全局快捷键的合成区间重叠（后者自 `0x0000_FFFF_FFFF_FFFF` 递减）。
    #[test]
    fn synthetic_id_avoids_shortcut_band() {
        assert!(MODAL_RESULT_WIDGET_ID < 0x0000_FFFF_0000_0000);
        assert_ne!(MODAL_RESULT_WIDGET_ID, 0);
    }

    /// 门禁⑤：归属表的生命周期——建立、写结果、摘出即失效（父窗随即恢复输入）。
    /// 用 `take_by_child` 而非 `is_input_blocked`，后者要查真实视图注册表（headless 下恒空）。
    #[test]
    fn link_lifecycle_set_result_then_take() {
        clear();
        assert_eq!(active_count(), 0);
        assert!(!set_result(999, "x"), "无归属时写结果应返 false 而不是 panic");
        assert!(take_by_child(999).is_none());

        LINKS.write().unwrap().push(link(10, 1, 5));
        assert_eq!(active_count(), 1);
        assert!(set_result(10, "done"));
        let taken = take_by_child(10).expect("应摘出");
        assert_eq!(taken.result.as_deref(), Some("done"));
        assert_eq!(taken.owner_view_id, 5);
        assert_eq!(active_count(), 0, "摘出即失效");
        assert!(take_by_child(10).is_none(), "重复摘出不得再命中");
        clear();
    }
}