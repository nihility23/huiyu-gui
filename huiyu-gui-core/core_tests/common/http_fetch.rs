#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_remote_url() {
        assert!(is_remote_url("http://127.0.0.1:18099/uploads/a.png"));
        assert!(is_remote_url("  https://cdn.example.com/x.jpg"));
        assert!(!is_remote_url("assets/image/a.png"));
        assert!(!is_remote_url("C:\\temp\\a.png"));
        assert!(!is_remote_url("picked://abc"));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn resolve_relative_and_absolute() {
        assert_eq!(
            resolve_url("http://h/p/index.m3u8", "seg1.ts"),
            "http://h/p/seg1.ts"
        );
        assert_eq!(resolve_url("http://h/p/index.m3u8", "/root.ts"), "http://h/root.ts");
        assert_eq!(
            resolve_url("http://h/p/index.m3u8", "http://h2/q.ts"),
            "http://h2/q.ts"
        );
        assert_eq!(
            resolve_url("http://h:8080/p/index.m3u8?a=b", "s.ts"),
            "http://h:8080/p/s.ts"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn parse_url_basic() {
        let u = net::parse_http_url("http://example.com/a/b.m3u8").unwrap();
        assert_eq!(u.host, "example.com");
        assert_eq!(u.port, 80);
        assert_eq!(u.path, "/a/b.m3u8");

        let u = net::parse_http_url("http://1.2.3.4:8080/x?y=1").unwrap();
        assert_eq!(u.host, "1.2.3.4");
        assert_eq!(u.port, 8080);
        assert_eq!(u.path, "/x?y=1");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn parse_url_rejects_https() {
        assert!(net::parse_http_url("https://example.com/x").is_err());
    }

    // ==================== 回环端到端（不依赖外网） ====================

    /// 起一个一次性回环 HTTP 服务：按请求内容前缀命中 `routes` 作答，答完即关连接。
    /// 返回监听端口（`port=0` 取临时端口，避免与并行用例撞口）。仅用于单测，不进生产代码。
    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_loopback_server(routes: Vec<(&str, Vec<u8>)>, connections: usize) -> u16 {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("回环端口 bind");
        let port = listener.local_addr().unwrap().port();
        let routes: Vec<(String, Vec<u8>)> =
            routes.into_iter().map(|(p, r)| (p.to_string(), r)).collect();
        std::thread::spawn(move || {
            for _ in 0..connections {
                let Ok((mut stream, _)) = listener.accept() else { return };
                let mut req = Vec::new();
                let mut buf = [0u8; 512];
                // 只发 GET、无请求体 ⇒ 读到头部结束（\r\n\r\n）即可作答。
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match stream.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => req.extend_from_slice(&buf[..n]),
                    }
                }
                let head = String::from_utf8_lossy(&req).to_string();
                let resp = routes
                    .iter()
                    .find(|(p, _)| head.contains(p.as_str()))
                    .map(|(_, r)| r.clone())
                    .unwrap_or_else(|| b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n".to_vec());
                let _ = stream.write_all(&resp);
                // 关闭连接 ⇒ 客户端 read_to_end 收到 EOF（本实现靠 Connection: close 定界）。
                drop(stream);
            }
        });
        port
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn ok_response(body: &[u8]) -> Vec<u8> {
        let mut v = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        v.extend_from_slice(body);
        v
    }

    /// `Transfer-Encoding: chunked` 响应体（逐块十六进制长度 + 终止零块）。
    #[cfg(not(target_arch = "wasm32"))]
    fn chunked_response(parts: &[&[u8]]) -> Vec<u8> {
        let mut v =
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_vec();
        for p in parts {
            v.extend_from_slice(format!("{:x}\r\n", p.len()).as_bytes());
            v.extend_from_slice(p);
            v.extend_from_slice(b"\r\n");
        }
        v.extend_from_slice(b"0\r\n\r\n");
        v
    }

    /// 定长响应体：整条链路（TCP → 状态行 → 头部/体分隔 → 字节）应原样取回。
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn http_get_reads_body_over_loopback() {
        let body: Vec<u8> = (0..300u16).map(|i| i as u8).collect();
        let port = spawn_loopback_server(vec![("/a.png", ok_response(&body))], 1);
        let got = http_get(&format!("http://127.0.0.1:{port}/a.png")).expect("回环 GET 应成功");
        assert_eq!(got, body, "响应体应逐字节等于服务端给出的内容");
    }

    /// chunked 传输编码要拼回原字节（远端服务器常见形态，漏解会带进长度行垃圾）。
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn http_get_dechunks_body() {
        let body = vec![9u8; 1000];
        let (head, tail) = body.split_at(777);
        let port = spawn_loopback_server(vec![("/c.bin", chunked_response(&[head, tail]))], 1);
        let got = http_get(&format!("http://127.0.0.1:{port}/c.bin")).expect("chunked GET 应成功");
        assert_eq!(got, body, "两块 chunk 应拼回原长度且不含十六进制长度行");
    }

    /// 3xx + 相对 `Location`：按 base 目录解析后跟随（`resolve_url` 的运行期验证）。
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn http_get_follows_relative_redirect() {
        let body = vec![1u8, 2, 3, 4];
        let port = spawn_loopback_server(
            vec![
                ("/a.png", b"HTTP/1.1 302 Found\r\nLocation: b.png\r\nConnection: close\r\n\r\n".to_vec()),
                ("/b.png", ok_response(&body)),
            ],
            2,
        );
        let got = http_get(&format!("http://127.0.0.1:{port}/a.png")).expect("重定向应被跟随");
        assert_eq!(got, body, "应取到 Location 指向的那份体");
    }

    /// 非 2xx 必须诚实报错（上层据此降级为加载失败，不能把错误页当图片字节去解）。
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn http_get_reports_error_status() {
        let port = spawn_loopback_server(vec![], 1);
        let err = http_get(&format!("http://127.0.0.1:{port}/missing.png")).unwrap_err();
        assert!(err.contains("404"), "应带上状态码便于定位，实测: {err}");
    }
}
