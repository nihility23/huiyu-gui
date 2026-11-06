use crate::shape::Shape;

/// 脏矩形（物理像素），供上层 `present_with_damage` 做局部提交。
///
/// 渲染层在一帧内累积实际发生像素变化的区域，呈现时只拷贝/上传这些区域，
/// 避免整幅 framebuffer 转换 + 全屏 BitBlt（小动画帧的耗时大头）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageRect {
    /// 左上角 x（物理像素）
    pub x: u32,
    /// 左上角 y（物理像素）
    pub y: u32,
    /// 宽（物理像素，>0）
    pub width: u32,
    /// 高（物理像素，>0）
    pub height: u32,
}

/// Canvas 静态层离屏光栅化缓存。
///
/// 由 [`Render::rasterize_static_bitmap`] 一次性产出：把一批**预平移**到画布局部坐标
/// （原点 (0,0)、尺寸 `logical_w×logical_h`）的矢量图元光栅化为一张 `width×height`（物理
/// 像素）的**预乘 alpha** RGBA 位图。上层（Canvas）缓存它后，后续每帧只需把这张位图按当前
/// 画布位置位图贴回（一次纹理 blit），免去对海量顶点（如 ECG 12 导联折线）的逐帧重新光栅化，
/// 从而同时消除「点击触发的全量重绘」与「拖拽局部重绘」下巨画布的重栅格化开销。
///
/// `premul_rgba` 长度 = `width*height*4`，已是预乘格式，可经 `ImageData::new_premultiplied`
/// 直接回贴、跳过二次转换。
#[derive(Clone)]
pub struct StaticBitmap {
    /// 位图宽（物理像素）
    pub width: u32,
    /// 位图高（物理像素）
    pub height: u32,
    /// 预乘 alpha 的 RGBA 像素数据
    pub premul_rgba: Vec<u8>,
}

/// 渲染器 trait，定义图形渲染的核心抽象接口
pub trait Render: Send + Sync {
    /// 绘制指定形状到目标表面
    fn draw_shape(&mut self, shape: Shape);

    /// 绘制图像数据到指定矩形区域
    /// `data` 为解码后的 RGBA 像素数据，`img_width`/`img_height` 为图像原始尺寸
    /// `dst_x`/`dst_y`/`dst_w`/`dst_h` 为目标绘制区域（逻辑像素）
    fn draw_image(&mut self, data: &[u8], img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32);

    /// 调整渲染区域尺寸
    fn resize(&mut self, width: u32, height: u32);

    /// 调整到新尺寸并**保留**已光栅化的像素（旧内容原位保留，新暴露条带以
    /// [`set_clear_color`](Self::set_clear_color) 底色填充）。
    ///
    /// 用于最大化/拖拽 resize 动画期间的廉价「过渡帧」：OS 每帧都在放大窗口，
    /// 而昂贵的整树重建要等去抖后的重绘请求；期间表面若小于窗口，旧表面未覆盖
    /// 区域在合成时呈现纯黑。与 `resize` 不同，本方法不丢弃旧画面。默认委托
    /// `resize`（不支持保留内容的后端保持既有行为）。
    fn resize_preserving(&mut self, width: u32, height: u32) {
        self.resize(width, height);
    }

    /// 设置缩放因子（用于高 DPI 适配等场景）
    fn set_scale_factor(&mut self, scale_factor: f32);

    /// 设置 `clear()`/`clear_rect()` 铺底所用的底色（RGBA 0-255）。
    ///
    /// 未被绘制的像素（容器透明 padding 环、wrap_content 根未铺满窗口的剩余区等）
    /// 以此色填充：应跟随上层主题的窗口背景色，而非固定深色，否则浅色主题下
    /// 这些区域呈现近黑、表现为「间断黑色背景」。默认 no-op：不支持可配置底色的
    /// 渲染器保持既有行为。
    fn set_clear_color(&mut self, _r: u8, _g: u8, _b: u8, _a: u8) {}

    /// 清除渲染内容
    fn clear(&mut self);

    /// 清除指定矩形区域的渲染内容（用背景色填充）
    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 在像素缓冲中把指定逻辑矩形**擦为全透明**（预乘 RGBA 全 0），与
    /// [`clear_rect`](Self::clear_rect) 的区别是不铺底色而是写 alpha=0，使下层（如
    /// 先合成的 3D）能穿透显示。供 Scene3D `z-order=below` 在 2D 层打洞（M8·F2）。
    /// 默认 no-op：不支持透明打洞的渲染器保持既有行为（below 退化为被 2D 遮盖）。
    fn punch_transparent(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}

