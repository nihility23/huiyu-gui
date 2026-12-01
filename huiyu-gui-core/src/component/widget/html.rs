//! Html 组件：经系统 WebView（wry / iframe）在窗口上叠加一块网页区域。
//!
//! 本框架为**软件渲染**（tiny-skia → softbuffer/wgpu），wry 无法把网页画进我们的
//! framebuffer；它在各平台创建的是**原生子窗口 webview**，叠加在窗口客户区之上。
//! 故本组件在 DSL 里只占据一个矩形并画**占位底色**，真实网页由各平台 backend 用
//! [`crate::platform::WebviewOps`] 把 webview 定位到该矩形的物理像素区域。
//!
//! 叠加模型的固有限制（详见 `documents/zh/html.md`）：webview 恒在最上层，不能被其它
//! HuiYu 组件遮挡、不参与 ScrollView 裁剪/滚动、不受圆角遮罩影响。
//!
//! feature `sys-webview` 关闭（或未注入 backend）时，`platform::webview_available()`
//! 为 false，本组件退化为纯占位色块，桌面行为零回归。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

use crate::component::widget::widget_trait::Widget;
use crate::platform::HtmlContent;

/// Html 组件结构体。
///
/// 内容二选一：`url`（等价别名 `src`）非空优先按 URL/本地 html 路径加载，否则用 `html` 内联片段。
/// `handle` 为 webview 句柄（对应 .ui 的 `id`，缺省由工厂以自增填充），
/// 平台侧据此幂等地创建/更新/销毁对应的原生 webview。
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Html {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// webview 句柄（= .ui 的 id）；由 create_widget 填充，不参与 {{}} 绑定。
    #[bind(skip)]
    pub handle: String,
    /// 远程 URL 或本地 html 文件路径（非空时优先于内联 html）。支持 {{}} 绑定切换页面。
    /// .ui 里亦可用等价别名 `src` 声明（工厂已归一到本字段）。裸本地相对路径由各平台 backend
    /// 解析为绝对 `file:///` URL（桌面据可执行文件目录上溯查找），使页面内相对资源得以正确基址。
    pub url: String,
    /// 内联 HTML 片段（url 为空时使用）。内容常为多行标记，不走 {{}} 绑定。
    #[bind(skip)]
    pub html: String,
    /// 占位底色：webview 成功叠加后被原生层盖住；失败/未开 feature 时露出此色。
    pub background_color: Color,
    /// 是否可见：false 时平台侧隐藏 webview、本组件不铺占位底色。
    #[bind("visible")]
    pub visible: bool,
    /// 页面内 `target="_blank"` / `window.open` 链接的处置策略：
    /// `same`（默认）=在当前叠加窗内导航；`deny`=直接忽略（不开新窗也不跳转）。
    #[bind(skip)]
    pub new_window: String,
    /// 逗号分隔的导航主机白名单（如 `"baidu.com,wenku.baidu.com"`）。
    /// 非空时经 wry `navigation_handler` 拦截越界导航；空=不限制。
    #[bind(skip)]
    pub hosts: String,
}

impl Html {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            handle: String::new(),
            url: String::new(),
            html: String::new(),
            background_color: Color::rgb(245, 245, 245),
            visible: true,
            new_window: "same".to_string(),
            hosts: String::new(),
        }
    }

    /// 解析当前应加载的内容：url 非空走外链，否则走内联 html。
    pub fn content(&self) -> HtmlContent {
        if !self.url.is_empty() {
            HtmlContent::Url(self.url.clone())
        } else {
            HtmlContent::Html(self.html.clone())
        }
    }
}

impl Widget for Html {
    /// 仅绘制占位底色矩形。真实网页由各平台 backend 以原生子窗口叠加，成功叠加后
    /// 会盖住此处像素；webview 创建失败或未开 `sys-webview` 时露出占位底色。
    fn render(&self, render: &mut dyn Render) {
        if !self.visible {
            return;
        }
        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.background_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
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

    /// webview 自身捕获鼠标/键盘，事件穿过我们的软件画布无意义，故不参与命中。
    fn is_interactive(&self) -> bool {
        false
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // url/visible/background-color 交由派生宏；html 内联为多行标记不走 {{}}。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}
