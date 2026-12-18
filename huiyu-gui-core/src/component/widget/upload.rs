use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use std::sync::Arc;

pub enum UploadStatus {
    Idle,
    Uploading,
    Success,
    Error,
    Canceled,
}

pub struct UploadComponent {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub status: UploadStatus,
    pub is_focused: bool,
    pub is_dragging: bool,
    pub is_hovered: bool,
    pub upload_progress: f32,
    pub uploaded_files: Vec<String>,
    pub max_files: usize,
    pub max_file_size: u64,
    pub allowed_extensions: Vec<String>,
    pub error_message: Option<String>,
    /// 选中图片的缩略图（已预乘 alpha 的 RGBA），None 时渲染 "+" 占位图标。
    image_data: Option<Arc<Vec<u8>>>,
    /// 缩略图宽度（像素）
    image_w: u32,
    /// 缩略图高度（像素）
    image_h: u32,
    /// 已选图片的绝对路径（桌面）或已注册字节的虚拟路径 `picked://...`（Web/Android/iOS）
    image_path: Option<String>,
    /// 已发起文件选择、等待 [`UiMessage::FilePicked`](crate::event::UiMessage::FilePicked)
    /// 按此 token 回投认领的标记（四端同走该异步回投通路）
    pub pick_token: Option<u64>,
    // §84 配色可覆写（DSL 属性；默认即原内置方案）
    /// 常态背景色
    pub bg_color: Color,
    /// 悬停 / 拖放背景色
    pub bg_hover_color: Color,
    /// 已选图边框主色
    pub border_active_color: Color,
    /// 未选边框中性色
    pub border_color: Color,
    /// 常态图标色
    pub icon_color: Color,
    /// 悬停 / 拖放图标色
    pub icon_hover_color: Color,
    /// 提示文字色
    pub hint_color: Color,
}