    /// 本渲染器归属的**窗口标识**（M8·F5 多窗口健壮性）。
    ///
    /// 3D 视口在 `Scene3D.render()`（2D 光栅化阶段，持本渲染器）注册进全局收集器，
    /// 又在 `WgpuSurface.present()`（持**同一**渲染器）drain 合成。以渲染器自带的
    /// window_id 为分流键，采集侧与合成侧天然一致（同一 Window 的 render/surface 同
    /// 属一个窗口），无需依赖跨线程的「当前窗口」全局，多窗口互不串扰。
    /// 默认 0：未显式置位的平台（含非 3D / softbuffer 路径）走同一分桶、行为不变；
    /// 3D 仅在桌面 wgpu present 生效，由建窗处 [`set_window_id`](Self::set_window_id) 赋真实 id。
    fn window_id(&self) -> u64 {
        0
    }

    /// 设置本渲染器归属的窗口标识（见 [`window_id`](Self::window_id)）。默认 no-op。
    fn set_window_id(&mut self, _id: u64) {}

    /// 当前像素缓冲区是否仍完整保留着"上一帧已呈现的画面"。
    ///
    /// 增量渲染依赖该前提：只重绘发生变化的组件，其余像素直接沿用。首帧、`clear()`
    /// 或尺寸变化之后画面已被清空，返回 false，调用方必须全量重绘。
    fn can_reuse_frame(&self) -> bool {
        false
    }

