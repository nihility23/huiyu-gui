//! 属性动画 & 帧动画示例视图模块
//!
//! 演示两个非可视动画组件：
//! - `PropertyAnimation`：对目标组件的某个属性（这里是一条蓝色色块的 `width`）做
//!   `from → to` 的平滑插值过渡，支持缓动曲线与自动开始；
//! - `FrameAnimation`：与渲染管线帧同步，每帧派发 `@triggered` 事件，回调中读取帧号
//!   驱动进度条往复与帧计数文本。
//!
//! 约定：示例主体不使用 ScrollView，以保证动画组件与其目标控件注册进主 `WidgetRegistry`
//! （`tick_loading_widgets` 才能逐帧驱动、`get_widget_id_by_binding` 才能反查到目标）。
//! 属性动画采用「单向增长」而非移动/缩小，帧动画采用「Progress 全量重绘固定矩形」，
//! 两者都规避了增量脏渲染对旧像素不清空导致的拖影。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::event::Event;
use huiyu_gui_macros::view;

/// 动画示例视图模型
#[view("animation.ui")]
pub struct AnimationModel {
    /// 属性动画目标的绑定字段（蓝色色块通过 `border-color: {{pa_ball}}` 建立绑定，
    /// 供 `PropertyAnimation.target = "pa_ball"` 反查目标控件；色块 border-width 为 0，值本身不显形）
    pub pa_ball: String,
    /// 帧动画驱动的进度条数值（`{{progress_value}}` 绑定到 Progress.value，0~100 往复）
    pub progress_value: String,
    /// 帧动画帧计数展示文本（`{{frame_text}}` 绑定到 Label.text）
    pub frame_text: String,
}

#[huiyu_gui_macros::view_impl]
impl AnimationModel {
    /// 视图创建：初始化绑定字段的默认值
    async fn on_create(&mut self) {
        debug!("[Animation] View created");
        self.pa_ball = "#409EFF".to_string();
        self.progress_value = "0".to_string();
        self.frame_text = "帧计数: 0 · 进度: 0%".to_string();
    }

    /// 帧动画回调：FrameAnimation 每帧派发 @triggered，事件 value 携带当前帧号（f64）。
    /// 用三角波把帧号映射为 0~100 的往复值驱动进度条，并更新帧计数文本。
    #[callback]
    async fn on_frame_tick(&mut self, event: &Event) {
        let frame = event.value.as_ref()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as u64;

        // 三角波：周期 120 帧，前半段 0→100，后半段 100→0，实现往复
        let phase = frame % 120;
        let percent = if phase < 60 {
            (phase as f64 / 60.0 * 100.0) as u32
        } else {
            ((120 - phase) as f64 / 60.0 * 100.0) as u32
        };

        self.progress_value = percent.to_string();
        self.frame_text = format!("帧计数: {} · 进度: {}%", frame, percent);
    }

    /// 重播属性动画：重新进入本视图（重建后 PropertyAnimation 的 auto-start 会再次播放）
    #[callback]
    pub async fn replay_property_anim(&mut self) {
        debug!("[Animation] replay property animation");
        Application::get_instance().navigate_to_view("animation");
    }

    /// 返回示例导航首页（在当前窗口内原地替换，不新建窗口）
    #[callback]
    pub async fn goto_examples_home(&mut self) {
        debug!("[Animation] navigate back to examples_home");
        Application::get_instance().navigate_to_view_in_place("examples_home");
    }
}
