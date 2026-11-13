//! 单实例（single instance）· 桌面专属（M36·N4）
//!
//! 保证「同一 `app_id` 只有一个实例在跑」：次实例启动不新开窗口，而是把自身命令行 argv
//! **转发给首实例**后退出。机制是**按 `app_id` 派生一个 loopback TCP 端口并 `TcpListener::bind`**
//! ——纯 `std::net`、**天然自愈**：进程崩溃 / 异常退出后端口由 OS 回收，无残留锁文件问题
//! （满足判据 4「二次启动不新窗、argv 转给首实例」）。
//!
//! ## 流程
//! - [`acquire_or_forward`]（桌面入口在 `Application::new()` 前调）：
//!   - 绑定成功 ⇒ 本进程是**首实例**，返回 `true`（继续启动）；listener 存入进程级守卫、待 proxy 就绪后 [`start_server`] 起 accept 线程；
//!   - 端口已被占 ⇒ 本进程是**次实例**，[`forward_argv`] 连回首实例把 argv 写过去、返回 `false`（调用方随即 `process::exit(0)`）；
//! - **首实例侧** accept 线程读到次实例 argv 后：记入进程级观测位 [`last_secondary_args`]，并经 `event_loop_proxy`
//!   投递 [`UserEvent::SecondaryArgs`] 回主线程（desktop handler 据此尽力显窗）。
//!
//! ## 跨平台口径（写死）
//! Web/Android/iOS **不适用**：`SUPPORTED=false`，[`acquire_or_forward`] 恒返回 `true`（视作普通单实例继续、
//! 不阻断启动）、[`start_server`] / [`forward_argv`] 为 no-op。系统级**前台置前**（把已存在窗口抢到最前）
//! 需平台焦点 API、与「零 C-FFI」铁律冲突 ⇒ 本轮只做 argv 转发 + 首实例侧 `set_minimized(false)`/`set_visible(true)` 的
//! **尽力显窗**，真正的 OS 前台焦点登记为降级不做（见 app-args / Roadmap 偏差登记 4）。

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Mutex, OnceLock};

use crate::app::app::{Application, UserEvent};

/// 是否具备单实例能力（仅桌面 `true`）。非桌面早退、不触碰 `std::net`（wasm 上其运行时返回 unsupported）。
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android"), not(target_os = "ios")))]
const SUPPORTED: bool = true;
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
const SUPPORTED: bool = false;

/// loopback 端口派生区间（避开 well-known 与常见开发端口段）。
const PORT_BASE: u16 = 21780;
const PORT_SPAN: u32 = 4096;

/// 由 `app_id` 稳定派生 loopback 端口（FNV-1a 哈希取模到区间）。跨进程一致 ⇒ 同 id 命中同端口。
pub fn derive_port(app_id: &str) -> u16 {
    let mut h: u32 = 0x811c9dc5; // FNV-1a 32bit 初值
    for b in app_id.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    PORT_BASE + ((h % PORT_SPAN) as u16)
}

/// `app_id` 的 loopback 监听/连接地址。
fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

/// [`try_acquire`] 的结果。
#[derive(Debug)]
pub enum AcquireOutcome {
    /// 本进程抢到锁 ⇒ 首实例，持 listener。
    Primary(TcpListener),
    /// 端口已被首实例占用 ⇒ 本进程为次实例，argv 已尽力转发。
    Secondary,
    /// 既抢不到也判不了（非桌面 / 罕见绑定异常）⇒ 不阻断启动，按普通单实例继续、无跨实例转发。
    Unavailable,
}

/// 尽力把 `argv` 转发到 `port` 上的首实例（长度前缀分帧、二进制无损，容忍 argv 含任意字节）。
pub fn forward_argv(port: u16, argv: &[String]) -> io::Result<()> {
    let mut s = TcpStream::connect(loopback(port))?;
    for a in argv {
        let b = a.as_bytes();
        s.write_all(&(b.len() as u32).to_le_bytes())?;
        s.write_all(b)?;
    }
    s.flush()?;
    let _ = s.shutdown(std::net::Shutdown::Write); // 半关闭：让首实例读到 EOF 收束
    Ok(())
}

/// 纯尝试占用 `app_id` 派生端口：成功 ⇒ [`AcquireOutcome::Primary`]；`AddrInUse` ⇒ 转发 argv 后 [`AcquireOutcome::Secondary`]；
/// 非桌面 / 其它绑定错误 ⇒ [`AcquireOutcome::Unavailable`]（不转发、不阻断）。
pub fn try_acquire(app_id: &str, argv: &[String]) -> AcquireOutcome {
    if !SUPPORTED {
        return AcquireOutcome::Unavailable;
    }
    let port = derive_port(app_id);
    match TcpListener::bind(loopback(port)) {
        Ok(listener) => AcquireOutcome::Primary(listener),
        Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
            // 端口确被占用（多半是首实例）⇒ 尽力转发，无论转发成败都认定为次实例。
            let _ = forward_argv(port, argv);
            AcquireOutcome::Secondary
        }
        Err(_) => AcquireOutcome::Unavailable, // 权限/网络栈异常：保守放行，不阻断启动
    }
}

