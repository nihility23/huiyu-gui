//! 登录示例视图模块
//!
//! 演示「基于现有组件 + 自定义绘制 Canvas」搭建的登录界面：
//! - 左侧为 `Canvas` 品牌区：纯色背景（`.ui` 中设定 `background-color`），装饰圆形/
//!   色块/文案在 `on_render` 中通过 `WidgetFactory::update_canvas_by_ui_name` 自定义绘制
//!   （框架当前未实现渐变，故用纯色 + 半透明图元叠加出层次感）；
//! - 右侧为表单区：账号/密码 `Input`、记住密码 `CheckBox`、忘记密码/登录 `Button`。
//!
//! 约定：本示例的 `login` 回调为**空实现**——不访问数据库、不存储、不校验，仅记录日志，
//! 用于演示界面与交互接线；真实登录逻辑由使用者按需接入。
//!
//! 页面根为 `VLayout`（非 `Window`），从示例首页 `examples_home` 经
//! `Application::navigate_to_view("login_page")` 在当前窗口内原地进入。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::event::Event;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::ui::widget_factory::WidgetFactory;
use huiyu_gui_macros::view;

/// 登录示例视图模型
#[view("login_page.ui")]
pub struct LoginPage {
    /// 账号输入绑定字段（`{{username}}`）
    pub username: String,
    /// 密码输入绑定字段（`{{password}}`）
    pub password: String,
}

#[huiyu_gui_macros::view_impl]
impl LoginPage {
    /// 视图创建：初始化绑定字段默认值
    async fn on_create(&mut self) {
        debug!("[LoginPage] View created");
        self.username = String::new();
        self.password = String::new();
    }

    /// 视图渲染：绘制左侧品牌 Canvas。
    ///
    /// 原地导航路径中 `on_render` 在窗口 `present()` 之后被调用，新绘制的图元需等下一次
    /// 全量渲染才会刷到屏幕，故绘制后主动 `request_redraw()` 触发一次刷新（该刷新不会
    /// 再次回调 `on_render`，不会形成循环）。
    async fn on_render(&mut self) {
        WidgetFactory::update_canvas_by_ui_name(&self.ui_name, |canvas| {
            canvas.clear_shapes();

            // 布局尚未就绪时跳过（等带真实尺寸的渲染再来绘制）
            if canvas.width < 2.0 || canvas.height < 2.0 {
                return;
            }

            let x = canvas.x;
            let y = canvas.y;
            let w = canvas.width;
            let h = canvas.height;

            let white = Color::rgb(255, 255, 255);

            // 半透明装饰大圆：右上角与左下角，营造层次感
            canvas.draw_circle(x + w * 0.86, y + h * 0.16, w * 0.30, Color::rgba(255, 255, 255, 22));
            canvas.draw_circle(x + w * 0.10, y + h * 0.94, w * 0.34, Color::rgba(255, 255, 255, 18));
            canvas.draw_circle(x + w * 0.70, y + h * 0.78, w * 0.16, Color::rgba(255, 255, 255, 28));

            // 左上角品牌 Logo：圆角方块 + 内部首字
            let logo = w * 0.16;
            canvas.draw_rect_with_border(
                (x + w * 0.12) as i32,
                (y + h * 0.18) as i32,
                logo as i32,
                logo as i32,
                Color::rgba(255, 255, 255, 235),
                white,
                2.0,
            );
            canvas.draw_text(
                (x + w * 0.12 + logo * 0.32) as i32,
                (y + h * 0.18 + logo * 0.72) as i32,
                "慧".to_string(),
                logo * 0.66,
                Color::rgb(47, 111, 224),
            );

            // 主标题 / 副标题
            canvas.draw_text(
                (x + w * 0.12) as i32,
                (y + h * 0.50) as i32,
                "慧学 Edmate".to_string(),
                30.0,
                white,
            );
            canvas.draw_text(
                (x + w * 0.12) as i32,
                (y + h * 0.50 + 34.0) as i32,
                "Rust 跨平台 GUI 组件示例".to_string(),
                16.0,
                Color::rgba(255, 255, 255, 210),
            );
            canvas.draw_text(
                (x + w * 0.12) as i32,
                (y + h * 0.50 + 60.0) as i32,
                "声明式 DSL · 组合复用 · CPU 软渲染".to_string(),
                13.0,
                Color::rgba(255, 255, 255, 170),
            );

            // 品牌色短下划线（位于主标题下方）
            canvas.draw_rect(
                (x + w * 0.12) as i32,
                (y + h * 0.50 - 12.0) as i32,
                (w * 0.16) as i32,
                4,
                Color::rgba(255, 255, 255, 220),
            );

            // 底部装饰细线
            canvas.draw_line(
                (x + w * 0.12) as i32,
                (y + h * 0.86) as i32,
                (x + w * 0.88) as i32,
                (y + h * 0.86) as i32,
                Color::rgba(255, 255, 255, 60),
                1.0,
            );
        });

        // 触发一次全量渲染，把上述图元刷到屏幕
        Application::get_instance().request_redraw();
    }

    /// 返回示例首页（在当前窗口内原地替换，不新建窗口）
    #[callback]
    pub async fn goto_examples_home(&mut self) {
        debug!("[LoginPage] navigate back to examples_home");
        Application::get_instance().navigate_to_view_in_place("examples_home");
    }

    /// 账号输入变化回调（演示用）
    #[callback]
    pub async fn on_username_changed(&mut self, _event: &Event) {
        debug!("[LoginPage] username changed: {}", self.username);
    }

    /// 密码输入变化回调（演示用）
    #[callback]
    pub async fn on_password_changed(&mut self, _event: &Event) {
        debug!("[LoginPage] password changed");
    }

    /// 记住密码复选框变化回调（演示用）
    #[callback]
    pub async fn on_remember_changed(&mut self, _event: &Event) {
        debug!("[LoginPage] remember toggled");
    }

    /// 忘记密码回调（演示用，空实现）
    #[callback]
    pub async fn on_forgot_password(&mut self) {
        debug!("[LoginPage] forgot password (no-op)");
    }

    /// 登录回调——空实现：不访问数据库、不存储、不校验，仅记录日志。
    #[callback]
    pub async fn login(&mut self) {
        debug!("[LoginPage] login clicked (stub implementation, no database access)");
    }
}
