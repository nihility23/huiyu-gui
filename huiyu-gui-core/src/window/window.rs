//! 窗口实现模块
//! 定义了窗口属性和窗口结构体，提供窗口的创建、渲染和交互功能

use std::num::NonZeroU32;
use std::sync::Arc;
use crate::common::time_compat::Instant;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use huiyu_gui_graphics::render::Render;
use crate::ui::{WidgetFactory, ViewId};
use huiyu_gui_ui::tree::locate::WindowConfig;

/// 窗口项类型别名（Arc 包装的 winit 窗口）
type WindowItem = Arc<WinitWindow>;

/// 窗口属性结构体
/// 定义了窗口的各种配置属性
pub struct WindowAttr{
    /// 窗口标题
    pub title: String,
    /// 窗口宽度
    pub width: u32,
    /// 窗口高度
    pub height: u32,
    /// 窗口 X 坐标（-1 表示使用系统默认值）
    pub x: i32,
    /// 窗口 Y 坐标（-1 表示使用系统默认值）
    pub y: i32,
    /// 最小宽度
    pub min_width: u32,
    /// 最小高度
    pub min_height: u32,
    /// 最大宽度（0 表示不限制）
    pub max_width: u32,
    /// 最大高度（0 表示不限制）
    pub max_height: u32,
    /// 是否可调整大小
    pub resizable: bool,
    /// 是否可最小化
    pub minimizable: bool,
    /// 是否可最大化
    pub maximizable: bool,
    /// 是否可关闭
    pub closeable: bool,
    /// 是否显示标题栏和边框
    pub decorations: bool,
    /// 是否透明背景
    pub transparent: bool,
    /// 是否始终置顶
    pub always_on_top: bool,
    /// 是否启动时最大化
    pub maximized: bool,
    /// 是否可见
    pub visible: bool,
    /// 是否全屏
    pub fullscreen: bool,
    /// 是否拥有焦点
    pub focused: bool,
}

impl WindowAttr{
    /// 创建默认窗口属性
    pub fn new()->Self{
        Self{
            title:String::new(),
            width:800,
            height:600,
            x: -1,
            y: -1,
            min_width:0,
            min_height:0,
            max_width:0,
            max_height:0,
            resizable: true,
            minimizable: true,
            maximizable: true,
            closeable: true,
            decorations: true,
            transparent: false,
            always_on_top: false,
            maximized: false,
            visible: true,
            fullscreen: false,
            focused: true,
        }
    }
    
    /// 从 WindowConfig 创建窗口属性
    /// 
    /// # 参数
    /// - `config`: 窗口配置对象
    pub fn from_window_config(config: &WindowConfig) -> Self {
        Self {
            title: config.title.clone(),
            width: config.width,
            height: config.height,
            x: config.x,
            y: config.y,
            min_width: config.min_width,
            min_height: config.min_height,
            max_width: config.max_width,
            max_height: config.max_height,
            resizable: config.resizable,
            minimizable: config.minimizable,
            maximizable: config.maximizable,
            closeable: config.closeable,
            decorations: config.decorations,
            transparent: config.transparent,
            always_on_top: config.always_on_top,
            maximized: config.maximized,
            visible: config.visible,
            fullscreen: config.fullscreen,
            focused: config.focused,
        }
    }
}