    /// 滚动复用：把当前缓冲区中 (x, y, w, h) 区域的像素按 (dx, dy) 原地平移。
    ///
    /// 用于 ScrollView 滚动：内容本身没有变化、只是整体位移时，直接复用上一帧已光栅化
    /// 的像素（一次 memmove），仅重绘新露出的窄条，避免每帧全量重绘整页组件。
    ///
    /// 区域参数 (x, y, w, h) 为逻辑整数；位移 (dx, dy) 为逻辑浮点——分数 DPI 下滚动偏移
    /// 吸附到物理像素网格后，逻辑位移可能是小数（如 sf=1.25 时 1 物理像素 = 0.8 逻辑），
    /// 实现内部按 scale_factor 转换为物理像素并四舍五入。上一帧画面不可复用时（见
    /// `can_reuse_frame`）返回 false，调用方应回退为全量重绘。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: f32, dy: f32) -> bool {
        let _ = (x, y, w, h, dx, dy);
        false
    }

    /// 报告 [`blit_scroll`](Self::blit_scroll) 在本帧位移下涉及的**物理像素**几何，返回
    /// `(px, py, pw, ph, pdy)`：区域左上/宽高的物理值（与 blit 同一套截断规则）与纵向位移
    /// 的物理行数。
    ///
    /// 调用方据此把「blit 未写入、必须补绘」的条带边界算在物理像素网格上：旧做法用逻辑整数
    /// 条带，分数 DPI（手机 density 常见 2.625/2.75/3.5）下边界行只被部分覆盖，与平移后的旧
    /// 像素混合成条纹，因此条带复用当年只在整数 DPI 启用——手机于是每帧走整页重新光栅化
    /// （1080×2400 CPU 下一帧 100–300ms），拖动巨卡。
    ///
    /// 默认 `None`：渲染器不提供该几何，调用方应退回整数 DPI 门控。
    fn scroll_blit_geometry(
        &self,
        _x: i32,
        _y: i32,
        _w: u32,
        _h: u32,
        _dy: f32,
    ) -> Option<(i32, i32, i32, i32, i32)> {
        None
    }

    /// 将缓冲的图层形状渲染到像素缓冲区（不清除图层，不输出到屏幕）
    /// 用于在 save_background 前确保脏组件已渲染到 pixmap
    fn flush_shapes(&mut self);

    /// 根据文本内容和字体大小计算文本宽度
    fn get_text_width(&self, text: &str, font_size: f32) -> f32;

    /// 按指定字重/样式测量文本宽度（逻辑像素）。
    ///
    /// 富文本编辑器需要为加粗/斜体 run 做软换行与光标命中，而这些 run 的字宽与常规字重
    /// 不同，故单列此方法。默认回退到 `get_text_width`（忽略 bold/italic），保持既有渲染器
    /// 实现不被破坏；支持真字重的渲染器（tiny-skia）会覆写它。
    fn get_text_width_style(&self, text: &str, font_size: f32, bold: bool, italic: bool) -> f32 {
        let _ = (bold, italic);
        self.get_text_width(text, font_size)
    }

    /// 按指定字体族/字号/字重/样式测量文本宽度（逻辑像素）。
    ///
    /// 富文本编辑器支持逐 run 设置字体族，其字宽与默认族不同，需据此做软换行与光标命中，
    /// 否则选区/光标 x 会与实际绘制的文字错位。默认回退到 `get_text_width_style`（忽略
    /// family），保持既有渲染器不被破坏；支持真字族的渲染器（tiny-skia）会覆写它。
    fn get_text_width_font(&self, text: &str, font_size: f32, family: &str, bold: bool, italic: bool) -> f32 {
        let _ = family;
        self.get_text_width_style(text, font_size, bold, italic)
    }

    /// 将渲染结果写入像素缓冲区
    fn render_to_buffer(&mut self, buffer: &mut [u32]);

    /// 语义同 [`render_to_buffer`](Self::render_to_buffer)（同一套脏区记账，含
    /// `Some(空)=跳过 / Some(rects)=局部 / None=全量`），但缓冲是**持久 RGBA8 字节缓冲**
    /// （stride = width*4，长度 = width*height*4）。供 Web `<canvas>` 呈现路径直用
    /// （`ImageData` 吃的就是 RGBA 字节），免去调用侧逐像素 u32→RGBA 重排。
    /// 默认实现经 `render_to_buffer` + 逐像素转换兜底（alpha 固定 255），任意渲染器可用；
    /// 内部本就持有 RGBA 像素图的渲染器（tiny-skia）应覆写为按行 memcpy。
    fn render_to_buffer_rgba(&mut self, buffer: &mut [u8]) {
        let mut tmp = vec![0u32; buffer.len() / 4];
        self.render_to_buffer(&mut tmp);
        for (i, &p) in tmp.iter().enumerate() {
            let o = i * 4;
            buffer[o] = (p >> 16) as u8;
            buffer[o + 1] = (p >> 8) as u8;
            buffer[o + 2] = p as u8;
            buffer[o + 3] = 255;
        }
    }

    /// Web(`<canvas>`) 呈现路径的**零拷贝**版本：光栅化本帧后，在渲染器仍持有其内部像素
    /// 缓冲的前提下把像素直接交给 `sink`，让呈现层无需再自备一份全幅中转后备
    /// （[`render_to_buffer_rgba`](Self::render_to_buffer_rgba) 那条路径每帧要多一次整幅
    /// memcpy，并常驻一份 `width*height*4` 的缓冲）。
    ///
    /// `sink(pixels, width, height, damage)`：
    /// - `pixels`：预乘 RGBA8，stride = `width * 4`，长度 = `width * height * 4`，
    ///   **仅在 `sink` 调用期间有效**（内部缓冲可能被下一帧改写，调用方不得跨帧持有）；
    /// - `damage`：与 [`take_present_damage`](Self::take_present_damage) 同源的脏区记账——
    ///   `Some(空)`=本帧无变化（应跳过提交）、`Some(rects)`=局部提交、`None`=全量提交。
    ///
    /// 默认实现退化为「借一块临时 RGBA 缓冲调 `render_to_buffer_rgba` 再回调」：语义等价、
    /// 只是没有省下那次拷贝；内部持有 RGBA 像素图的渲染器（tiny-skia）应覆写它。
    fn present_rgba(&mut self, sink: &mut dyn FnMut(&[u8], u32, u32, Option<Vec<DamageRect>>)) {
        // M12·W4：默认实现每帧分配一块全幅 RGBA（1080p 约 8MB）再走整幅拷贝。
        // 保留它以兼容第三方渲染器，但首次命中时告警一次——新增实现若未覆写，Web 呈现
        // 路径会静默吃到这笔开销（无提示、无断言）。不在 trait 里挂内部状态（会破对象安全），
        // 用函数内静态量即可。
        static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let (lw, lh) = self.get_logical_size();
        let sf = self.get_scale_factor().max(f32::MIN_POSITIVE);
        let width = (lw * sf).round().max(0.0) as u32;
        let height = (lh * sf).round().max(0.0) as u32;
        if width == 0 || height == 0 {
            // 尺寸未就绪：仍需走完光栅化/脏区记账，避免图元堆积到下一帧。
            let mut none = Vec::new();
            self.render_to_buffer_rgba(&mut none);
            sink(&none, 0, 0, self.take_present_damage());
            return;
        }
        if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            tracing::warn!(
                "Render::present_rgba 未覆写：该实现每帧多一次全幅 RGBA 分配+拷贝（{}x{}），\
                 Web 呈现路径存在额外开销；持有像素图的渲染器应覆写该方法",
                width,
                height
            );
        }
        let mut buf = vec![0u8; width as usize * height as usize * 4];
        self.render_to_buffer_rgba(&mut buf);
        let damage = self.take_present_damage();
        sink(&buf, width, height, damage);
    }

    /// 设置裁剪区域，后续绘制只在该矩形范围内可见
    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 以**逻辑浮点**坐标设置裁剪区域（语义同 [`push_clip`](Self::push_clip)，仅不截断为整数）。
    ///
    /// 供滚动条带这类「边界必须严格落在物理像素网格」的场景使用：坐标由物理整像素反除回
    /// 逻辑浮点，乘回 scale_factor 后仍是整数，裁剪遮罩按 AA 覆盖时逐像素全覆盖或全不覆盖，
    /// 不会出现半覆盖行。默认退化为整数截断（不支持浮点裁剪的渲染器保持既有行为）。
    fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.push_clip(
            x as i32,
            y as i32,
            width.max(0.0) as u32,
            height.max(0.0) as u32,
        );
    }

    /// 弹出裁剪区域，恢复之前的裁剪状态
    fn pop_clip(&mut self);

    /// 当前生效的裁剪窗（裁剪栈所有矩形的交集，逻辑像素 x/y/w/h）；未设置任何裁剪时
    /// 返回 `None`（等价于整幅画布）。供需要把自身绘制区折算为「屏幕实际可见部分」
    /// 的组件读取（如 3D 视口合成裁剪，F1）。默认 `None`：不支持裁剪查询的渲染器
    /// 保持既有行为（调用方退化为全量区域）。
    fn current_clip(&self) -> Option<(f32, f32, f32, f32)> {
        None
    }

    /// 返回自身引用的 Any 类型，用于向下转型
    fn as_any(&self) -> &dyn std::any::Any;

    /// 返回可变自身引用的 Any 类型，用于向下转型
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    /// 保存当前像素缓冲区为背景（用于 Overlay 渲染优化）
    fn save_background(&mut self);

    /// 恢复之前保存的背景像素缓冲区
    fn restore_background(&mut self);

    /// 是否已保存背景
    fn has_saved_background(&self) -> bool;

    /// 清除已保存的背景
    fn clear_saved_background(&mut self);

    /// 获取渲染器的逻辑尺寸（宽度, 高度）
    fn get_logical_size(&self) -> (f32, f32);

    /// 获取当前 DPI 缩放因子（物理像素 / 逻辑像素）。
    /// 组件据此把位图按物理分辨率准备，避免后端上采样导致模糊（如 Image）。
    fn get_scale_factor(&self) -> f32 {
        1.0
    }

    /// 是否支持「呈现缓冲尺寸 ≠ 渲染尺寸」的低分辨路上采样（M19·T2 `render_scale`）。
    ///
    /// 返回 true 的后端会在 [`render_to_buffer`](Self::render_to_buffer) 时把内部
    /// pixmap 按 [`set_output_size`](Self::set_output_size) 指定的尺寸**最近邻上采样**铺满
    /// 目标 buffer（并把脏矩形同步放大），因此上层可把呈现面按 OS 物理尺寸创建、
    /// 渲染面按封顶后的低分辨率创建——softbuffer 的 cg/win32 后端不会拉伸小于表面的
    /// 内容（只左上角 1:1 贴图），必须由渲染层自己铺满。
    ///
    /// 默认 `false`：上层维持「表面尺寸 == 渲染尺寸」的既有口径（GPU 直出等后端自行
    /// 按视口缩放，无需渲染层参与），行为与新增本方法前逐位一致。
    fn supports_upscale_output(&self) -> bool {
        false
    }

    /// 告知渲染层本帧目标 buffer 的物理尺寸（仅当
    /// [`supports_upscale_output`](Self::supports_upscale_output) 为 true 时上层才会调用；
    /// 与内部渲染尺寸相等时渲染层走恒等拷贝分支）。
    fn set_output_size(&mut self, _width: u32, _height: u32) {}

    /// 告知渲染器：目标 buffer 不含上一帧内容（首帧 / resize / `Buffer::age()!=1`），
    /// 本帧必须整幅拷贝并全量提交。由上层在 `render_to_buffer` 之前按需调用。
    fn force_full_damage(&mut self) {}

    /// 在 `render_to_buffer` 之后调用：返回本帧实际变化的物理像素矩形列表，供上层用
    /// `present_with_damage` 局部提交；返回 `None` 表示需全量提交（整幅变化 / 脏区过多 /
    /// 画面不可复用）。默认 `None`（不支持脏矩形的渲染器退化为全量提交）。
    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        None
    }

    /// GPU 呈现路径（wgpu 等）的 `render_to_buffer` 等价物：把缓冲图层图元光栅化进
    /// 内部像素缓冲，随后**整幅**预乘 RGBA8 像素（stride = width*4）拷入 `dst`，并完成与
    /// `render_to_buffer` 相同的脏区记账（末尾可用 [`take_present_damage`](Self::take_present_damage)
    /// 取本帧提交矩形；`Some(空)` 表示画面无变化，呈现层应跳过本帧提交）。
    ///
    /// 返回物理像素尺寸 (宽, 高)；无 CPU 像素缓冲的实现默认 `None`（呈现层据此回退）。
    fn render_to_rgba(&mut self, _dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        None
    }

    /// 把一批已**预平移**到画布局部坐标（原点 (0,0)、尺寸 `logical_w×logical_h`）的矢量
    /// 图元离屏光栅化为一张物理像素位图（见 [`StaticBitmap`]），供 Canvas 静态层缓存复用。
    ///
    /// 默认 `None`：不支持离屏捕获的后端返回 `None`，调用方（Canvas）自动回退为逐帧矢量
    /// 重绘，行为与开启缓存前完全一致（零回归）。支持的后端（tiny-skia）会覆写它。
    fn rasterize_static_bitmap(
        &mut self,
        _shapes: &[Shape],
        _logical_w: f32,
        _logical_h: f32,
    ) -> Option<StaticBitmap> {
        None
    }
}

