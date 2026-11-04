//! 开发用只读静态服务器（`cargo hygui run web` / `debug web` 内置）。
//!
//! 为什么自带：Web 产物（wasm + glue js + 外置字体 + 播放器库）必须经 HTTP 提供——
//! `file://` 下 `fetch` 与 `WebAssembly.instantiateStreaming` 会被 CORS 拦死；而
//! `python -m http.server` 之类又依赖宿主环境，且常把 `.wasm` 的 MIME 给成
//! `application/octet-stream`（`instantiateStreaming` 直接失败）。这里用 std 实现一个最小
//! 可用服务器，使「一条命令在浏览器里跑起来」不依赖任何外部工具。
//!
//! 取舍：
//! - 只处理 `GET` / `HEAD`，只绑定回环地址（127.0.0.1），不对外暴露；
//! - 路径做百分号解码 + `..` / 盘符段拦截，禁止越出产物根；
//! - `Cache-Control: no-store`：开发期避免浏览器缓存旧 wasm（本项目踩过的坑），改代码即生效；
//! - 若存在 `.br` / `.gz` 旁挂（release 由 node 预压缩产出）且客户端声明支持，直接回压好的字节；
//! - 固定大小线程池共享监听 socket：静态文件场景足够，不引第三方运行时。
//! - 不留存连接（`Connection: close`）：实现简单，开发期请求量级无需 keep-alive。

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

/// 阻塞式地把 `root` 作为站点根提供出去，直到进程被 Ctrl+C 结束。
pub fn serve(root: &Path, port: u16, open_browser: bool) -> Result<(), String> {
    // 统一成绝对路径：解析请求时只做字符串拼接，后续 `is_file` 都落在这棵树上。
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| {
        format!(
            "内置服务器无法监听 127.0.0.1:{port}（{e}）；端口被占用时用 --port 换一个（例: --port 8081）"
        )
    })?;
    let actual = listener
        .local_addr()
        .map_err(|e| format!("读取监听地址失败: {e}"))?
        .port();
    let url = format!("http://127.0.0.1:{actual}/");
    println!("   serve 根: {}", root.display());
    println!("   URL: {url}（Ctrl+C 停止；Cache-Control: no-store，改动即时生效）");
    if open_browser {
        open_url(&url);
    }
    serve_forever(listener, root)
}

/// 在**已绑定**的监听上起 worker 并阻塞（拆出来便于单测用 `port 0` 拿随机端口后直接验证真实 HTTP 响应）。
fn serve_forever(listener: TcpListener, root: PathBuf) -> Result<(), String> {
    let root = Arc::new(root);
    let listener = Arc::new(listener);
    // worker 数取 CPU 并行度（上限 8）：浏览器并发拉 js/wasm/字体/播放器库，单线程会排队。
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(2, 8);
    for _ in 0..workers {
        let l = Arc::clone(&listener);
        let r = Arc::clone(&root);
        std::thread::spawn(move || loop {
            match l.accept() {
                Ok((stream, _)) => {
                    let _ = handle(stream, &r);
                }
                // accept 失败（如瞬时 fd 耗尽）：退避后继续，不结束整个服务器。
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        });
    }
    // 主线程只负责活着：worker 常驻，退出靠 Ctrl+C（终端默认信号，退出码 130）。
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}

/// 处理单个连接：解析请求行 + 头（不读 body，本服务器只接受无体请求），回一份响应。
fn handle(stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let mut stream = stream;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(());
    }
    let mut accept_encoding = String::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        let lower = h.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("accept-encoding:") {
            accept_encoding = v.trim().to_string();
        }
    }

    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_ascii_uppercase();
    let target = parts.next().unwrap_or("/").to_string();
    let head_only = method == "HEAD";
    if method != "GET" && !head_only {
        return respond(
            &mut stream,
            405,
            "text/plain; charset=utf-8",
            b"405 Method Not Allowed (only GET/HEAD)\n",
            false,
            None,
        );
    }

    let Some(path) = resolve_path(root, &target) else {
        println!("   {} {} -> 404", method, target);
        return respond(
            &mut stream,
            404,
            "text/plain; charset=utf-8",
            format!("404 Not Found: {target}\n").as_bytes(),
            head_only,
            None,
        );
    };
    let mut body_path = path.clone();
    let mut encoding = None;
    if let Some((enc, pre)) = pick_precompressed(&path, &accept_encoding) {
        encoding = Some(enc);
        body_path = pre;
    }
    let Ok(body) = fs::read(&body_path) else {
        println!("   {} {} -> 500（读取失败）", method, target);
        return respond(
            &mut stream,
            500,
            "text/plain; charset=utf-8",
            b"500 Internal Server Error\n",
            head_only,
            None,
        );
    };
    let ctype = mime_of(&path);
    println!(
        "   {} {} -> 200 {} {}{}",
        method,
        target,
        ctype.split(';').next().unwrap_or(ctype),
        size(body.len() as u64),
        encoding.map(|e| format!(" [{e}]")).unwrap_or_default()
    );
    respond(&mut stream, 200, ctype, &body, head_only, encoding)
}