/// 窗口结构体
/// 封装了 winit 窗口、渲染表面和渲染器，提供完整的窗口功能
pub struct Window{
    /// winit 窗口实例
    pub winit_window: WindowItem,
    /// 软件渲染缓冲区
    pub surface: Surface<WindowItem,WindowItem>,
    /// 渲染器实例
    pub render: Box<dyn Render>,
    /// 窗口属性配置
    pub window_attr: WindowAttr,
    /// 关联的视图 ID（可选）
    pub view_id: Option<ViewId>,
    /// 缩放因子（DPI 缩放）
    pub scale_factor: f32,
    /// 最后一次有效的物理尺寸（宽、高）。
    /// winit(web) 的 inner_size 由 ResizeObserver 异步回填，首帧前恒为 0×0；
    /// resize_surface 据此保持建窗时按请求尺寸推算的缓冲区，避免 0 尺寸 panic。
    /// 原生平台 inner_size 总是即时有效，此字段仅同步更新，不改变行为。
    pub last_physical_size: (u32, u32),
    /// 是否需要全量重绘（首次创建、resize、DPI 变化等场景置位，
    /// 由 RedrawRequested 消费后清零，避免每帧走昂贵的全量重建路径）
    pub needs_full_redraw: bool,
    /// 是否只需全量重新上传（present）当前已渲染画面，而不重跑渲染树。
    /// 用于窗口拖动（Moved）：客户区尺寸未变，CPU 侧 pixmap 仍是完整有效的一帧
    /// （含屏幕外部分），只需把它整幅重新提交给 OS 补齐因移动新暴露的屏幕区域，
    /// 无需走昂贵的 draw()（clear + 整树重建）。由 RedrawRequested 消费后清零。
    pub needs_full_present: bool,
}

impl Window {
    /// 获取窗口的 DPI 信息
    pub fn get_dpi(&self) -> crate::common::dpi::Dpi {
        crate::common::dpi::Dpi::from_window(&self.winit_window)
    }
    
    /// 获取 DPI 值
    pub fn get_dpi_value(&self) -> f32 {
        self.scale_factor
    }
    
