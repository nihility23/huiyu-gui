/// 指定 `ui_name` 是否留下一条**待兑现**的模态意图（`PENDING`）。
///
/// 仅供门禁测试钉住「未登记目标应在入口同步早退、绝不在 `PENDING` 里留悬挂意图」：
/// 悬挂的 `PENDING` 若配上一条真正建成却非 Window 根的视图，会让 `note_in_place_modal` 迟到的消费
/// 与父窗拦截判定错位；最坏情形（视图彻底没登记、`NavigateToView` 深处返回 `None`）里这条
/// 意图永不兑现，是「点退出无反应」最难查的形态。同名去重（后发起覆盖），与 [`request_open`] 同表。
#[cfg(test)]
pub(crate) fn has_pending(ui_name: &str) -> bool {
    PENDING
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .contains_key(ui_name)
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

    /// 门禁①：拦截**只**命中父窗，子窗与其它独立窗一律放行。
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

    /// 门禁②：DSL `modal: true` 与 API 意图两条入口都能建立归属，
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

    /// 门禁③：结果串与子视图名分别落在 `value` / `item_data`，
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
        const { assert!(MODAL_RESULT_WIDGET_ID < 0x0000_FFFF_0000_0000); }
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