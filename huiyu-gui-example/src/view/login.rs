//! 登录视图模块
//! 
//! 实现用户登录界面视图，包含用户名输入框、密码输入框和记住密码选项。
//! 演示视图的生命周期管理方法和事件回调机制。
//! 该视图关联 login.ui 布局文件。

use tracing::debug;
use huiyu_gui_core::event::Event;
use huiyu_gui_macros::view;

/// 登录视图模型
/// 
/// 定义登录页面的数据结构，包含用户名和密码字段。
/// 通过 #[view] 宏绑定到 login.ui 布局文件。
#[view("login.ui")]
pub struct Login {
    /// 用户名字段，可选类型以支持未输入状态
    pub username: Option<String>,
    /// 密码字段，可选类型以支持未输入状态
    pub password: Option<String>,
}

/// 登录视图模型的实现
/// 
/// 提供完整的视图生命周期管理和用户交互事件处理。
#[huiyu_gui_macros::view_impl]
impl Login {
    /// 视图创建回调
    /// 
    /// 当视图被创建并添加到视图栈时调用，
    /// 用于执行初始化操作如加载默认数据等。
    async fn on_create(&mut self) {
        debug!("Login view created with UI name: {}", self.ui_name);
    }

    /// 视图销毁回调
    /// 
    /// 当视图从视图栈中移除并被销毁时调用，
    /// 用于清理资源和释放引用。
    async fn on_destroy(&mut self) {
        debug!("Login view destroyed")
    }

    /// 视图更新回调
    /// 
    /// 当视图需要刷新显示时调用（如数据变化后），
    /// 用于更新 UI 显示内容。
    async fn on_update(&mut self) {
        debug!("Login view updated username:{} password:{}", self.username.as_ref().unwrap_or(&"".to_string()), self.password.as_ref().unwrap_or(&"".to_string()))
    }

    /// 视图渲染回调
    /// 
    /// 当视图需要进行绘制时调用，
    /// 可在此处执行自定义绘制逻辑。
    async fn on_render(&mut self) {
        debug!("Login view rendered")
    }

    /// 视图离开回调
    /// 
    /// 当用户离开当前视图（导航到其他视图）时调用，
    /// 用于保存临时状态或暂停动画等。
    async fn on_leave(&mut self) {
        debug!("Login view left")
    }

    /// 登录按钮点击回调
    /// 
    /// 处理用户点击登录按钮的事件，
    /// 验证用户凭证并执行登录逻辑。
    #[callback]
    pub async fn login(&mut self) {
        debug!("Login called");
        // Application::get_instance().navigate_to_view("label1");
    }

    /// 用户名输入变化回调
    /// 
    /// 当用户在用户名输入框中输入内容时触发。
    /// 
    /// # 参数
    /// * `_event` - 输入事件对象，包含变化后的值
    #[callback]
    pub async fn on_username_changed(&mut self, _event: &Event) {
        debug!("Username changed");
    }
    
    /// 密码输入变化回调
    /// 
    /// 当用户在密码输入框中输入内容时触发。
    /// 
    /// # 参数
    /// * `_event` - 输入事件对象，包含变化后的值
    #[callback]
    pub async fn on_password_changed(&mut self, _event: &Event) {
        debug!("Password changed");
    }

    /// 记住密码复选框变化回调
    /// 
    /// 当用户切换"记住密码"复选框状态时触发。
    /// 
    /// # 参数
    /// * `_event` - 复选框状态变化事件对象
    #[callback]
    pub async fn on_remember_password_changed(&mut self, _event: &Event) {
        debug!("Login view on_remember_password_changed: {}", _event.value.clone().unwrap_or(huiyu_gui_common::value::Value::Bool(false)).as_bool().unwrap());
    }
}
