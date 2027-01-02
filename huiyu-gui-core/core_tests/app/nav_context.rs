#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_then_get_is_non_consumptive() {
        set("t.get", "v");
        assert_eq!(get("t.get").as_deref(), Some("v"));
        // get 不清除，可重复读
        assert_eq!(get("t.get").as_deref(), Some("v"));
        remove("t.get");
        assert_eq!(get("t.get"), None);
    }

    #[test]
    fn take_is_consumptive() {
        set("t.take", "x");
        assert_eq!(take("t.take").as_deref(), Some("x"));
        // 取后即消费，二次取为空
        assert_eq!(take("t.take"), None);
    }

    #[test]
    fn missing_key_reads_none() {
        assert_eq!(get("t.absent"), None);
        assert_eq!(take("t.absent"), None);
        assert!(!remove("t.absent"));
    }

    #[test]
    fn overwrite_replaces_value() {
        set("t.over", "a");
        set("t.over", "b");
        assert_eq!(get("t.over").as_deref(), Some("b"));
        remove("t.over");
    }
}