/// 首实例守卫：存 listener（供 [`start_server`] try_clone 出 accept 句柄）+ 派生端口。
/// 非首实例 / 未 [`acquire_or_forward`] ⇒ `None`。持有权在此 ⇒ 进程退出自动释放端口（自愈）。
static GUARD: OnceLock<Mutex<Option<TcpListener>>> = OnceLock::new();
/// 最近一次收到的次实例 argv（首实例侧观测位，供应用轮询 `on_new_args` 式消费）。
static LAST_ARGS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();

fn guard() -> &'static Mutex<Option<TcpListener>> {
    GUARD.get_or_init(|| Mutex::new(None))
}

fn last_args() -> &'static Mutex<Vec<String>> {
    LAST_ARGS.get_or_init(|| Mutex::new(Vec::new()))
}

/// 桌面入口在 `Application::new()` **之前**调用：绑定判定首/次实例。
///
/// - `true` ⇒ 首实例（或降级继续），listener 已入守卫，待 proxy 就绪后由平台层调 [`start_server`]；
/// - `false` ⇒ 次实例，argv 已转发，调用方应随即 `std::process::exit(0)`（不新开窗口）。
///
/// 次实例转发的 argv = `std::env::args().skip(1)`（跳过程序名）。非桌面恒 `true`（不适用）。
pub fn acquire_or_forward(app_id: &str) -> bool {
    if !SUPPORTED {
        return true;
    }
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match try_acquire(app_id, &argv) {
        AcquireOutcome::Primary(listener) => {
            *guard().lock().expect("single_instance guard lock poisoned") = Some(listener);
            true
        }
        AcquireOutcome::Secondary => false,
        AcquireOutcome::Unavailable => true,
    }
}

/// 首实例侧启动 accept 后台线程（由平台层在 `event_loop_proxy` 就绪后调用一次）。
///
/// 从守卫 `try_clone` 出一个 listener 句柄交线程长期 `incoming()`；守卫仍持原句柄，进程退出即释放端口。
/// 非首实例（守卫空）⇒ no-op。线程内每来一条次实例连接即 [`handle_conn`]：读回 argv、记观测位、投 [`UserEvent::SecondaryArgs`]。
pub fn start_server() {
    if !SUPPORTED {
        return;
    }
    let cloned = match guard().lock().expect("single_instance guard lock poisoned").as_ref() {
        Some(l) => l.try_clone().ok(),
        None => None, // 非首实例或未 acquire ⇒ 不监听
    };
    let Some(listener) = cloned else { return };
    let _ = std::thread::Builder::new()
        .name("huiyu-single-instance".to_string())
        .spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        // 读回 argv、记观测位（纯 IO，不触碰 Application）；随后经**安全** proxy 访问器
                        // 投回主线程触发尽力显窗。proxy 未就绪（无头 / 尚未 new）⇒ 仅记观测位、不 panic。
                        let args = handle_conn(stream);
                        if let Some(proxy) = Application::peek_event_loop_proxy() {
                            let _ = proxy.send_event(UserEvent::SecondaryArgs(args));
                        }
                    }
                    Err(_) => break, // listener 关闭 ⇒ 线程退出
                }
            }
        });
}

/// 处理一条次实例连接：按长度前缀读回 argv，记入 [`last_secondary_args`] 观测位并返回。
///
/// **纯 IO、不触碰 `Application`**（投事件由 [`start_server`] 的 accept 线程在运行期完成）——
/// 因此可被无头单测直接调用而不 panic。全程不 panic（读错即止），保证 accept 线程不因单个坏连接而终止。
fn handle_conn(mut stream: TcpStream) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let mut lenb = [0u8; 4];
    loop {
        match stream.read_exact(&mut lenb) {
            Ok(()) => {}
            // 对端已半关闭（正常收束）或中断：结束读取。
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(_) => break,
        }
        let len = u32::from_le_bytes(lenb) as usize;
        // 防御异常长度（单条上限 1 MiB）：越界视为坏流、放弃本连接。
        if len > 1 << 20 {
            break;
        }
        let mut buf = vec![0u8; len];
        if stream.read_exact(&mut buf).is_err() {
            break;
        }
        args.push(String::from_utf8_lossy(&buf).into_owned());
    }
    *last_args().lock().expect("single_instance last_args lock poisoned") = args.clone();
    args
}

/// 首实例最近一次收到的次实例 argv（观测位快照）。供应用侧 `on_new_args` 式轮询 / 无头测试断言。
pub fn last_secondary_args() -> Vec<String> {
    last_args().lock().expect("single_instance last_args lock poisoned").clone()
}

/// 无显式应用标识时的默认 `app_id`：取当前可执行文件名（`file_stem`）。跨进程稳定 ⇒ 同名 exe
/// 命中同一实例锁；取不到（极少数受限环境）时回退固定串。`app_main!` 桌面入口用它驱动
/// [`acquire_or_forward`]（一期不在宏参面强加 `app_id`，保持既有参数顺序不变）。
pub fn default_app_id() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "huiyu-app".to_string())
}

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
