#[cfg(test)]
mod stop_propagation_tests {
    use super::{Event, EventType};

    /// `stop_propagation` 默认 `false`——保证「不写阻断 = 与今日逐字一致」的向后兼容底线。
    #[test]
    fn defaults_to_false() {
        let e = Event::new(EventType::Click, 7);
        assert!(!e.is_stopped(), "新建事件默认不得阻断冒泡");
    }

    /// builder 与 setter/getter 往返：`with_stop_propagation` 链式置位、`set_stop_propagation` 就地置位。
    #[test]
    fn builder_and_setter_roundtrip() {
        assert!(Event::new(EventType::Click, 1).with_stop_propagation(true).is_stopped());
        let mut e = Event::new(EventType::Click, 2);
        e.set_stop_propagation();
        assert!(e.is_stopped());
    }

    /// Clone 与 `with_value_cloned` 都必须保留该标志：阻断意图若在手递/派发途中丢失即静默失效。
    #[test]
    fn clone_preserves_stop_propagation() {
        let e = Event::new(EventType::Click, 3).with_stop_propagation(true);
        assert!(e.clone().is_stopped(), "Clone 丢失 stop_propagation");
        assert!(e.with_value_cloned().is_stopped(), "with_value_cloned 丢失 stop_propagation");
    }
}
