//! 极简 HTTP/1.1 GET 客户端（纯 Rust，**明文 http，无 TLS**，零外部依赖）。
//!
//! 专为 HLS 点播的「取播放列表 + 逐段取分片」而写：直接走 `std::net::TcpStream`，
//! 不引 ureq/rustls——它们的默认加密后端（ring/aws-lc）含 C，违背本项目「纯 Rust 严禁 C 库」铁律；
//! 而 HLS 一期只支持 `http://`，无需 TLS，故手写足矣。
//!
//! 能力边界（够用即可）：
//! - 仅 `GET`、仅 `http://`（非 http scheme 直接 `Err`）。
//! - 请求强制 `Connection: close`，响应读到对端关闭为止（简单可靠）；同时兼容 `Content-Length`
//!   与 `Transfer-Encoding: chunked` 两种响应体。
//! - 自动跟随 `3xx` 的 `Location`（相对/绝对皆可解析），最多 3 跳。
//! - 连接/读/写均设超时，防远端挂死拖垮工作线程。

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

type R<T> = Result<T, String>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const IO_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REDIRECTS: usize = 3;

/// 解析后的 http URL（仅 http）。
struct HttpUrl {
    host: String,
    port: u16,
    /// 以 `/` 开头的请求路径（含 query）。
    path: String,
}

/// 解析 `http://host[:port]/path?query`。非 http scheme 或无 host 返回 `Err`。
fn parse_http_url(url: &str) -> R<HttpUrl> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("仅支持 http:// 明文取流，拒绝: {url}"))?;
    // host 段到第一个 '/'（或 '?'/'#'）为止；其后为 path。
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let hostport = &rest[..host_end];
    let path_part = if host_end < rest.len() { &rest[host_end..] } else { "/" };
    if hostport.is_empty() {
        return Err(format!("URL 无主机名: {url}"));
    }
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            (h.to_string(), p.parse::<u16>().map_err(|_| "端口非法")?)
        }
        _ => (hostport.to_string(), 80u16),
    };
    let path = if path_part.starts_with('?') || path_part.starts_with('#') {
        format!("/{path_part}")
    } else {
        path_part.to_string()
    };
    Ok(HttpUrl { host, port, path })
}

/// 取一个 `http://` URL 的响应体字节。失败返回 `Err`（上层诚实降级为播放错误）。
pub fn http_get(url: &str) -> R<Vec<u8>> {
    let mut cur = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let (status, location, body) = http_get_once(&cur)?;
        // 3xx 且有 Location → 解析（可能相对）后跟随。
        if (300..400).contains(&status) {
            let loc = location.ok_or_else(|| format!("HTTP {status} 无 Location 跳转"))?;
            cur = resolve_url(&cur, &loc);
            continue;
        }
        if !(200..300).contains(&status) {
            return Err(format!("HTTP 状态码非 2xx: {status}（{cur}）"));
        }
        return Ok(body);
    }
    Err("HTTP 重定向次数超过上限".to_string())
}

/// 单次 GET：返回 (状态码, Location 头(若有), 响应体)。
fn http_get_once(url: &str) -> R<(u16, Option<String>, Vec<u8>)> {
    let u = parse_http_url(url)?;
    let host = u.host.clone();
    let addrs = (u.host.as_str(), u.port)
        .to_socket_addrs()
        .map_err(|e| format!("DNS 解析失败 {host}: {e}"))?
        .next()
        .ok_or_else(|| format!("无法解析主机 {host}"))?;
    let mut stream = TcpStream::connect_timeout(&addrs, CONNECT_TIMEOUT)
        .map_err(|e| format!("连接 {host}:{} 失败: {e}", u.port))?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|e| e.to_string())?;

    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: huiyu-gui-hls/1.0\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        u.path, u.host
    );
    stream.write_all(req.as_bytes()).map_err(|e| format!("发送请求失败: {e}"))?;
    stream.flush().map_err(|e| e.to_string())?;

    // Connection: close → 读到对端关闭即为完整响应（含体）。
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).map_err(|e| format!("读取响应失败: {e}"))?;

    // 头部与体以 \r\n\r\n 分隔。
    let sep = find_sub(&raw, b"\r\n\r\n").ok_or("响应缺少头部/体分隔")?;
    let head = String::from_utf8_lossy(&raw[..sep]).to_string();
    let body_bytes = &raw[sep + 4..];

    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("空响应")?;
    let status = parse_status(status_line)?;

    let mut location: Option<String> = None;
    let mut chunked = false;
    for line in lines {
        let (k, v) = line.split_once(':').unwrap_or(("", ""));
        let v = v.trim();
        match k.trim().to_ascii_lowercase().as_str() {
            "location" => location = Some(v.to_string()),
            "transfer-encoding" => {
                if v.to_ascii_lowercase().contains("chunked") {
                    chunked = true;
                }
            }
            _ => {}
        }
    }

    let body = if chunked { dechunk(body_bytes)? } else { body_bytes.to_vec() };
    Ok((status, location, body))
}