impl UploadComponent {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            status: UploadStatus::Idle,
            is_focused: false,
            is_dragging: false,
            is_hovered: false,
            upload_progress: 0.0,
            uploaded_files: Vec::new(),
            max_files: 10,
            max_file_size: 10_000_000,
            allowed_extensions: Vec::new(),
            error_message: None,
            image_data: None,
            image_w: 0,
            image_h: 0,
            image_path: None,
            pick_token: None,
            bg_color: Color::rgb(50, 50, 55),
            bg_hover_color: Color::rgb(60, 60, 70),
            border_active_color: Color::rgb(100, 150, 250),
            border_color: Color::rgb(120, 130, 150),
            icon_color: Color::rgb(120, 130, 150),
            icon_hover_color: Color::rgb(150, 170, 220),
            hint_color: Color::rgb(170, 170, 180),
        }
    }

    pub fn set_allowed_extensions(&mut self, extensions: Vec<&str>) {
        self.allowed_extensions = extensions.iter().map(|&s| s.to_string()).collect();
    }

    pub fn add_file(&mut self, filename: &str) -> bool {
        if self.uploaded_files.len() >= self.max_files {
            self.error_message = Some("Maximum number of files reached".to_string());
            return false;
        }
        self.uploaded_files.push(filename.to_string());
        self.error_message = None;
        true
    }

    pub fn remove_file(&mut self, index: usize) {
        if index < self.uploaded_files.len() {
            self.uploaded_files.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.uploaded_files.clear();
        self.status = UploadStatus::Idle;
        self.upload_progress = 0.0;
        self.error_message = None;
        self.image_data = None;
        self.image_w = 0;
        self.image_h = 0;
        self.image_path = None;
    }

    pub fn start_upload(&mut self) {
        self.status = UploadStatus::Uploading;
        self.upload_progress = 0.0;
    }

    pub fn set_progress(&mut self, progress: f32) {
        self.upload_progress = progress.clamp(0.0, 100.0);
    }

    pub fn complete(&mut self) {
        self.status = UploadStatus::Success;
        self.upload_progress = 100.0;
    }

    pub fn error(&mut self, message: &str) {
        self.status = UploadStatus::Error;
        self.error_message = Some(message.to_string());
    }

    pub fn cancel(&mut self) {
        self.status = UploadStatus::Canceled;
    }

    /// 已选图片的路径（供外部查询）。
    pub fn image_path(&self) -> Option<&str> {
        self.image_path.as_deref()
    }

    /// 载入指定图片文件，等比缩放为不超过控件区域的缩略图并预乘 alpha 缓存。
    /// 解码失败时保持原状态不变。
    pub fn set_image_from_path(&mut self, path: &str) {
        // 经 AssetProvider 取字节后由 image 解码（桌面为绝对路径直读，行为与改造前一致）
        let opened = huiyu_gui_common::asset::global_provider()
            .load(path)
            .and_then(|b| image::load_from_memory(&b).map_err(|e| e.to_string()));
        match opened {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (iw, ih) = (rgba.width(), rgba.height());
                if iw == 0 || ih == 0 {
                    return;
                }
                // 目标区域留 8px 内边距；不放大原图（min(1.0)）
                let avail_w = (self.width - 16.0).max(1.0);
                let avail_h = (self.height - 16.0).max(1.0);
                let scale = (avail_w / iw as f32).min(avail_h / ih as f32).min(1.0);
                let tw = ((iw as f32 * scale).round().max(1.0)) as u32;
                let th = ((ih as f32 * scale).round().max(1.0)) as u32;
                let resized = if tw != iw || th != ih {
                    image::imageops::resize(&rgba, tw, th, image::imageops::FilterType::Triangle)
                } else {
                    rgba
                };
                // RGBA → 预乘 alpha，渲染后端据此跳过每帧整幅转换
                let mut buf = resized.into_raw();
                for chunk in buf.chunks_mut(4) {
                    let a = chunk[3] as u32;
                    if a != 255 {
                        chunk[0] = ((chunk[0] as u32 * a + 127) / 255) as u8;
                        chunk[1] = ((chunk[1] as u32 * a + 127) / 255) as u8;
                        chunk[2] = ((chunk[2] as u32 * a + 127) / 255) as u8;
                    }
                }
                self.image_data = Some(Arc::new(buf));
                self.image_w = tw;
                self.image_h = th;
                self.image_path = Some(path.to_string());
                self.uploaded_files = vec![path.to_string()];
                self.status = UploadStatus::Success;
                self.error_message = None;
                tracing::debug!("[Upload] 载入缩略图 '{}' -> {}x{}", path, tw, th);
            }
            Err(e) => {
                tracing::warn!("[Upload] 图片解码失败 '{}': {}", path, e);
                self.error_message = Some(format!("无法打开图片: {}", path));
            }
        }
    }

    /// 调起图片选择器；选中图片则载入缩略图。
    ///
    /// 四端同走 [`crate::platform::request_file_pick`]（桌面经内建 rfd 能力槽）：发起后记录
    /// token，结果由主循环按 [`UiMessage::FilePicked`] 回投到 [`UploadComponent::apply_file_picked`]。
    /// 组件的 `handle_mouse_click` 是同步上下文（且通常持着 Registry 锁），故一律走回投、
    /// 不在这里等面板——改造前桌面走的是 `rfd::FileDialog` **同步模态**，会在锁内阻塞整条事件循环。
    ///
    /// 过滤后缀取自 DSL `accept`（经 [`set_allowed_extensions`](Self::set_allowed_extensions) 存入
    /// `allowed_extensions`，兼容 `"*.png"`/`".png"` 写法，去点后归为单一过滤组）；为空则不过滤。
    /// `max-files` > 1 时开启**多选**，一次可选多张（首个作缩略图、其余登记进 `uploaded_files`）。
    fn open_image_picker(&mut self) {
        // 幂等守卫：已有在途请求（pick_token 未清）时跳过。Web 手势内探针先发起一次后，
        // channel 唤醒的异步派发会对同一次点击再次进入此处，据此去重避免弹两次原生面板。
        if self.pick_token.is_some() {
            return;
        }
        // 先把 accept 里的后缀归一化（去 `*` 前缀与 `.`）为 owned 串，再降形为 &[&str] 传给槽。
        let exts: Vec<String> = self
            .allowed_extensions
            .iter()
            .map(|s| s.trim().trim_start_matches('*').trim_start_matches('.').to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let ext_refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
        let filters: &[(&str, &[&str])] =
            if ext_refs.is_empty() { &[] } else { &[("图片", ext_refs.as_slice())] };
        let multiple = self.max_files > 1;
        let token = crate::platform::next_pick_token();
        if crate::platform::request_file_pick(token, "选择图片", filters, multiple) {
            self.pick_token = Some(token);
            tracing::debug!("[Upload] 已发起图片选择 token={} 多选={}", token, multiple);
        } else {
            // 槽不可用（如未启用任何平台 backend 的异端构建）：保持降级提示。
            self.error_message = Some("当前平台不支持本地图片选择".to_string());
        }
    }

    /// 应用异步文件选择回投结果（仅 token 匹配本组件的在途请求时生效）。
    /// 选中则按路径（Web/Android/iOS 为已注册字节的虚拟路径）载入缩略图——多选时
    /// 首个作缩略图、其余仅登记进 [`uploaded_files`](Self::uploaded_files)；
    /// 取消则清除在途标记保持原状。返回是否发生变化（需重绘）。
    pub fn apply_file_picked(&mut self, token: u64, paths: Vec<String>) -> bool {
        if self.pick_token != Some(token) {
            return false;
        }
        self.pick_token = None;
        let Some(first) = paths.first().cloned() else {
            return false;
        };
        self.set_image_from_path(&first);
        for extra in paths.iter().skip(1) {
            if self.uploaded_files.len() < self.max_files {
                self.uploaded_files.push(extra.clone());
            }
        }
        true
    }
}

