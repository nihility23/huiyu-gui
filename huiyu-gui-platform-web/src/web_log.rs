//! tracing → 浏览器 console 的桥（M72·G6）。
//!
//! 存在的唯一理由：core 的告警（`callback.slow` / **`callback.stall_scale`**）全部走
//! `tracing::error!`/`warn!`，而 wasm 入口此前只装了 `console_error_panic_hook`、**没有任何
//! subscriber** ⇒ 在 Web 上那些 macro 是空操作，浏览器控制台一条都看不到。后果是：同一个
//! 3s 同步忙等，桌面/Android 有点名、Web 却完全静默（M72 门禁腿 D 实测 count=0）。
//!
//! 位置选择：core 按设计零 `web_sys` 依赖（见 `huiyu-gui-core/src/platform.rs` 的能力槽清单，
//! 其中也没有「日志」槽），故桥必须落在平台成员里——这里。
//!
//! 级别：默认 `WARN`（施工/门禁关心的就是这条线）；页面 URL 上带 `?hygui-log=debug|info|warn|
//! error|off` 可临时放开到全量诊断输出（与 `handler.rs` 按 URL 参数覆盖启动视图同一套做法）。
//!
//! 注意：`set_global_default` 只能成功一次。宿主若已自行装配 subscriber，本桥静默让位，
//! 并在 console 留一条 warn 说明（不 panic，不覆盖别人的装配）。

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};
use wasm_bindgen::JsValue;

/// URL 查询参数名：`?hygui-log=info`。
const QUERY_KEY: &str = "hygui-log";

static INSTALLED: AtomicBool = AtomicBool::new(false);

/// 安装 console 桥（幂等；`start()` 最早处调用，早于任何泵/回调产生事件）。
pub fn install() {
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }
    let max = query_level().unwrap_or(LevelFilter::WARN);
    if let Err(e) = tracing::subscriber::set_global_default(ConsoleSubscriber { max }) {
        // 已有全局 subscriber（宿主自装配）：让位，把这个事实说清楚。
        web_sys::console::warn_1(&JsValue::from_str(&format!(
            "[huiyu-gui] 已存在 tracing 全局 subscriber，console 桥未安装（{e}）"
        )));
    }
}

/// 从 `location.search` 读级别；缺省返回 None（调用侧落 WARN）。
fn query_level() -> Option<LevelFilter> {
    let search = web_sys::window()?.location().search().ok()?;
    let idx = search.find(QUERY_KEY)?;
    let rest = &search[idx + QUERY_KEY.len()..];
    // 容忍 `hygui-log=info` 与 `hygui-log=%09info` 这类写法：去掉前导 `=`（若 URL 里有）。
    let val = rest.trim_start_matches('=').split('&').next()?.to_ascii_lowercase();
    match val.as_str() {
        "trace" => Some(LevelFilter::TRACE),
        "debug" => Some(LevelFilter::DEBUG),
        "info" => Some(LevelFilter::INFO),
        "warn" => Some(LevelFilter::WARN),
        "error" => Some(LevelFilter::ERROR),
        "off" => Some(LevelFilter::OFF),
        _ => None,
    }
}

/// 最小 subscriber：不打 span、不做字段过滤，只把每条 event 原样转进 console。
struct ConsoleSubscriber {
    max: LevelFilter,
}

impl Subscriber for ConsoleSubscriber {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        self.max >= *metadata.level()
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        // 桥不做 span 树：所有 span 共用一个 id，只为满足 trait。
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        if !self.enabled(event.metadata()) {
            return;
        }
        let mut visitor = MessageVisitor::default();
        event.record(&mut visitor);

        let level = *event.metadata().level();
        // 级别前缀用 ASCII：控制台/日志探针都按文本匹配，中文在 BOM 推断里容易出岔子。
        let mut line = format!("[{}] {}", level_name(level), event.metadata().target());
        if !visitor.message.is_empty() {
            line.push_str(": ");
            line.push_str(&visitor.message);
        }
        if !visitor.fields.is_empty() {
            line.push(' ');
            line.push_str(&visitor.fields);
        }

        let js = JsValue::from_str(&line);
        match level {
            Level::ERROR => web_sys::console::error_1(&js),
            Level::WARN => web_sys::console::warn_1(&js),
            Level::INFO => web_sys::console::log_1(&js),
            // TRACE / DEBUG 都落 debug 通道（headless 下由 CDP 一并收）。
            _ => web_sys::console::debug_1(&js),
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::ERROR => "ERROR",
        Level::WARN => "WARN",
        Level::INFO => "INFO",
        Level::DEBUG => "DEBUG",
        Level::TRACE => "TRACE",
    }
}

/// 收集 `message` 字段（其余字段按 `k=v` 追加），使 `callback.stall_scale: handler=..` 这类
/// 结构化行在 console 里仍然是可 grep 的一行文本。
#[derive(Default)]
struct MessageVisitor {
    message: String,
    fields: String,
}

impl Visit for MessageVisitor {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            // `format_args!` 的 Debug 实现直接吐内容（不带引号），与 fmt 层表现一致。
            self.message = format!("{value:?}");
        } else {
            if !self.fields.is_empty() {
                self.fields.push(' ');
            }
            self.fields.push_str(&format!("{}={value:?}", field.name()));
        }
    }
}
