#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derive_port_is_stable_and_in_range() {
        let a = derive_port("com.example.myapp");
        let b = derive_port("com.example.myapp");
        assert_eq!(a, b, "同 app_id 端口须稳定一致");
        assert!((PORT_BASE..PORT_BASE + PORT_SPAN as u16).contains(&a));
        // 不同 id 大概率不同端口（不强制，仅 sanity：至少落在同一区间）
        assert!((PORT_BASE..PORT_BASE + PORT_SPAN as u16).contains(&derive_port("other.app")));
    }

    /// 判据 4 的自愈链：持锁期间端口不可再绑，drop（模拟进程退出）后 OS 回收、可再 bind。
    #[test]
    fn port_self_heals_after_listener_drop() {
        let l = TcpListener::bind(loopback(0)).expect("bind free ephemeral port");
        let port = l.local_addr().expect("local addr").port();
        assert!(TcpListener::bind(loopback(port)).is_err(), "首实例持锁期间端口应不可再绑");
        drop(l);
        assert!(TcpListener::bind(loopback(port)).is_ok(), "drop 首实例后端口应可再 bind（无残留锁、自愈）");
    }

    /// `try_acquire` 的占用判定：派生端口被他进程占住 ⇒ 同 id 判为 [`AcquireOutcome::Secondary`]（并尽力转发）。
    #[test]
    fn try_acquire_detects_occupied_as_secondary() {
        if !SUPPORTED {
            return;
        }
        let app_id = "huiyu-gui-test-occupied";
        let port = derive_port(app_id);
        // 先占住派生端口（模拟已有首实例）；若该端口恰被系统占用则跳过，避免 flaky。
        let Ok(blocker) = TcpListener::bind(loopback(port)) else { return };
        let out = try_acquire(app_id, &["z".to_string()]);
        assert!(matches!(out, AcquireOutcome::Secondary), "派生端口被占时应判次实例");
        drop(blocker);
    }

    /// `try_acquire` 的空闲路径：派生端口空闲 ⇒ [`AcquireOutcome::Primary`] 并持 listener（用后立即释放）。
    #[test]
    fn try_acquire_returns_primary_on_free_port() {
        if !SUPPORTED {
            return;
        }
        let app_id = "huiyu-gui-test-free-primary";
        let port = derive_port(app_id);
        // 预探该派生端口是否空闲；被占则跳过（避免与真实首实例/系统端口撞车致 flaky）。
        let Ok(probe) = TcpListener::bind(loopback(port)) else { return };
        drop(probe);
        match try_acquire(app_id, &[]) {
            AcquireOutcome::Primary(l) => {
                assert_eq!(l.local_addr().unwrap().port(), port, "Primary listener 应绑到派生端口");
                drop(l);
            }
            AcquireOutcome::Secondary => panic!("空闲端口不应判为次实例"),
            AcquireOutcome::Unavailable => panic!("桌面 SUPPORTED 下空闲端口不应 Unavailable"),
        }
    }

    /// `forward_argv` + `handle_conn` 的长度前缀分帧：次实例写、首实例按序无损读回原 argv（含中文 / 空格 / `=`）。
    #[test]
    fn forward_and_handle_conn_roundtrip_argv() {
        if !SUPPORTED {
            return;
        }
        let l = TcpListener::bind(loopback(0)).unwrap();
        let port = l.local_addr().unwrap().port();
        let accept = std::thread::spawn(move || {
            let s = l.incoming().next().expect("one connection").expect("accept");
            handle_conn(s)
        });
        let argv = vec!["打开".to_string(), "文件 名.txt".to_string(), "--flag=1".to_string()];
        forward_argv(port, &argv).expect("forward");
        let got = accept.join().expect("accept thread join");
        assert_eq!(got, argv, "长度前缀分帧应无损读回原 argv");
        // 观测位应同步记下同一份 argv（供应用轮询）。
        assert_eq!(last_secondary_args(), argv, "handle_conn 应写入进程级观测位");
    }
}
