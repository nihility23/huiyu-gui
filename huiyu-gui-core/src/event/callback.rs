//! 回调处理模块
//! 提供 UI 事件回调的处理 trait，用于处理来自 UI 组件的事件回调

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use once_cell::sync::Lazy;

use crate::event::Event;
use crate::ui::view::View;

/// UI 事件回调处理器 trait
/// 用于处理来自 UI 事件系统的回调
/// `#[view_impl]` 宏会基于 `#[callback]` 方法注解自动生成实现
///
/// wasm 下用 `?Send`：Web 端回调可 await web-sys 的 !Send future（剪贴板/文件
/// 选择 Promise），单线程世界无需 Send；调用链（tokio_with_wasm LocalSet）不要求。
/// 原生目标保持 `Send` box（多线程 Runtime spawn 需要）。
#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[allow(clippy::double_must_use)] // async_trait 展开自带 #[must_use]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
pub trait CallbackHandler: Send {
    /// 处理回调事件
    /// 
    /// # 参数
    /// - `handler_name`: 回调处理器的名称
    /// - `event`: 触发的事件对象
    async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
        // 视图未声明任何 `#[callback]` 方法时走本默认实现：同样是「路由命中了名字、却没人处理」。
        // 门控计数与宏生成的 fallback 分支保持一致，见 [`crate::common::perf::unhandled_callback`]。
        crate::common::perf::unhandled_callback(handler_name);
        tracing::debug!("Unhandled callback: {}", handler_name);
    }

    /// 本视图是否**自己就实现了**名为 `handler_name` 的回调。
    ///
    /// 存在的唯一理由是「优先级要能被问出来」：`Include` 片段自带逻辑之后，同一个 handler 名
    /// 可能既有宿主视图的成员方法、又有进程级共享实现（见 [`SharedCallback`]）。既定口径是
    /// **宿主自己实现的同名方法优先**，共享实现只在宿主没认领时兜底 —— 而派发侧拿到的
    /// `&mut Box<dyn View>` 无法在外部区分「宏里有这条 match 臂」和「宏里走到 `_ =>` 兜底臂」，
    /// 两者都只留下一行 debug。故把判定做成 trait 方法，由 `#[view_impl]` 宏用已收集的
    /// `#[callback]` 方法名生成 `matches!`，未标注解的视图与手写实现落回默认 `false`。
    ///
    /// ⚠ 该方法必须**对象安全**（派发点在 `dyn View` 上调用），因此只收 `&self`、不返回 `&self` 内数据。
    fn handles_callback(&self, _handler_name: &str) -> bool {
        false
    }
}

/// **跨视图共享**的回调实现：不依附于任何宿主视图的 `async fn(&mut dyn View, &Event)`。
///
/// 立项理由见 ：`Include` 只做**编译期文本内联**，片段 `.ui` 里写的 `@click: "mc_close"`
/// 会被登记进**宿主**视图的路由表，末端却只有「宿主宏生成的分派臂」这一种可执行体。于是宿主
/// 只要没在 `#[view_impl]` 块里逐字抄一份同名转发壳，事件就发出来了没人接，而且默认日志一片空白
/// —— 公共片段「只维护一处」的初衷在 handler 这一环被拆回 N 处。
///
/// 本 trait 把那条缺失的「自由实现」槽补上：逻辑写在宿主之外并**按名登记一次**，
/// `crate::ui::widget_factory::WidgetFactory::invoke_callback` 在宿主未认领该名字时回落到它。
/// 派发末端本就是「按名字找到一个可调用的东西跑掉」，全局快捷键（`register_global_shortcut`）
/// 早已证明这条链可行，此处只是把同一套机制对「跨视图共享的实现」开放出来。
///
/// 入参给的是 `&mut dyn View` 而不是具体视图：共享实现要读写宿主模型时，走 [`View`] 已有的
/// 泛型出口（`set_field` / `get_field` / `get_field_any`），或先按业务约定从
/// [`crate::app::app::Application`] 取自己的状态 —— 这也正是「一份实现服务 N 个宿主」的本意。
///
/// wasm 下的 `?Send` 口径与 [`CallbackHandler`] 完全一致（Web 端可 await web-sys 的 !Send future）；
/// 但**登记表本身**要求实现 `Send + Sync`，因为原生目标会把 `Arc<dyn SharedCallback>` 跨任务共享。
#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[allow(clippy::double_must_use)] // async_trait 展开自带 #[must_use]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
pub trait SharedCallback: Send + Sync {
    /// 执行共享回调。
    ///
    /// # 参数
    /// - `view`: 触发事件的**宿主视图**（已被框架取到独占锁，可安全 `&mut`）
    /// - `event`: 原始事件（坐标/值/索引等载荷不加工，与宿主成员方法收到的完全同一份）
    async fn handle(&self, view: &mut dyn View, event: &Event);
}