impl UploadComponent {
    pub fn render(&self, render: &mut dyn Render) {
        let bg_color = if self.is_hovered || self.is_dragging {
            self.bg_hover_color.clone()
        } else {
            self.bg_color.clone()
        };

        // 背景
        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        // 边框：已选图用主色强调（表示可再次点击更换），未选为中性色
        let border_color = if self.image_data.is_some() {
            self.border_active_color.clone()
        } else {
            self.border_color.clone()
        };
        let border_width = 2.0;
        let border_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));
        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_attr)));

        // 已选择图片：居中绘制缩略图（像素已预乘，后端直接 blit）
        if let Some(ref data) = self.image_data {
            let dw = self.image_w as f32;
            let dh = self.image_h as f32;
            let dx = self.x + (self.width - dw) / 2.0;
            let dy = self.y + (self.height - dh) / 2.0;
            let img = ImageData::new_premultiplied(Arc::clone(data), self.image_w, self.image_h, dx, dy, dw, dh);
            render.draw_shape(Shape::Image(img));
            return;
        }

        // 未选择：绘制居中的 "+" 图标 + 提示文字
        let icon_color = if self.is_hovered || self.is_dragging {
            self.icon_hover_color.clone()
        } else {
            self.icon_color.clone()
        };
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(icon_color)));
        let cx = self.x + self.width / 2.0;
        let cy = self.y + self.height / 2.0 - 8.0;
        let arm = 22.0f32;
        let thick = 4.0f32;
        let hbar = Rectangle::new((cx - arm) as i32, (cy - thick / 2.0) as i32, (arm * 2.0) as i32, thick as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(hbar, attr.clone())));
        let vbar = Rectangle::new((cx - thick / 2.0) as i32, (cy - arm) as i32, thick as i32, (arm * 2.0) as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(vbar, attr)));

        let text_obj = Text::new((cx - 42.0) as i32, (self.y + self.height - 22.0) as i32, "点击选择图片".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
        let text_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.hint_color.clone())));
        render.draw_shape(Shape::Text(ShapeAttr(text_obj, text_attr)));
    }
}

impl Clickable for UploadComponent {
    /// 点击整个上传区域：命中即调起原生图片选择器；选中图片后本地载入缩略图，
    /// 返回 true 让宿主（顶层 registry / ScrollView 内容分发）标脏重绘，图标随即变为缩略图。
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            self.open_image_picker();
            return true;
        }
        false
    }

    fn handle_mouse_release(&mut self) {}

    fn is_pressed(&self) -> bool {
        false
    }
}

impl Widget for UploadComponent {
    fn render(&self, render: &mut dyn Render) {
        UploadComponent::render(self, render);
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

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    /// 声明为可点击组件：注册表基座（顶层）点击路径以 `as_clickable().is_some()` 作为门禁，
    /// 未覆写则顶层 Upload（不在 ScrollView/Tab 内）点击永远进不了 [`widget_trait`] 里
    /// `UploadComponent` 的 downcast 分支、无法调起选择器。真正的点击逻辑仍走本组件已实现的
    /// `operation::clickable::Clickable::handle_mouse_click`；此处仅需满足门禁，与 Slider 同款惯例。
    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }
}

/// 仅为满足 `as_clickable` 门禁所需而实现的回调式 `Clickable`（与 Slider/Calendar 同惯例）：
/// Upload 的点击是自包含交互（直接调起原生选择器），不使用 `@click` 回调，故两方法均为空实现。
impl crate::component::widget::widget_trait::Clickable for UploadComponent {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
