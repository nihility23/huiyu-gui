//! **临时**探针：M23·G8 真机补测的场景入口（本机无法合成 OS 输入时的唯一可复现触发路）。
//!
//! ## 为什么需要它
//!
//! G8-B 的验收要的是**真机读数**（`pump.lag` / `task.done_latency` / `render.incr` …），
//! 而这些读数必须由「按下某个按钮」触发。这台 mac 上没有可用的 OS 输入合成手段
//! （无 Quartz / cliclick，System Events 自动化返回 `-1743` 权限被拒），人不在屏幕前就点不了。
//! 于是加一个环境变量门控的自导航：进程起来后自己走到压力夹具，把场景名交给它
//! （见 [`CallbackStress::run_probe_scene`](view::callback_stress::CallbackStress::run_probe_scene)），
//! 由夹具**经框架派发入口**投出与手点同形态的一次回调。
//!
//! ## 为什么只发一条导航消息，不碰别的
//!
//! 本函数跑在**非 UI 线程**上，所以刻意只做两件线程安全的事：
//! [`nav_context::set`](huiyu_gui::core::app::nav_context::set)（进程级 `Mutex` 表）与
//! [`Application::get_ui_sender`](huiyu_gui::core::app::app::Application::get_ui_sender)
//! 的 `UnboundedSender::send`——后者正是 `navigate_to_view_in_place` 的函数体本身。
//! 不走 `global_api::get_instance()`：它返回 `&'static mut Application`，在别的线程拿这个
//! `&mut` 与 UI 线程的并发使用是未定义行为，哪怕只是"看起来没改字段"。
//!
//! ## 门控与去留
//!
//! `HYGUI_G8_PROBE` 未设置时本模块**什么都不做**（连线程都不起），产品路径零行为变化。
//! 一次性延时由 `HYGUI_G8_PROBE_DELAY_MS` 调（默认 3000ms：等装配、启动页与首帧过去）。
//! 这是验收脚手架：补测读数取回、口径确认后应整块删除（`lib.rs` 里那一行调用一并撤掉）。

use std::time::Duration;

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::app::nav_context;
use huiyu_gui::core::event::UiMessage;

/// 目标夹具页（与 launcher 里 `goto_callback_stress` 用的是同一个视图名）。
const STRESS_VIEW: &str = "ui/ac/callback_stress";
/// 导航上下文里携带场景名的键（夹具 `on_create` 消费式读回）。
const SCENE_KEY: &str = "g8_scene";

/// 若 `HYGUI_G8_PROBE` 有值则起一条延时自导航线程；未设置时零开销返回。
///
/// 一次进程只跑**一个**场景：`pump.lag` / `render.incr` 是按进程累计的，多个场景混在一张表里
/// 就读不出归属了。
pub fn spawn_if_requested() {
    let Ok(scene) = std::env::var("HYGUI_G8_PROBE") else {
        return;
    };
    if scene.is_empty() {
        tracing::warn!("HYGUI_G8_PROBE 为空串，探针不启动（要禁用请整个去掉该变量）");
        return;
    }
    let delay_ms = std::env::var("HYGUI_G8_PROBE_DELAY_MS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(3000);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(delay_ms));
        // 先发场景、后发导航：目标视图 `on_create` 里 `take` 时才不会读到空。
        nav_context::set(SCENE_KEY, &scene);
        let Some(sender) = Application::get_ui_sender() else {
            tracing::error!("g8_probe: 无 UI 消息泵（应用未启动），场景 {scene} 未能进入");
            return;
        };
        if sender
            .send(UiMessage::NavigateToView {
                window_id: 0,
                ui_name: STRESS_VIEW.to_string(),
                // 原地替换：夹具根为 VLayout，且新开窗口会让日志里的窗口口径与既有参照不一致。
                new_window: false,
            })
            .is_err()
        {
            tracing::error!("g8_probe: UI 消息通道已关闭，场景 {scene} 未能进入");
            return;
        }
        // 探针自身也要留痕，否则日志里「为什么进程自己跳到了夹具」会变成一桩悬案。
        tracing::warn!("g8_probe: 已投递自导航，场景={scene}（延时 {delay_ms}ms 后）");
    });
}
