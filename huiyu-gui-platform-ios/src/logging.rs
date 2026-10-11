//! iOS 日志桥：tracing → NSLog（写入 iOS 统一日志系统，可被 Xcode Console / Console.app 捕获）。
//!
//! iOS 无 stderr 控制台：仅在调试器附加时 stdout 才可见，脱机运行的诊断日志会全部丢失。
//! 故安装一个手写 [`tracing::Subscriber`]（复用 core 已有的 `tracing` 依赖，**不引入
//! tracing-subscriber**），把每条事件格式化后经 FFI 调用 Foundation 的 `NSLog`，落进系统日志。
//!
//! `NSLog` 是 C 变参函数且 objc2 未导出，故本地 `extern "C"` 声明之；调用固定用格式串 `%@`
//! 把整行作为单个 Objective-C 对象参数传入，避免任何用户可控字符串被当作格式串（防格式串注入）。

use std::fmt::Write as _;
use tracing::field::{Field, Visit};
use tracing::span::Id as SpanId;
use tracing::{Event, Level, Metadata, Subscriber};

// NSLog 未在 objc2-foundation 导出，本地声明其 C 变参签名（`void NSLog(NSString *fmt, ...)`）。
unsafe extern "C" {
    fn NSLog(format: *const core::ffi::c_void, ...);
}

/// 把 tracing 事件桥接到 NSLog 的全局订阅者（无状态）。
struct NSLogSubscriber;

/// 收集一条事件的字段：`message` 字段作为正文，其余字段以 ` name=value` 追加。
struct LogVisitor {
    message: String,
}

impl Visit for LogVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            if self.message.is_empty() {
                let _ = write!(&mut self.message, "{:?}", value);
            }
        } else {
            let _ = write!(&mut self.message, " {}={:?}", field.name(), value);
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            if self.message.is_empty() {
                self.message.push_str(value);
            }
        } else {
            let _ = write!(&mut self.message, " {}={}", field.name(), value);
        }
    }
}

impl Subscriber for NSLogSubscriber {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    // 本桥接只关心事件日志，span 生命周期全部 no-op（iOS 侧无 span-based tracing 需求）。
    fn new_span(&self, _attrs: &tracing::span::Attributes<'_>) -> SpanId {
        // 返回常量 id：enter/exit/record 均为空实现，id 内容不被使用。
        SpanId::from_u64(1)
    }

    fn record(&self, _span: &SpanId, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &SpanId, _follows: &SpanId) {}

    fn event(&self, event: &Event<'_>) {
        let metadata = event.metadata();
        let mut visitor = LogVisitor { message: String::new() };
        event.record(&mut visitor);

        let level = match *metadata.level() {
            Level::TRACE => "TRACE",
            Level::DEBUG => "DEBUG",
            Level::INFO => "INFO",
            Level::WARN => "WARN",
            Level::ERROR => "ERROR",
        };
        let mut line = String::with_capacity(visitor.message.len() + metadata.target().len() + 16);
        let _ = write!(&mut line, "[{}] {}: {}", level, metadata.target(), visitor.message);
        write_nslog(&line);
    }

    fn enter(&self, _span: &SpanId) {}

    fn exit(&self, _span: &SpanId) {}
}

/// 经 FFI 写一行到 iOS 系统日志。
fn write_nslog(line: &str) {
    use objc2_foundation::NSString;
    let fmt = NSString::from_str("%@");
    let msg = NSString::from_str(line);
    // SAFETY: 传两个 Objective-C 对象裸指针——格式串 @"%@" 与参数 msg，匹配
    //   `void NSLog(NSString *fmt, ...)` 对 %@ 取一个对象参数的约定。二者均为本次调用栈内
    //   存活的 Retained，调用期内不被释放；fmt 为常量串，不受 line 内容影响（无格式串注入）。
    unsafe {
        NSLog(
            &*fmt as *const NSString as *const core::ffi::c_void,
            &*msg as *const NSString as *const core::ffi::c_void,
        );
    }
}

/// 安装 iOS 日志订阅者（幂等：已设全局默认时后续调用被忽略）。
pub fn init() {
    // iOS 仅主线程一处调用；若已有全局订阅者（重复 init）set_global_default 返回 Err，忽略即可。
    let _ = tracing::subscriber::set_global_default(NSLogSubscriber);
}
