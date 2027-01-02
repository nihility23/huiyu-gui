#[cfg(test)]
mod tests {
    use super::*;

    /// **A3 门禁**：`stream` 属性必须经 `set_attr` 双入口生效（DSL 静态臂与运行期绑定同源）。
    /// 未声明时默认 false（opt-in，避免默认后端每帧尝试挂层的噪声与双份显示风险）。
    #[test]
    fn stream_attr_is_opt_in_and_reversible() {
        let mut v = Video::new(0.0, 0.0, 320.0, 180.0);
        assert!(!v.stream_wanted, "默认不得请求流层（零回归）");
        v.set_attr("stream", "true");
        assert!(v.stream_wanted, "set_attr('stream', true) 必须置位意图");
        v.set_attr("stream", "false");
        assert!(!v.stream_wanted, "set_attr('stream', false) 必须撤销意图");
    }
}