/// 状态行 `HTTP/1.1 200 OK` → 200。
fn parse_status(line: &str) -> R<u16> {
    let mut parts = line.splitn(3, ' ');
    let _ = parts.next(); // HTTP/x.y
    let code = parts.next().ok_or("状态行缺少状态码")?;
    code.parse::<u16>().map_err(|_| format!("状态码非法: {line}"))
}

/// 解 chunked 传输编码的响应体。
fn dechunk(mut data: &[u8]) -> R<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        // 读一行十六进制块长度（可能带 `;ext`，忽略分号后内容）。
        let line_end = find_sub(data, b"\r\n").ok_or("chunked 长度行不完整")?;
        let line = String::from_utf8_lossy(&data[..line_end]);
        let hex = line.split(';').next().unwrap_or("").trim();
        let len = usize::from_str_radix(hex, 16).map_err(|_| format!("chunk 长度非法: {hex}"))?;
        if len == 0 {
            return Ok(out); // 终止块
        }
        let start = line_end + 2;
        let end = start + len;
        if end > data.len() {
            return Err("chunked 数据块越界".to_string());
        }
        out.extend_from_slice(&data[start..end]);
        // 跳过块尾 \r\n
        data = &data[(end + 2).min(data.len())..];
    }
}

/// 在 `hay` 中查找 `needle` 首次出现的起始下标。
fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// 以 `base` 为参照解析 `rel`，返回绝对 `http://` URL。
/// 覆盖三种形态：绝对 URL（原样）、根绝对（`/x`→scheme://host[:port]/x）、相对（拼接到 base 目录）。
pub fn resolve_url(base: &str, rel: &str) -> String {
    let rel = rel.trim();
    if rel.is_empty() {
        return base.to_string();
    }
    if rel.contains("://") {
        return rel.to_string(); // 已是绝对 URL
    }
    // 取 base 的 authority（scheme://host[:port]）。
    let after_scheme = base.strip_prefix("http://").unwrap_or(base);
    let auth_end = after_scheme.find(['/', '?', '#']).unwrap_or(after_scheme.len());
    let authority = &after_scheme[..auth_end];
    if let Some(p) = rel.strip_prefix('/') {
        return format!("http://{authority}/{p}");
    }
    // 相对：拼到 base 的「目录」（丢弃末段与 query/fragment）。
    let base_path = &after_scheme[auth_end..];
    let base_path = base_path.split(['?', '#']).next().unwrap_or(base_path);
    let dir = match base_path.rfind('/') {
        Some(i) => &base_path[..=i],
        None => "/",
    };
    // 去掉可能的 "./" 前缀。
    let rel = rel.strip_prefix("./").unwrap_or(rel);
    format!("http://{authority}{dir}{rel}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_url_basic() {
        let u = parse_http_url("http://example.com/a/b.m3u8").unwrap();
        assert_eq!(u.host, "example.com");
        assert_eq!(u.port, 80);
        assert_eq!(u.path, "/a/b.m3u8");

        let u = parse_http_url("http://1.2.3.4:8080/x?y=1").unwrap();
        assert_eq!(u.host, "1.2.3.4");
        assert_eq!(u.port, 8080);
        assert_eq!(u.path, "/x?y=1");
    }

    #[test]
    fn parse_url_rejects_https() {
        assert!(parse_http_url("https://example.com/x").is_err());
    }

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
}