    /// 获取缩放因子
    pub fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }
    
    /// 获取窗口逻辑尺寸（考虑缩放因子）
    /// 
    /// # 返回值
    /// 返回 (宽度, 高度) 元组
    pub fn get_size(&self) -> (u32, u32) {
        let logical_size = self.winit_window.inner_size().to_logical::<f32>(self.winit_window.scale_factor());
        (logical_size.width as u32, logical_size.height as u32)
    }

    pub fn draw(&mut self){
        // 窗口最小化 / 不可见时，OS 客户区尺寸为 0x0：此时 resize_surface 的
        // `NonZeroU32::new(width).unwrap()` 与 present 的 `buffer_mut().unwrap()` 都会 panic
        // （典型回归：任务栏最小化时 OS 先把窗口移出屏幕触发 Moved → 强制全量 draw() → 崩溃）。
        // 故此处直接跳过、且不复位 needs_full_redraw，待窗口恢复可见、尺寸有效后由下一次
        // RedrawRequested（恢复显示必然伴随）补画，兼顾防崩与画面完整。
        let size = self.winit_window.inner_size();
        if self.winit_window.is_minimized().unwrap_or(false) || size.width == 0 || size.height == 0 {
            return;
        }
        self.resize_surface();
        self.render.clear();
        if let Some(view_id) = self.view_id {
            WidgetFactory::render_tree_for_view_sync(self.render.as_mut(), view_id);
        }
        self.present();
        // 全量重绘完成（已整幅提交），后续 OS 自发重绘请求走增量脏渲染路径；
        // 同时清除全量上传标志（本次 draw 已覆盖其效果）。
        self.needs_full_redraw = false;
        self.needs_full_present = false;
    }

    /// 仅把当前已渲染的 pixmap 整幅重新上传（present）到屏幕，**不重跑渲染树**。
    ///
    /// 用于窗口拖动（`WindowEvent::Moved`）：此时客户区尺寸未变，CPU 侧 pixmap 仍是
    /// 完整、有效的一帧（屏幕外部分也早已渲染在其中），只需 `force_full_damage` 让渲染层
    /// 把整幅 pixmap 拷回 buffer 并全量提交，即可补齐因窗口移动新暴露的屏幕区域（否则该区
    /// 因增量路径「无脏组件 + 画面可复用」早退而显黑）。相比 `draw()` 省去 clear + 整树重建，
    /// 拖动期间每帧只做一次位图拷贝与上传，开销大幅下降。
    pub fn republish_existing(&mut self) {
        // 同 draw()：窗口最小化 / 不可见时客户区为 0x0，buffer_mut/present 会 panic，
        // 且不复位标志，待恢复可见后由后续 RedrawRequested 补画。
        let size = self.winit_window.inner_size();
        if self.winit_window.is_minimized().unwrap_or(false) || size.width == 0 || size.height == 0 {
            return;
        }
        self.render.force_full_damage();
        self.present();
        self.needs_full_present = false;
    }

    /// 呈现渲染缓冲区到屏幕
    pub fn present(&mut self){
        let start_time = Instant::now();
        let mut buffer = self.surface.buffer_mut().unwrap();
        // buffer 不含上一帧内容（首帧 / resize / age()!=1）时，无法只更新脏区，
        // 告知渲染器本帧整幅拷贝并全量提交。
        if buffer.age() != 1 {
            self.render.force_full_damage();
        }
        self.render.render_to_buffer(buffer.as_mut());
        let bw = buffer.width().get();
        let bh = buffer.height().get();
        match self.render.take_present_damage() {
            // 局部提交：只上传本帧变化的矩形（clamp 到 buffer 边界，丢弃空/越界矩形）。
            Some(rects) => {
                let srs: Vec<softbuffer::Rect> = rects
                    .iter()
                    .filter_map(|r| {
                        let x = r.x.min(bw);
                        let y = r.y.min(bh);
                        let w = r.width.min(bw - x);
                        let h = r.height.min(bh - y);
                        Some(softbuffer::Rect {
                            x,
                            y,
                            width: NonZeroU32::new(w)?,
                            height: NonZeroU32::new(h)?,
                        })
                    })
                    .collect();
                if srs.is_empty() {
                    // 本帧无变化（渲染层已标记 Some(空)）或脏区全部越界：无需提交，
                    // 屏幕保持上一帧内容。跳过 present 避免对不变画面做全屏 BitBlt。
                } else {
                    buffer.present_with_damage(&srs).unwrap();
                }
            }
            // 全量提交（整幅变化 / 脏区过多 / 画面不可复用）。
            None => buffer.present().unwrap(),
        }
        let end_time = start_time.elapsed();
        tracing::debug!("present cost {:.3} us", end_time.as_micros() as f64);
    }

    pub fn resize_surface(&mut self){
        let physical_size = self.winit_window.inner_size();
        let (mut width, mut height) = (physical_size.width, physical_size.height);
        if width == 0 || height == 0 {
            // wasm 首帧前 / 桌面极端时序下 inner_size 可能为 0×0：沿用上一次有效尺寸，
            // 而非解包 0 导致 NonZeroU32 panic；尺寸恢复后由后续 resize 纠正。
            (width, height) = self.last_physical_size;
        } else {
            self.last_physical_size = (width, height);
        }
        let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            tracing::warn!("resize_surface: 无有效尺寸，跳过本次 resize");
            return;
        };

        self.surface
            .resize(w, h)
            .unwrap();
        self.render.resize(width, height);
        self.render.set_scale_factor(self.scale_factor);
        self.render.clear();
    }

    /// 绘制指定形状到渲染器
    /// 
    /// # 参数
    /// - `shape`: 要绘制的图形对象
    pub fn draw_shape(&mut self, shape: huiyu_gui_graphics::shape::Shape) {
        self.render.draw_shape(shape);
    }

    pub fn get_id(&self) -> u64{
        self.winit_window.id().into()
    }

    /// 设置窗口标题（链式调用）
    /// 
    /// # 参数
    /// - `title`: 新的窗口标题
    /// 
    /// # 返回值
    /// 返回 self 以支持链式调用
    pub fn with_title(mut self, title: &str) -> Self{
        self.window_attr.title = title.to_string();
        self
    }
}
