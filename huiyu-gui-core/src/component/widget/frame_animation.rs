//! 帧同步动画驱动模块
//! FrameAnimation 是一种"帧同步"的动画机制，与场景图（Scene Graph）的刷新周期保持同步。
//! 它在每次屏幕刷新时触发一个信号（onTriggered 回调），确保动画的流畅性和与渲染管线的精确对齐。
//! FrameAnimation 本身不直接控制"局部刷新"，它只负责在每一帧给你一个"信号"。

use crate::component::widget::widget_trait::Widget;

/// 帧同步动画驱动组件
///
/// 非可视组件，与渲染管线同步，每帧触发 onTriggered 信号。
/// 典型用法：
/// - Loading 内部使用 FrameAnimation 驱动旋转动画
/// - 自定义动画组件通过 FrameAnimation 获取帧同步信号
///
/// UI 文件示例：
/// ```ui
/// FrameAnimation {
///     running: true
///     @triggered: "on_frame_tick"
/// }
/// ```
pub struct FrameAnimation {
    /// 控件 x 坐标（非可视，但需要满足 Widget trait）
    pub x: f32,
    /// 控件 y 坐标
    pub y: f32,
    /// 控件宽度
    pub width: f32,
    /// 控件高度
    pub height: f32,

    /// 是否正在运行
    pub running: bool,

    /// 当前帧计数（从 0 开始，每帧递增）
    pub current_frame: u64,

    /// 触发回调名称（对应 @triggered 处理器）
    pub on_triggered: Option<String>,
}

impl FrameAnimation {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            running: false,
            current_frame: 0,
            on_triggered: None,
        }
    }

    /// 开始运行动画
    pub fn start(&mut self) {
        self.running = true;
    }

    /// 停止运行动画
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// 重置帧计数
    pub fn reset(&mut self) {
        self.current_frame = 0;
    }

    /// 帧同步信号：每帧由渲染管线调用
    /// 递增 current_frame，返回 true 表示需要触发 onTriggered 回调
    pub fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        self.current_frame += 1;
        true
    }

    /// 是否正在运行
    pub fn is_running(&self) -> bool {
        self.running
    }
}

impl Widget for FrameAnimation {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // FrameAnimation 是非可视组件，不渲染任何内容
    }

    /// 运行期 `{{}}` 绑定回填：只认 `running`。
    ///
    /// 构建期由 `create_widget` 直接读 `running` 字面量（见 widget_trait 的 `"FrameAnimation"` 分支），
    /// 而 `running: {{字段}}` 形态在建树时拿不到布尔值，只能靠本路径在绑定回放时置位；
    /// 未覆写前默认的 `set_attr` 只处理 width/height，会使绑定静默失效（帧驱动器永不启动）。
    /// `@triggered` 处理函数名在建树时烤入，不支持运行期改写。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        if attr_name == "running" {
            self.running = crate::ui::attr_parse::parse_bool(value);
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
