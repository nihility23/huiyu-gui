#[cfg(test)]
mod tests {
    use super::*;

    /// C2：同一 TTL 内连续读只发生一次枚举。
    ///
    /// 只验证能力槽路径（原生内建路径在测试机上也会枚举，同样受缓存约束，
    /// 但计数断言与机器上是否有网卡无关）。
    #[test]
    fn snapshot_is_cached_within_ttl() {
        Network::__reset_snapshot_cache();
        let _ = Network::snapshot();
        let after_first = Network::__enumeration_count();
        for _ in 0..5 {
            let _ = Network::snapshot();
        }
        assert_eq!(
            Network::__enumeration_count(),
            after_first,
            "TTL 内不应重复枚举"
        );
        Network::refresh();
        assert_eq!(
            Network::__enumeration_count(),
            after_first + 1,
            "refresh 必须强制重算"
        );
    }

    /// D1：本机回环端口探测应命中（100ms 量级），关闭端口应返回 None。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn tcp_ping_reports_open_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let rtt = Network::tcp_ping("127.0.0.1", port, 500);
        assert!(rtt.is_some(), "本地监听端口应探测成功");
        // 取一个刚释放的端口，探测应失败
        drop(listener);
        assert!(Network::tcp_ping("127.0.0.1", port, 200).is_none());
    }

    /// D1：本地域名解析（localhost 一定存在）。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn dns_lookup_localhost() {
        let ips = Network::dns_lookup("localhost");
        assert!(!ips.is_empty(), "localhost 应能解析出至少一个地址");
    }
}
