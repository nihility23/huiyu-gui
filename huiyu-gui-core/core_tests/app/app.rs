#[cfg(test)]
mod navigate_message_tests {
    use super::*;

    /// 只验到「消息怎么造」这一层：投递要真实消息泵、切页要真实窗口，无头环境都不成立。
    /// 但「`window_id` 被谁改写」恰恰是这条链路唯一出过错的地方（恒发 0 ⇒ 靠焦点解析切错窗），
    /// 所以定点透传与 `new_window` 恒假必须钉死。
    fn unpack(msg: UiMessage) -> (crate::event::WindowId, String, bool) {
        match msg {
            UiMessage::NavigateToView { window_id, ui_name, new_window } => (window_id, ui_name, new_window),
            other => panic!("原地导航不该造出别的消息变体：{other:?}"),
        }
    }

    #[test]
    fn window_id_is_carried_through_verbatim() {
        let (window_id, ui_name, new_window) = unpack(Application::navigate_message("ui/login", 42));
        assert_eq!(window_id, 42, "定点投递把窗口 id 弄丢了，等于退回焦点解析");
        assert_eq!(ui_name, "ui/login");
        assert!(!new_window, "定点导航必须原地切页，不能另开窗");
    }

    #[test]
    fn zero_keeps_active_window_resolution() {
        let (window_id, _, new_window) = unpack(Application::navigate_message("ui/login", 0));
        assert_eq!(window_id, 0, "0 是「按当前活跃窗解析」的约定值，不能被替换成别的");
        assert!(!new_window);
    }
}
#[cfg(test)]
mod window_title_tests {
    use super::*;

    /// §11 运行期改标题链路上唯一会写错的地方，是把 `(window_id, title)` 带进 `UserEvent` 时丢了
    /// id（改到别的窗）或改了串（标题残缺）。真正投递要事件循环、`set_title` 要真实窗口，无头都不
    /// 成立，故只钉「变体原样携带两个字段」这一层契约。
    #[test]
    fn set_window_title_event_carries_payload_verbatim() {
        let ev = UserEvent::SetWindowTitle(7, "产品与设计周会".to_string());
        match ev {
            UserEvent::SetWindowTitle(id, title) => {
                assert_eq!(id, 7, "窗口 id 必须原样携带，否则改到别的窗");
                assert_eq!(title, "产品与设计周会", "标题串不得被截断或改写");
            }
            other => panic!("窗口标题事件构造出了别的变体：{other:?}"),
        }
    }

    /// 无头 / 无事件循环时两个入口都须安全 no-op、不 panic（`event_loop_proxy` 取不到即静默丢弃）。
    #[test]
    fn set_window_title_is_headless_safe_noop() {
        Application::set_window_title(1, "无事件循环不应 panic");
        let _ = Application::set_current_window_title("同上");
    }
}