/// 呈现表面抽象：把「渲染帧 → 屏幕」的提交从具体后端实现中解耦。
///
/// 与 [`Render`]（光栅层）正交的**呈现层**接口：桌面 / Android / Web 软渲由 core 提供
/// `SoftbufferSurface`（softbuffer 直接写窗口后备缓冲），GPU 直出由 render-wgpu 提供
/// `GpuPresent`（帧纹理 copy / swapchain 合成），iOS 由 platform-ios 提供 Metal 实现。
/// 各后端 crate 由此可实现自有呈现面而无需依赖 core（本 trait 与 `Render` 同层）。
pub trait PresentSurface: Send {
    /// 调整呈现表面到新的物理尺寸（`width`/`height` 均为 > 0 的物理像素）。
    fn resize(&mut self, width: u32, height: u32);
    /// 把 `render` 当前帧提交到屏幕：实现内部负责取回目标缓冲、按 `render` 的
    /// `force_full_damage`/`take_present_damage` 契约做局部或全量提交。
    fn present(&mut self, render: &mut dyn Render);

    /// 本表面的 [`present`](Self::present) 是否**必须在 winit 主线程**执行才能可靠上屏。
    ///
    /// 默认 `false`：softbuffer（CoreGraphics 后备缓冲）、Android（ANativeWindow）、Web 的提交
    /// 均为跨线程同步落屏，无主线程事务依赖，故事件线程 inline present 即可、行为不变。
    ///
    /// macOS `CAMetalLayer` 表面覆写为 `true`：其 `nextDrawable` 取回与 `presentsWithTransaction(true)`
    /// 的屏幕合成绑定主线程 `CATransaction` 提交。若在非主线程（如 UI 消息循环线程）inline present,
    /// 画面真正上屏会被推迟到主线程被下一个 OS 事件唤醒去 commit——表现为「点击后不动、再动一下才刷新」,
    /// 且与单次 present 的 CPU 成本无关。core 的 `Window::present` 据此在**非主线程**遇需主线程的表面时,
    /// 不在本线程提交,改置 `needs_full_present` + `request_redraw` 回投主线程 `RedrawRequested` 统一 present。
    fn requires_main_thread_present(&self) -> bool {
        false
    }
}