/// 进程级「handler 名 -> 共享实现」表。与 `GLOBAL_SHORTCUTS` 同款生命周期：注册早于建视图也没关系，
/// 查表发生在派发时刻，与视图创建时序完全解耦。
static GLOBAL_CALLBACKS: Lazy<RwLock<HashMap<String, Arc<dyn SharedCallback>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 登记一条跨视图共享回调（同名**覆盖**，便于热重载与测试替换）。
///
/// 作用域是进程级、按 handler 名逐字匹配：任何视图的路由命中这个名字、且该视图自己没实现它，
/// 就落到这里。请给片段自带的 handler 起有区分度的名字（ 提到的 `mc.` /
/// `common.` 前缀是推荐做法），否则「宿主漏写 `#[callback]`」这种真 bug 会被共享实现悄悄接走。
pub fn register_global_callback(name: &str, handler: Arc<dyn SharedCallback>) {
    if name.is_empty() {
        tracing::warn!("register_global_callback: 回调名为空，已忽略本次登记");
        return;
    }
    GLOBAL_CALLBACKS
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(name.to_string(), handler);
}

/// 同步便捷形态：登记一个闭包/函数作为共享回调（ 里的 `fn(&mut dyn View, &Event)`）。
///
/// 不需要 await 的片段逻辑（改字段、开关浮层、按名寻址刷子件）用这个即可，免为一个语句写
/// `impl SharedCallback`。有异步需求的请实现 [`SharedCallback`] 后走 [`register_global_callback`]。
pub fn register_global_callback_fn<F>(name: &str, f: F)
where
    F: Fn(&mut dyn View, &Event) + Send + Sync + 'static,
{
    register_global_callback(name, Arc::new(FnCallback(f)));
}

/// 撤销一条共享回调，返回是否确实移除了（供热重载与单测拆除现场）。
pub fn unregister_global_callback(name: &str) -> bool {
    GLOBAL_CALLBACKS
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .remove(name)
        .is_some()
}

/// 派发侧查表：按 handler 名取共享实现（未登记返回 `None`）。框架内部出口，业务请用
/// [`register_global_callback`]。
pub(crate) fn lookup_global_callback(name: &str) -> Option<Arc<dyn SharedCallback>> {
    GLOBAL_CALLBACKS
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(name)
        .cloned()
}

/// 当前已登记的共享回调条数（诊断与告警文案用）。
pub fn global_callback_count() -> usize {
    GLOBAL_CALLBACKS
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
}

/// [`register_global_callback_fn`] 的适配器：把同步闭包抬成 [`SharedCallback`]。
struct FnCallback<F>(F);

#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
impl<F> SharedCallback for FnCallback<F>
where
    F: Fn(&mut dyn View, &Event) + Send + Sync + 'static,
{
    async fn handle(&self, view: &mut dyn View, event: &Event) {
        (self.0)(view, event);
    }
}