/// 把请求目标解析成站点根下的真实文件；目录回退 `index.html`。
/// 返回 `None` 时统一按 404 回（越界/解码失败不区分，避免探测站点结构）。
fn resolve_path(root: &Path, target: &str) -> Option<PathBuf> {
    let raw = target.split(['?', '#']).next().unwrap_or("/");
    let decoded = percent_decode(raw)?;
    let mut out = root.to_path_buf();
    for seg in decoded.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        // `..` 越界、反斜杠（Windows 分隔符）、含冒号（盘符/ADS）一律拒绝。
        if seg == ".." || seg.contains('\\') || seg.contains(':') {
            return None;
        }
        out.push(seg);
    }
    if out.is_dir() {
        out = out.join("index.html");
    }
    if out.is_file() {
        Some(out)
    } else {
        None
    }
}

/// 百分号解码（URL 里的中文文件名要还原成 UTF-8 字节才能落盘查找）。
fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return None;
            }
            let hi = (b[i + 1] as char).to_digit(16)?;
            let lo = (b[i + 2] as char).to_digit(16)?;
            out.push((hi * 16 + lo) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// 预压缩旁挂：`Accept-Encoding` 命中且同名 `.br` / `.gz` 存在时回压好的字节（brotli 优先）。
fn pick_precompressed(path: &Path, accept: &str) -> Option<(&'static str, PathBuf)> {
    if accept.contains("br") {
        let p = with_suffix(path, "br");
        if p.is_file() {
            return Some(("br", p));
        }
    }
    if accept.contains("gzip") {
        let p = with_suffix(path, "gz");
        if p.is_file() {
            return Some(("gzip", p));
        }
    }
    None
}

fn with_suffix(p: &Path, ext: &str) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

/// 扩展名 → Content-Type。`.wasm` 必须是 `application/wasm`，否则
/// `WebAssembly.instantiateStreaming` 会拒绝加载（这是自建服务器最常见的坑）。
fn mime_of(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") | Some("map") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("ttc") | Some("otc") => "font/collection",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("mp4") => "video/mp4",
        Some("m3u8") => "application/vnd.apple.mpegurl",
        Some("ts") => "video/mp2t",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn respond(
    stream: &mut TcpStream,
    status: u16,
    ctype: &str,
    body: &[u8],
    head_only: bool,
    encoding: Option<&str>,
) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n",
        reason(status),
        body.len()
    );
    if let Some(enc) = encoding {
        head.push_str(&format!("Content-Encoding: {enc}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    }
}

fn size(n: u64) -> String {
    const K: f64 = 1024.0;
    let x = n as f64;
    if x < K {
        format!("{n} B")
    } else if x < K * K {
        format!("{:.1} KB", x / K)
    } else {
        format!("{:.1} MB", x / (K * K))
    }
}

/// 尽力打开默认浏览器；失败只提示（无桌面环境 / CI 里也得能继续跑服务器）。
fn open_url(url: &str) {
    #[cfg(windows)]
    let spawned = Command::new("cmd").args(["/C", "start", ""]).arg(url).status();
    #[cfg(target_os = "macos")]
    let spawned = Command::new("open").arg(url).status();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawned = Command::new("xdg-open").arg(url).status();
    match spawned {
        Ok(_) => println!("   已在默认浏览器打开 {url}"),
        Err(_) => println!("   提示: 未能自动打开浏览器，请手动访问 {url}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn served_over_http_returns_wasm_mime_and_blocks_traversal() {
        // 真跑一次 HTTP：MIME / no-store / 防穿越 / HEAD / 旁挂压缩这类行为只有过 socket 才能确认。
        let root = std::env::temp_dir().join(format!("hygui-serve-http-{}", std::process::id()));
        fs::create_dir_all(root.join("assets")).unwrap();
        fs::write(root.join("index.html"), b"<html>ok</html>").unwrap();
        fs::write(root.join("assets/app.wasm"), b"\0asm").unwrap();
        fs::write(root.join("assets/app.js"), b"var a=1;").unwrap();
        fs::write(root.join("assets/app.js.br"), b"br-bytes").unwrap();

        // 端口 0：由系统分配，避免与开发机上的 8080 撞车。
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let dir = root.clone();
        // 服务器常驻，测试进程结束后自然消失（daemon 线程，不需要 join）。
        std::thread::spawn(move || {
            let _ = serve_forever(listener, dir);
        });

        let wasm = http(port, "GET /assets/app.wasm HTTP/1.1", &[]);
        assert!(wasm.starts_with("HTTP/1.1 200 OK"), "{wasm}");
        assert!(wasm.contains("Content-Type: application/wasm"), "{wasm}");
        assert!(wasm.contains("Cache-Control: no-store"), "{wasm}");
        assert!(wasm.ends_with("\0asm"));

        // 目录 → index.html
        let index = http(port, "GET / HTTP/1.1", &[]);
        assert!(index.contains("200 OK") && index.contains("text/html"), "{index}");

        // 旁挂预压缩：声明 br 时回压好的字节并带 Content-Encoding
        let br = http(port, "GET /assets/app.js HTTP/1.1", &["Accept-Encoding: br, gzip"]);
        assert!(br.contains("Content-Encoding: br"), "{br}");
        assert!(br.ends_with("br-bytes"));

        // HEAD 只回头不回体
        let head = http(port, "HEAD /assets/app.wasm HTTP/1.1", &[]);
        assert!(head.starts_with("HTTP/1.1 200 OK") && !head.ends_with("\0asm"), "{head}");

        // 越界与不支持的方法
        assert!(http(port, "GET /../Cargo.toml HTTP/1.1", &[]).contains("404 Not Found"));
        assert!(http(port, "POST /assets/app.js HTTP/1.1", &[]).contains("405"));

        fs::remove_dir_all(&root).ok();
    }

    /// 发一条极简 HTTP/1.1 请求，返回「状态行 + 头 + 体」的原文（`Connection: close` 故可读到 EOF）。
    fn http(port: u16, request_line: &str, extra_headers: &[&str]) -> String {
        use std::io::Read;
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut req = format!("{request_line}\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
        for h in extra_headers {
            req.push_str(h);
            req.push_str("\r\n");
        }
        req.push_str("\r\n");
        s.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).unwrap();
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn percent_decode_handles_utf8_and_bad_input() {
        assert_eq!(percent_decode("/a%20b").as_deref(), Some("/a b"));
        // 中文文件名：UTF-8 三字节序列
        assert_eq!(percent_decode("%E5%9B%BE.png").as_deref(), Some("图.png"));
        assert_eq!(percent_decode("/%zz"), None);
        assert_eq!(percent_decode("/%4"), None);
    }

    #[test]
    fn resolve_path_blocks_traversal() {
        let root = std::env::temp_dir().join(format!("hygui-serve-{}", std::process::id()));
        fs::create_dir_all(root.join("assets")).unwrap();
        fs::write(root.join("index.html"), b"hi").unwrap();
        fs::write(root.join("assets/a.js"), b"js").unwrap();

        assert!(resolve_path(&root, "/").is_some());
        assert!(resolve_path(&root, "/index.html?x=1").is_some());
        assert!(resolve_path(&root, "/assets/a.js").is_some());
        // 目录 → index.html；不存在 → None
        assert!(resolve_path(&root, "/assets").is_none());
        assert!(resolve_path(&root, "/../index.html").is_none());
        assert!(resolve_path(&root, "/%2e%2e/index.html").is_none());
        assert!(resolve_path(&root, "/C:/x").is_none());
        assert!(resolve_path(&root, "/assets\\a.js").is_none());

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn wasm_gets_application_wasm_mime() {
        assert_eq!(mime_of(Path::new("a/b.wasm")), "application/wasm");
        assert_eq!(mime_of(Path::new("x.ttc")), "font/collection");
        assert_eq!(mime_of(Path::new("noext")), "application/octet-stream");
    }

    #[test]
    fn precompressed_sidecar_wins_by_accept_encoding() {
        let root = std::env::temp_dir().join(format!("hygui-serve-br-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let f = root.join("app.js");
        fs::write(&f, b"raw").unwrap();
        fs::write(root.join("app.js.br"), b"br").unwrap();
        fs::write(root.join("app.js.gz"), b"gz").unwrap();

        assert_eq!(pick_precompressed(&f, "gzip, deflate").map(|(e, _)| e), Some("gzip"));
        assert_eq!(pick_precompressed(&f, "br, gzip").map(|(e, _)| e), Some("br"));
        assert_eq!(pick_precompressed(&f, "").map(|(e, _)| e), None);

        fs::remove_dir_all(&root).ok();
    }
}
