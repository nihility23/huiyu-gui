//! 窗口实现模块
//! 定义了窗口属性和窗口结构体，提供窗口的创建、渲染和交互功能

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, ThreadId};
use once_cell::sync::Lazy;
use crate::common::time_compat::Instant;
use winit::window::Window as WinitWindow;
#[cfg(any(target_os = "macos", test))]
use huiyu_gui_graphics::render::DamageRect;
use huiyu_gui_graphics::render::Render;
use crate::ui::{WidgetFactory, ViewId};
use huiyu_gui_ui::tree::locate::WindowConfig;
use huiyu_gui_ui::tree::tokenizer::Component;

/// C6：只把 damage 矩形覆盖的 XRGB 像素补成不透明 BGRA。
///
/// 未脏区像素上一帧已经补过 alpha，本帧不会重写；首帧/resize 的 full damage 仍覆盖全幅。
/// 矩形越界部分钳到缓冲边界，空矩形自然跳过。
#[cfg(any(target_os = "macos", test))]
pub(crate) fn force_opaque_in_damage(buf: &mut [u32], width: u32, height: u32, damage: &[DamageRect]) {
    let w = width as usize;
    let h = height as usize;
    for r in damage {
        let x0 = (r.x as usize).min(w);
        let y0 = (r.y as usize).min(h);
        let x1 = x0.saturating_add(r.width as usize).min(w);
        let y1 = y0.saturating_add(r.height as usize).min(h);
        for y in y0..y1 {
            let row = y * w;
            for px in &mut buf[row + x0..row + x1] {
                *px |= 0xFF00_0000;
            }
        }
    }
}

/// 「render_scale 不被当前后端支持」的告警去重标记（多窗口共享，只需提示一次）。
static RENDER_SCALE_WARNED: AtomicBool = AtomicBool::new(false);

/// 已告警过的非法铺屏底色声明（进程级去重，与 `common::asset_image::WARNED_PATHS` 同口径：
/// 同一句写错的 DSL 只刷一条 warn，不因多窗口 / 多轮建窗反复刷屏）。
static CLEAR_COLOR_WARNED: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

/// 把 `Window { background-color }` 的声明解析成渲染器铺底色。
///
/// - 空串 = 未声明 → `None`（回落主题底色，旧行为逐位不变）；
/// - 可识别的纯色（`#rrggbb` / `#rrggbbaa` / 色名，含 `transparent`）→ 按其 `(r, g, b, a)` 铺底；
/// - 解不成（写错、或给了 `linear-gradient(...)`——clear color 只能是纯色）→ 去重告警后 `None`。
///
/// 色值解析复用全仓唯一的一份实现 [`crate::ui::builder::parse_color`]，不在本层另建关键字表。
fn parse_window_clear_color(raw: &str) -> Option<(u8, u8, u8, u8)> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Some(c) = crate::ui::builder::parse_color(raw) {
        return Some((c.red, c.green, c.blue, c.alpha));
    }
    if CLEAR_COLOR_WARNED.lock().map(|mut s| s.insert(raw.to_string())).unwrap_or(true) {
        tracing::warn!(
            "Window 的 background-color `{raw}` 不是可识别的纯色（支持 #rrggbb / #rrggbbaa / 色名，渐变不支持），回落主题底色"
        );
    }
    None
}

/// 取某内容视图 DSL 的 `Window` 根所声明的铺屏底色**原文**（补口）。
///
/// 存在理由：`clear_color` 过去只在建窗那一刻由**启动视图**的 `Window` 烘焙一次，而
/// `navigate_to_view_in_place` 复用同一个 OS 窗口换内容页 ⇒ 登录页（蓝底）原地切到主页后，
/// 未画控件的 padding 环仍按登录蓝铺底。本函数把「当前内容页自述的铺屏底色」读出来交给
/// [`Window::apply_window_background`]，让铺屏底色跟着页面走。
///
/// 三态口径（与「没声明就别动」的零回归要求一一对应）：
/// - `None` = 根不是 `Window`（普通内容页，如 `VLayout` 根）⇒ 没有铺屏底色可说，调用方保持窗口现值；
/// - `Some(raw)` = 根是 `Window`，`raw` 为其 `background-color` 原文；**未写时为 `""`** ⇒ 回落主题。
///
/// 只看根节点（`components.first()`）而不搜任意一层的 `Window`：与 `locate_impl` 的建窗口径一致，
/// 免得嵌套在内容里的 `Window` 片段被当成整窗底色。
pub fn in_place_window_background(components: &[Component]) -> Option<String> {
    let root = components.first().filter(|c| c.tag == "Window")?;
    Some(WindowConfig::from_component(root).background_color)
}

/// 取某视图 DSL 根 `Window` 声明的**跨窗模态**意图。
///
/// 返回 `(modal, owner)`：
/// - `modal` = 是否写了 `modal: true`（只认 `AttrValue::Bool(true)`，与 Dialog 工厂臂同口径）；
/// - `owner` = `owner: "ui/xxx"` 指名的父视图 `ui_name`，未写 / 空串 ⇒ `None`（归属回落发起窗口）。
///
/// 只看根节点，口径与 [`in_place_window_background`] 逐字一致：嵌套在内容里的 `Window` 片段
/// 不算整窗声明。根非 `Window`（普通内容页）恒返 `(false, None)` —— 模态是**顶层窗**的属性，
/// 页内要模态请用 `Dialog`。
///
/// 本函数是纯函数（不碰任何全局表），故可单测；状态与拦截在 [`crate::window::modal`]。
pub fn window_modal_decl(components: &[Component]) -> (bool, Option<String>) {
    use huiyu_gui_ui::tree::tokenizer::AttrValue;
    let Some(root) = components.first().filter(|c| c.tag == "Window") else {
        return (false, None);
    };
    let modal = matches!(root.attributes.get("modal"), Some(AttrValue::Bool(true)));
    let owner = match root.attributes.get("owner") {
        Some(AttrValue::String(s)) | Some(AttrValue::Interpolation(s)) => {
            let t = s.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        }
        _ => None,
    };
    (modal, owner)
}

/// winit 主线程 id（macOS 渲染线程死锁修复用，见 [`on_main_thread`]）。
static MAIN_THREAD_ID: std::sync::OnceLock<ThreadId> = std::sync::OnceLock::new();

/// 由平台层在 winit 主线程（建窗 / 事件循环所在线程）尽早登记主线程 id；重复调用忽略。未登记时
/// [`on_main_thread`] 恒为真，即一律走实时 winit 调用（与改动前逐字节一致，其它平台不受影响）。
pub fn register_main_thread() {
    let _ = MAIN_THREAD_ID.set(thread::current().id());
}

/// 当前线程是否 winit 主线程（未登记视为是，安全回退到既有实时行为）。
///
/// 存在理由（渲染线程死锁，实机 `sample` 坐实）：macOS 上 winit 的 `inner_size()` /
/// `scale_factor()` 会 `dispatch_sync` 回主线程执行；而 UI 渲染线程在**持有窗口 Mutex**时调用它们
/// （`RenderRequest`→`get_size`/`resize_surface`），主线程此刻正卡在 `window_event` 里等同一把窗口
/// 锁 → 主线程等锁、UI 线程等主线程执行 dispatch → ABBA 死锁，窗口冻死（表现为「进程活着却不出窗」，
/// 且因两线程交叠是概率事件而「有时出、有时不出」）。故让 macOS 的非主线程渲染路径改读主线程维护的
/// 缓存几何（`last_physical_size`/`scale_factor`），不再触发 dispatch。Windows/Linux 的 winit getter
/// 不要求主线程，行为零改动，故一切改动均以 `target_os = "macos"` 为门。
#[inline]
fn on_main_thread() -> bool {
    match MAIN_THREAD_ID.get() {
        Some(id) => *id == thread::current().id(),
        None => true,
    }
}

/// [`on_main_thread`] 的对外只读视图：供 core 其它模块（如 app 的 UI 消息处理）在调用
/// **winit 主线程专用接口**（`request_redraw` / `inner_size` / `scale_factor` / `id` 等，mac 上均
/// `dispatch_sync` 回主线程）前做门控——UI 循环线程持窗口 Mutex 时调它们会与主线程争锁构成 ABBA 死锁。
#[inline]
pub fn is_main_thread() -> bool {
    on_main_thread()
}

/// CursorEntered 兜底全量重绘的短窗去重窗长（毫秒）。默认 `200`；环境变量
/// `HYGUI_CURSOR_ENTER_DEDUP_MS` 覆盖（`0` = 关闭去重，回到逐事件放行的旧行为）。
/// OnceLock 进程内只读一次环境变量（与 `perf::enabled` 同款），热路径零开销。
pub fn cursor_enter_dedup_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| {
        huiyu_gui_common::knob::env_parsed::<u64>("HYGUI_CURSOR_ENTER_DEDUP_MS").unwrap_or(200)
    })
}

/// 窗口项类型别名（Arc 包装的 winit 窗口）
type WindowItem = Arc<WinitWindow>;

/// 呈现表面抽象已上移至 graphics（与 `Render` 同层，供各后端 crate 自行实现，见
/// `huiyu_gui_graphics::PresentSurface`）；此处重导出保持
/// `crate::window::window::PresentSurface` 旧路径可用。
pub use huiyu_gui_graphics::PresentSurface;
use huiyu_gui_graphics::render::StreamSurface;

/// softbuffer 呈现表面（桌面 / Web）。iOS 目标下不编译（无 softbuffer 后端）；
/// Android 也不用它——由 `huiyu-gui-platform-android` 的 `AndroidSurface` 直写
/// `ANativeWindow` 缓冲（其 android 后端每帧强制整幅 + 全幅分配 + 逐字节重排，见该模块注释）。
#[cfg(not(target_os = "ios"))]
pub struct SoftbufferSurface {
    surface: softbuffer::Surface<WindowItem, WindowItem>,
}

#[cfg(not(target_os = "ios"))]
impl SoftbufferSurface {
    /// 由 winit 窗口构建（内部创建并即时丢弃 `softbuffer::Context`，与旧内联建法一致）。
    /// 错误类型擦除为 `String`（softbuffer 的 `InitError` 为私有泛型，不便外露）；调用方 unwrap 即可。
    pub fn new(window: WindowItem) -> Result<Self, String> {
        let ctx = softbuffer::Context::new(window.clone()).map_err(|e| format!("{e:?}"))?;
        let surface = softbuffer::Surface::new(&ctx, window).map_err(|e| format!("{e:?}"))?;
        Ok(Self { surface })
    }
}

#[cfg(not(target_os = "ios"))]
impl PresentSurface for SoftbufferSurface {
    fn resize(&mut self, width: u32, height: u32) {
        use std::num::NonZeroU32;
        if let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height)) {
            let _ = self.surface.resize(w, h);
        }
    }

    fn present(&mut self, render: &mut dyn Render) {
        use std::num::NonZeroU32;
        // 分相计时（upload 侧）：buffer_mut（取回后备缓冲，mac 上含 softbuffer
        // 内部整幅分配/拷贝的摊销）与 submit（present_with_damage/present，mac cg 后端
        // 实测忽略脏区整幅上传）分开计。render_to_buffer 自身的 raster/copy 两相在其内部计。
        // HYGUI_PERF 门控：把 present 拆成 buffer_mut / raster_copy / submit 三段落 INFO，
        // 定位单次交互帧 ~30ms 究竟卡在「取缓冲等待」「CPU 光栅+像素重排」还是「OS 上传提交」——
        // 三者只有 raster_copy 随 render_scale 降低而 shrink，据此决定 C3 降载手段是否对症。
        let perf_on = crate::common::perf::enabled();
        let wait_start = Instant::now();
        let mut buffer = self.surface.buffer_mut().unwrap();
        let t_bm = Instant::now();
        let wait_us = (t_bm - wait_start).as_micros() as f64;
        // buffer 不含上一帧内容（首帧 / resize / age()!=1）时，无法只更新脏区，
        // 告知渲染层本帧整幅拷贝并全量提交。
        if buffer.age() != 1 {
            render.force_full_damage();
        }
        render.render_to_buffer(buffer.as_mut());
        let t_rtc = Instant::now();
        let bw = buffer.width().get();
        let bh = buffer.height().get();
        let submit_start = Instant::now();

        // D5 插桩：本帧提交决策与脏区规模。`full` = 全量提交；`<n>rects/<px>px` = 局部提交
        // 的矩形数与 clamp 后总面积（判定「包围盒假全量」占比、为滚动平移立项提供数据）。
        let mut damage_field = String::from("full");
        match render.take_present_damage() {
            // 局部提交：只上传本帧变化的矩形（clamp 到 buffer 边界，丢弃空/越界矩形）。
            Some(rects) => {
                let mut dmg_area_px: u64 = 0;
                let srs: Vec<softbuffer::Rect> = rects
                    .iter()
                    .filter_map(|r| {
                        let x = r.x.min(bw);
                        let y = r.y.min(bh);
                        let w = r.width.min(bw - x);
                        let h = r.height.min(bh - y);
                        dmg_area_px += u64::from(w) * u64::from(h);
                        Some(softbuffer::Rect {
                            x,
                            y,
                            width: NonZeroU32::new(w)?,
                            height: NonZeroU32::new(h)?,
                        })
                    })
                    .collect();
                if !srs.is_empty() {
                    damage_field = format!("{}rects/{}px", srs.len(), dmg_area_px);
                    buffer.present_with_damage(&srs).unwrap();
                }
            }
            // 全量提交（整幅变化 / 脏区过多 / 画面不可复用）。
            None => {
                buffer.present().unwrap();
            }
        }
        if perf_on {
            let end = Instant::now();
            // raster_copy 是 render_to_buffer 的整体耗时，里面混着 CPU 光栅与像素重排两件
            // 成本不同的事。渲染器若做了分相计时，一并上报 raster= / swizzle= 两栏，
            // 让业务方一眼看出该优化并行光栅还是提交；未做分相的渲染器报 0，不影响原有栏位。
            let (raster_us, swizzle_us) = render.last_render_phases_us().unwrap_or((0.0, 0.0));
            crate::common::perf::mark(
                "present.surface",
                (end - wait_start).as_micros(),
                &format!(
                    "buffer_mut={}us,raster_copy={}us,submit={}us,raster={}us,swizzle={}us,damage={},buf={}x{}",
                    (t_bm - wait_start).as_micros(),
                    (t_rtc - t_bm).as_micros(),
                    (end - submit_start).as_micros(),
                    raster_us as u64,
                    swizzle_us as u64,
                    damage_field,
                    bw,
                    bh,
                ),
            );
        }
        tracing::debug!(
            "surface cost: buffer_mut {:.3} us, submit {:.3} us, buffer {}x{}",
            wait_us,
            submit_start.elapsed().as_micros() as f64,
            bw, bh
        );
    }
}

/// C3「性能档」启动覆盖：环境变量 `HYGUI_RENDER_SCALE` 指定初始渲染分辨率封顶系数
/// （仅 `(0, 4]` 生效；未设/越界/web(wasm) 无 env 能力时回退入参 `default`）。
///
/// 定位：present 的主要耗时经插桩证实落在 `render_to_buffer` 的 raster_copy 段
/// （实测 `buffer_mut≈0us / raster_copy≈34ms / submit≈2ms @2560×1680`），而该段的 CPU
/// 光栅像素数随 `render_scale` 二次方 shrink。桌面 handler 建窗时读取本值作为初始
/// `render_scale`，即可在不改 DSL、不触碰输入坐标口径（仍用真 `scale_factor`）的前提下
/// 压低重载交互帧的 present 延迟。运行期亦可经 `global_api::set_*_render_scale` 动态切换。
pub fn startup_render_scale(default: f32) -> f32 {
    static CACHED: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let override_val = *CACHED.get_or_init(|| {
        huiyu_gui_common::knob::env_parsed::<f32>("HYGUI_RENDER_SCALE")
            .filter(|r| *r > 0.0 && *r <= 4.0)
    });
    match override_val {
        Some(r) => {
            tracing::info!("HYGUI_RENDER_SCALE={r} 生效（性能档：覆盖 render_scale 初值 {default}）");
            r
        }
        None => default,
    }
}

/// 创建窗口的呈现表面（各平台建窗处的唯一入口）。
///
/// 无 feature `render-wgpu` 时（桌面默认 tiny-skia / Web 软渲）恒为
/// [`SoftbufferSurface`]（softbuffer 直接写窗口后备缓冲）；iOS 与 Android 不走此入口
/// （前者由 platform-ios 提供 Metal 实现，后者由 platform-android 提供 `AndroidSurface`）。
///
/// feature `render-wgpu`（GPU 光栅 + GPU 直出，桌面）：呈现面与渲染器**必须共享同一
/// [`GpuContext`](huiyu_gui_render_wgpu::GpuContext)**（跨 device 纹理 copy 非法），故不在此
/// 单独构造——改由 [`create_window_parts`] 在该 feature 下协同装配二者。此入口在该组合下被
/// 桌面站点绕开，若误调即 `panic` 提示（其它平台不会开 `render-wgpu`，永不至此）。
pub fn create_present_surface(window: WindowItem, width: u32, height: u32) -> Box<dyn PresentSurface> {
    #[cfg(target_os = "ios")]
    {
        let _ = (window, width, height);
        panic!("ios 的呈现表面由 platform-ios 提供，不走 core 工厂");
    }
    #[cfg(all(feature = "render-wgpu", not(target_os = "ios"), any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (window, width, height);
        panic!("render-wgpu 的呈现面须与渲染器共享 GpuContext，请用 create_window_parts");
    }
    // macOS（非 render-wgpu 的 CPU 软渲默认档，N3）：优先 Metal `CAMetalLayer` 呈现后端，
    // 绕开 softbuffer CG 后端每帧整幅 CGImage 重建 + WindowServer 整层重解码的 ~25ms submit 地板。
    // 构造失败（无 Metal 设备 / 非主线程 / 取层失败）或经环境变量 `HYGUI_SURFACE=softbuffer`
    // 显式回退时，落回既有 [`SoftbufferSurface`]（纯增量、可回退）。
    #[cfg(target_os = "macos")]
    #[cfg(not(all(feature = "render-wgpu", any(windows, target_os = "macos", target_os = "linux"))))]
    {
        // softbuffer 自行感知尺寸，宽高不参与创建。
        let _ = (width, height);
        let force_softbuffer = huiyu_gui_common::knob::env_raw("HYGUI_SURFACE")
            .map_or(false, |v| v.trim().eq_ignore_ascii_case("softbuffer"));
        if force_softbuffer {
            return Box::new(
                SoftbufferSurface::new(window).expect("SoftbufferSurface 创建失败"),
            );
        }
        match crate::window::mac_surface::MacSurface::new(window.clone()) {
            Ok(surface) => {
                tracing::info!("mac 呈现后端：Metal(CAMetalLayer)（N3；HYGUI_SURFACE=softbuffer 可回退）");
                Box::new(surface)
            }
            Err(e) => {
                tracing::warn!("mac Metal 表面构建失败，回退 softbuffer：{e}");
                Box::new(
                    SoftbufferSurface::new(window).expect("SoftbufferSurface 创建失败"),
                )
            }
        }
    }
    // Windows / Linux（非 render-wgpu 软渲）：恒 [`SoftbufferSurface`]（行为不变）。
    #[cfg(not(any(target_os = "ios", target_os = "macos")))]
    #[cfg(not(all(feature = "render-wgpu", any(windows, target_os = "macos", target_os = "linux"))))]
    {
        // softbuffer 自行感知尺寸，宽高不参与创建。
        let _ = (width, height);
        Box::new(
            SoftbufferSurface::new(window).expect("SoftbufferSurface 创建失败"),
        )
    }
}

/// 创建窗口的渲染器（各平台建窗 / resize 重建处的唯一入口）。
///
/// 与 [`create_present_surface`]（呈现层）正交的**光栅层**选择点：由 feature `render-wgpu`
/// （用户侧经门面 feature `wgpu` 开启）决定装配哪个 `Render` 实现：
/// - **默认关** → [`TinySkiaRender`](huiyu_gui_render_tiny_skia)（CPU 软渲，行为不变）；
/// - **开启** → GPU 光栅后端 [`WgpuRender`](huiyu_gui_render_wgpu::WgpuRender)。
///
/// 另有 `render-vello-cpu`（用户侧经门面 feature `vello-cpu` 开启）：纯 CPU 的 vello 后端
/// [`VelloCpuRender`](huiyu_gui_render_vello_cpu::VelloCpuRender)，与 tiny-skia 同为软渲、
/// 复用同一份 softbuffer 呈现面，只替换光栅化实现。
///
/// 同 [`create_present_surface`]：单开 `render-wgpu` 时渲染器需与呈现面共享 `GpuContext`，
/// 不在此单独构造（改由 [`create_window_parts`]），误调即 `panic` 提示。
///
/// **装配优先级**：`render-vello-cpu` → `tiny-skia`。vello 排前是因为它**只能**靠用户显式开启
/// （门面各平台 feature 必然连带 tiny-skia，若让 tiny-skia 抢先，`vello-cpu` 永远拿不到）；
/// 它不改变任何既有构建——未开该 feature 时分支不参与编译，`tiny-skia` 仍是默认行为。
/// 双开（Web 经门面 `web`+`tiny-skia` 组合，core 连带 render-wgpu+软渲能力）时仍构
/// TinySkiaRender——Web 软渲回退分支（platform-web handler `soft` 路径）调本函数取光栅器，
/// GPU 呈现代码已在其 cfg 块外不参与。
pub fn create_render(width: u32, height: u32) -> Box<dyn Render> {
    #[cfg(feature = "render-vello-cpu")]
    {
        Box::new(huiyu_gui_render_vello_cpu::VelloCpuRender::new(width, height))
    }
    #[cfg(all(feature = "tiny-skia", not(feature = "render-vello-cpu")))]
    {
        Box::new(huiyu_gui_render_tiny_skia::TinySkiaRender::new(width, height))
    }
    #[cfg(all(
        feature = "render-wgpu",
        not(feature = "tiny-skia"),
        not(feature = "render-vello-cpu")
    ))]
    {
        let _ = (width, height);
        panic!("render-wgpu 的渲染器须与呈现面共享 GpuContext，请用 create_window_parts");
    }
    #[cfg(not(any(
        feature = "tiny-skia",
        feature = "render-vello-cpu",
        feature = "render-wgpu"
    )))]
    {
        let _ = (width, height);
        panic!("无渲染器可用：需开启 feature `tiny-skia`、`render-vello-cpu` 或 `render-wgpu`（择一）");
    }
}

/// 桌面建窗的统一装配入口：一次返回 `(render, surface)`。
///
/// 存在的意义是把「光栅器 + 呈现面」的装配决策收敛到单一入口，使桌面 handler 无需
/// feature-gate 也能在两种后端间切换：
/// - 默认（非 `render-wgpu`）：`create_render`（tiny-skia）+ `create_present_surface`（softbuffer）；
/// - 开 `render-wgpu`：转发 render-wgpu 的
/// [`create_gpu_window_parts`](huiyu_gui_render_wgpu::window_parts::create_gpu_window_parts)
/// （GPU 光栅 + GPU 直出，渲染器与呈现面共享 `GpuContext`）。建窗装配逻辑已随呈现层
/// 外迁 render-wgpu；本函数是薄壳、不触 wgpu 类型（`Arc<WinitWindow>` 经 rwh blanket 满足
/// 其泛型窗口句柄界）。
///
/// 调用点拿到 render 后仍自行 `set_scale_factor` / `set_window_id`（dyn Trait 自带方法）。
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
pub fn create_window_parts(
    window: WindowItem,
    width: u32,
    height: u32,
) -> (Box<dyn Render>, Box<dyn PresentSurface>) {
    #[cfg(feature = "render-wgpu")]
    {
        huiyu_gui_render_wgpu::window_parts::create_gpu_window_parts(window, width, height)
    }
    #[cfg(not(feature = "render-wgpu"))]
    {
        let render = create_render(width, height);
        let surface = create_present_surface(window, width, height);
        (render, surface)
    }
}

/// 移动端（Android / iOS）GPU 直出建窗薄壳：开 `render-wgpu` 时供各平台 handler 一次取回
/// 共享 `GpuContext` 的 (render, present)。
///
/// 与桌面 [`create_window_parts`] 的关键差异：移动端 **CPU 路径**的呈现面（platform-android 的
/// `AndroidSurface` / platform-ios 的 `MetalSurface`）由各平台成员自持、core 无法构造，故 CPU 半边
/// 不走任何 core 入口（handler 仍 `create_render` + 自建 surface）；这里只暴露 GPU 半边——开
/// `render-wgpu` 时 handler 改调本工厂，转发 render-wgpu 的 [`create_gpu_window_parts`]（与桌面
/// GPU 路径同源），`window`（[`WindowItem`] = `Arc<winit::Window>`）经 rwh blanket 满足其泛型句柄界。
/// 调用点拿到 render 后仍自行 `set_scale_factor`。
#[cfg(any(target_os = "android", target_os = "ios"))]
#[cfg(feature = "render-wgpu")]
pub fn create_gpu_window_parts_mobile(
    window: WindowItem,
    width: u32,
    height: u32,
) -> (Box<dyn Render>, Box<dyn PresentSurface>) {
    huiyu_gui_render_wgpu::window_parts::create_gpu_window_parts(window, width, height)
}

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
    /// 窗口层级（对齐 winit `WindowLevel`）：`normal`（默认）/ `always-on-top` / `always-on-bottom`。
    /// `normal` 时由旧 `always_on_top` bool 兜底，零回归。winit 0.30.13 无 Floating / 自定义层级档。
    pub window_level: String,
    /// 打开显示形式：`normal`（默认）/ `centered` / `maximized` / `fullscreen` / `minimized`。
    /// `normal` 时由旧 `maximized`/`fullscreen` bool 兜底，零回归。
    pub display_mode: String,
    /// 窗口图标资源路径（标题栏 / 任务栏图标）。空表示使用系统默认图标。
    pub icon: String,
    /// DSL `Window { background-color }` 解析出的**铺屏底色** `(r, g, b, a)`；`None` = 未声明或非法。
    ///
    /// 渲染器的 clear color 过去恒取主题 `background_color`，DSL 写了这条
    /// 属性既不被读取也不告警 ⇒ 想钉死整幅底色（登录页 / 引导页 / 全屏大图）没有原生表达。
    /// 现在「声明优先、主题兜底」，跟主题的既有行为只在没写这条属性时保留。
    ///
    /// 在建窗属性装配期就解析（而不是每帧）：`Window::sync_theme_clear_color` 挂在 draw/resize
    /// 热路径上，而颜色解析要跑字符串处理。alpha < 255 只在 `transparent: true` 的窗上才有意义。
    pub clear_color: Option<(u8, u8, u8, u8)>,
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
            window_level: "normal".to_string(),
            display_mode: "normal".to_string(),
            icon: String::new(),
            clear_color: None,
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
            window_level: config.window_level.clone(),
            display_mode: config.display_mode.clone(),
            icon: config.icon.clone(),
            clear_color: parse_window_clear_color(&config.background_color),
        }
    }
}


/// 窗口结构体
/// 封装了 winit 窗口、渲染表面和渲染器，提供完整的窗口功能
pub struct Window{
    /// winit 窗口实例
    pub winit_window: WindowItem,
    /// 建窗时（winit 主线程）缓存的窗口 id（= `winit_window.id()`）。
    ///
    /// 存在理由（同源）：macOS 上 winit `Window::id()` 取 `windowNumber` 会
    /// `dispatch_sync` 回主线程执行。若 UI 渲染线程在**持有窗口 Mutex**时调用它
    /// （`present` 的 mac Metal「回投主线程」路径需据此定位窗口），主线程此刻正卡在
    /// `window_event` 里等同一把窗口锁 → ABBA 死锁（进程活着却卡死/不出窗）。id 建窗后
    /// 恒定不变，故建窗时在主线程取一次缓存，`get_id()` 直返缓存、永不再触碰 winit。
    pub id: u64,
    /// 呈现表面（软缓冲 / Metal 等平台实现，见 [`PresentSurface`]）
    pub surface: Box<dyn PresentSurface>,
    /// 渲染器实例
    pub render: Box<dyn Render>,
    /// 窗口属性配置
    pub window_attr: WindowAttr,
    /// 关联的视图 ID（可选）
    pub view_id: Option<ViewId>,
    /// 缩放因子（DPI 缩放）
    pub scale_factor: f32,
    /// 渲染分辨率缩放比（相对 OS 物理像素）。默认 `1.0`：桌面/Android/iOS 不写它时，
    /// 呈现缓冲尺寸 = OS `inner_size()`、`set_scale_factor` 乘数 = `scale_factor*1.0`，
    /// 与既有行为逐像素完全一致（零回归）。
    /// 桌面经 DSL 窗口属性 `render-scale` 或 `global_api::set_*_render_scale`
    /// 设成 `0<r<1` 时：**呈现面仍按 OS 物理尺寸**，只有渲染面（pixmap）与设备缩放被封顶，
    /// 低分辨帧由渲染层在拷入 buffer 时最近邻上采样铺满（softbuffer 的 cg/win32 后端
    /// 不会拉伸小于表面的内容，只左上角 1:1 贴图，故必须由渲染层铺满）——光栅与
    /// 拷贝像素数按 `r²` 下降，代价是高分屏文字略软。
    /// Web 端据此**封顶高分屏 backing store**：设成 `min(dpr, CAP)/dpr`，把 tiny-skia
    /// 光栅化与 canvas 上传的物理像素数按比例降下来（单线程下光栅化是耗时大头），
    /// 代价是高 DPI 屏文字略软。输入坐标换算仍用真 `scale_factor`，与本字段无关。
    pub render_scale: f32,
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
    /// 上一次「CursorEntered 兜底全量重绘」的发起时刻（M102 T1.1.3 短窗去重）。
    ///
    /// 背景：CursorEntered 补偿的语义是「屏幕后备面可能被 OS 丢弃时的低频兜底」，但
    /// 光标进/出抖动会把它放大成持续全帧重绘（clear + 整树重建 + 整幅提交，实测
    /// ~26ms/帧 @ 37fps）——典型如真实光标不在客户区时逐条到达的合成 WM_MOUSEMOVE：
    /// 每条消息 winit 判「进入」发 CursorEntered，TrackMouseEvent 随即发现真实光标
    /// 不在客户区补发 WM_MOUSELEAVE，下一条消息再来一轮 entered→leave 循环。
    /// 桌面 handler 在短窗内直接跳过置位，窗长从上次实际放行时刻计（跳过不续期），
    /// 持续抖动下仍以 ≤1/窗 的频率放行兜底画面；`needs_full_redraw` 在途时同样跳过
    ///（RedrawRequested 会消费既有置位）。Occluded(false)/Focused(true)（屏幕面确实
    /// 被丢弃，真·低频）不做去重、保持逐事件放行，恢复显示路径零行为变化。
    /// 窗长由 [`cursor_enter_dedup_ms`] 提供，`HYGUI_CURSOR_ENTER_DEDUP_MS=0` 一键回退。
    pub cursor_enter_full_redraw_at: Option<Instant>,
    /// 待处理的 resize 请求（逻辑宽、逻辑高、scale_factor）。
    ///
    /// 桌面平台 resize 去抖用：`WindowEvent::Resized` 只把**最新尺寸**写入此槽并请求重绘，
    /// 真正的整树重排 + draw 延后到 `RedrawRequested` 消费本槽时做一次——最大化/拖拽动画期间
    /// 连续多次 Resized 因此被合并，避免每帧全树重建 + 反复清空重烘焙画布（治性能成因1）。
    /// 非桌面平台不读写此槽（保持直接处理 Resized 的既有行为）。
    pub pending_resize: Option<(f32, f32, f32)>,
    /// 建窗时缓存的 **HWND**（Windows；其它平台恒 0）。
    ///
    /// 存在理由：跨屏 DPI 切换瞬间 `winit_window.window_handle()` 会短暂返回 Err，此时若
    /// 回退到 `inner_size()` 会拿到被 DPI 虚拟化的半尺寸（实测 3840×2034 客户区 → 1920×1017），
    /// 于是整帧按半分辨率渲染再被 DWM 2× 拉伸 → 文字发虚。顶层窗口句柄生命周期内不变，
    /// 建窗时取一次即可让 `physical_client_size()` 始终走 OS 真值。
    pub hwnd: isize,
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
    
    /// 窗口客户区的**真实物理像素尺寸**（OS 口径，Windows 下直取 `GetClientRect`）。
    ///
    /// 为什么不能只用 winit `inner_size()`（实测回归）：winit 0.30.13 在跨屏切换 DPI
    /// （主屏 200% → 扩展屏 100%）后尺寸缓存滞后，实测在 3840×2034 客户区上返回
    /// 1920×1017（正好一半）。按它建缓冲会让 pixmap 只有客户区一半，present 时被 DWM
    /// 2× 拉伸——即用户反馈的「扩展屏上文字渲染发虚」。此处以 OS 客户区为唯一真源，
    /// 取不到句柄 / 非 Windows 时回退 winit，行为与改动前一致。
    pub fn physical_client_size(&self) -> (u32, u32) {
        #[cfg(target_os = "windows")]
        {
            // 优先用建窗时缓存的 HWND：运行期 window_handle() 在跨屏 DPI 切换瞬间会失败，
            // 一旦失败就只能回退到被虚拟化的 inner_size()（半尺寸）→ 文字发虚。
            let hwnd = if self.hwnd != 0 {
                self.hwnd
            } else {
                crate::common::win_client::hwnd_of(&self.winit_window)
            };
            if let Some((w, h)) = crate::common::win_client::client_size(hwnd) {
                return (w, h);
            }
        }
        let s = self.winit_window.inner_size();
        (s.width, s.height)
    }

    /// 当前生效的设备缩放（OS 缩放 × render_scale 封顶），供尺寸换算复用。
    #[inline]
    fn effective_scale(&self) -> f32 {
        if self.scale_factor > 0.01 {
            self.scale_factor
        } else {
            self.winit_window.scale_factor() as f32
        }
    }

    /// 获取窗口逻辑尺寸（考虑缩放因子）
    /// 
    /// # 返回值
    /// 返回 (宽度, 高度) 元组
    pub fn get_size(&self) -> (u32, u32) {
        // macOS：非主线程（UI 渲染线程）禁调 winit `inner_size()`/`scale_factor()`（会 dispatch 回
        // 主线程、与主线程争窗口锁死锁，见 [`on_main_thread`]），改用主线程维护的缓存几何。主线程 /
        // 其它平台维持实时调用不变。缓存物理尺寸 ÷ 缓存 scale 即逻辑尺寸，与实时算法等价。
        if cfg!(target_os = "macos") && !on_main_thread() {
            let sf = self.effective_scale().max(0.01);
            let (w, h) = self.last_physical_size;
            return ((w as f32 / sf) as u32, (h as f32 / sf) as u32);
        }
        // 物理尺寸取 OS 真值（见 physical_client_size 注释），缩放取框架维护的 scale_factor
        // （平台层在跨屏时已用 GetDpiForWindow 校正，比 winit 的陈旧值可靠）。
        let (pw, ph) = self.physical_client_size();
        let sf = self.effective_scale().max(0.01);
        ((pw as f32 / sf) as u32, (ph as f32 / sf) as u32)
    }

    /// 按组件自述的光标形状设置平台光标（分隔条悬停/拖拽→ col/row-resize）。
    ///
    /// 去重由调用方（[`WidgetRegistry::take_cursor_change`](crate::component::widget::widget_trait::WidgetRegistry::take_cursor_change)）
    /// 负责，本方法只在意图**变化**时被调；光标属 OS 窗口层职责，与呈现表面/渲染器无关，
    /// 故直穿 winit（Web 目标下 winit 将其译为 canvas 的 CSS cursor）。
    pub fn set_cursor_shape(&mut self, shape: crate::operation::cursor::CursorShape) {
        self.winit_window.set_cursor(winit::window::Cursor::from(shape.to_winit_icon()));
    }

    /// 把**物理像素**光标矩形下发给 winit，设定 OS 输入法候选窗位置
    /// （修「组字时候选框不随光标走」）。
    ///
    /// 线程口径与 [`Window::set_cursor_shape`] 完全一致：winit 的 `set_ime_cursor_area` 走
    /// `maybe_queue_on_main`（**非阻塞投递**，不像 `inner_size`/`scale_factor`/`id` 那样
    /// `dispatch_sync` 回主线程），故在 UI 循环线程持窗口 Mutex 时调用同样安全，不构成 ABBA 死锁。
    /// 坐标换算：逻辑像素 × `scale_factor` → 物理像素（与全仓输入坐标同一 DPI 口径）。
    pub fn set_ime_cursor_area_physical(&self, x: i32, y: i32, w: u32, h: u32) {
        self.winit_window.set_ime_cursor_area(
            winit::dpi::PhysicalPosition::new(x, y),
            winit::dpi::PhysicalSize::new(w.max(1), h.max(1)),
        );
    }

    pub fn draw(&mut self){
        // 窗口最小化 / 不可见时，OS 客户区尺寸为 0x0：此时 resize_surface 的
        // `NonZeroU32::new(width).unwrap()` 与 present 的 `buffer_mut().unwrap()` 都会 panic
        // （典型回归：任务栏最小化时 OS 先把窗口移出屏幕触发 Moved → 强制全量 draw() → 崩溃）。
        // 故此处直接跳过、且不复位 needs_full_redraw，待窗口恢复可见、尺寸有效后由下一次
        // RedrawRequested（恢复显示必然伴随）补画，兼顾防崩与画面完整。
        let (pw, ph) = self.physical_client_size();
        if self.winit_window.is_minimized().unwrap_or(false) || pw == 0 || ph == 0 {
            return;
        }
        self.sync_theme_clear_color();
        // HYGUI_PERF 门控分段计时：prep(resize+clear) / tree(整树重绘) / overlay 合成 / present 提交。
        // 门关时 t_* 全为 None，除几次分支与 Option 写入外零开销（Instant::now 不被调用）。
        let perf_on = crate::common::perf::enabled();
        let t0 = perf_on.then(Instant::now);
        self.resize_surface();
        // 整帧即将重建，旧背景快照随之作废：先清除（与 render_dirty_window 全量分支同语义），
        // 否则后续 overlay 帧 restore_background 会回滚到陈旧画面。
        self.render.clear_saved_background();
        self.render.clear();
        // 锁序 window→widget_registry：draw() 的调用方（主线程 RedrawRequested）已持本窗口锁。
        let widget_registry = self
            .view_id
            .and_then(|view_id| WidgetFactory::get_widget_registry_sync(view_id));
        let t1 = perf_on.then(Instant::now);
        if let Some(view_id) = self.view_id {
            if let Some(registry) = &widget_registry {
                let registry = registry.lock().unwrap();
                registry.update_scroll_offsets(self.render.as_mut());
            }
            WidgetFactory::render_tree_for_view_sync(self.render.as_mut(), view_id);
            // 内容层之后叠加常驻层（Rail）：其布局已在与内容不相交的左侧条带，天然互不覆盖。
            // 门控：按「本窗 × 内容界面」查保留策略，不显示则跳过叠加。本函数由调用方持着窗口锁
            // 进来，故只能直用建窗缓存的 `self.id`（反查窗口表会重入同一把锁⇒自死锁）。
            let window_id = self.id;
            WidgetFactory::render_persistent_tree_sync(self.render.as_mut(), Some(window_id), view_id);
        }
        let t2 = perf_on.then(Instant::now);
        // Overlay 合成（与 render_dirty_window 全量分支对齐）：SpeedDial 等常驻浮层的
        // Widget::render 为空实现（浮层范式），其像素仅靠 save_background→render_overlays
        // 合成上屏。此前本函数缺此步，任何 needs_full_redraw 帧（鼠标移入/焦点恢复/
        // 遮挡恢复/resize）都会抹掉浮层且不重画，与相邻带 overlay 的脏渲染帧交替即表现为
        // 「悬浮按钮鼠标滑动一闪一闪、滚动直接消失」。
        // 注意：render_tree 只把图元缓冲进 layers 未落 pixmap，必须先 flush 再 save，
        // 否则快照到 clear 后纯色底，后续 restore 会导致整页黑屏。
        if let Some(registry) = &widget_registry {
            let registry = registry.lock().unwrap();
            // 整页末尾统一合成徽标标记：rail 无裁剪整带重绘会盖掉溢出进条带的徽标标记，
            // 在 flush/save/overlay 之前按主树收集表补画一次标记，令其压回内容与 rail 之上。
            registry.render_badge_marks(self.render.as_mut());
            if registry.has_overlay() {
                self.render.flush_shapes();
                registry.save_background_smart(self.render.as_mut());
                registry.render_overlays(self.render.as_mut());
            }
            if registry.has_notifications() {
                registry.render_notifications(self.render.as_mut());
            }
        }
        let t3 = perf_on.then(Instant::now);
        self.present();
        let t4 = perf_on.then(Instant::now);
        if let (Some(t0), Some(t1), Some(t2), Some(t3), Some(t4)) = (t0, t1, t2, t3, t4) {
            crate::common::perf::mark(
                "window.draw",
                (t4 - t0).as_micros(),
                &format!(
                    "prep={}us,tree={}us,overlay={}us,present={}us,size={}x{}",
                    (t1 - t0).as_micros(),
                    (t2 - t1).as_micros(),
                    (t3 - t2).as_micros(),
                    (t4 - t3).as_micros(),
                    pw,
                    ph,
                ),
            );
        }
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
        let (pw, ph) = self.physical_client_size();
        if self.winit_window.is_minimized().unwrap_or(false) || pw == 0 || ph == 0 {
            return;
        }
        self.render.force_full_damage();
        self.present();
        self.needs_full_present = false;
    }

    /// 呈现渲染缓冲区到屏幕
    ///
    /// 线程口径：表面 `requires_main_thread_present()` 为真才需回投主线程（当前仅 mac Metal 在
    /// `HYGUI_METAL_XACT=1` 回退档下如此）；默认 MacSurface 走 `presentsWithTransaction(false)`，
    /// 任意线程 present 即时上屏，UI 循环线程直接提交、主线程零参与（softbuffer / 其它平台同）。
    pub fn present(&mut self){
        // mac Metal 事件路径回投主线程：MacSurface 的 nextDrawable + presentsWithTransaction 提交与
        // 主线程 CATransaction 绑定，必须在主线程执行才即时上屏。点击/事件的重绘跑在专用
        // huiyu-ui-loop 线程（handle_ui_message→render_dirty_window→本方法），此处 inline present 会把
        // 真正上屏推迟到主线程被下一个 OS 事件唤醒——表现为「点击后画面不动、再动一下才刷新」，且与
        // 单次 present 的 CPU 成本无关（帧本身很便宜）。故非主线程遇需主线程的表面时不在本线程提交，
        // 只置 needs_full_present 并**非阻塞**唤醒主线程，交由主线程 user_event→republish_existing 在
        // 正确线程 force_full_damage + present 落屏（与窗口 Moved 复用同一 republish 通道）。
        // ⚠ 本分支在**持有本窗口 Mutex**（render_dirty_window 的 `let mut win = window.lock()`）时执行，
        // 故路径上任何 winit 主线程专用接口都会 dispatch_sync 回主线程、与主线程争锁构成 ABBA 死锁
        // （首帧后冻住、没有窗口，违反  铁律）。据此本分支严格只用：
        //   ① `self.get_id()` —— 现直返建窗缓存的 `id` 字段，不再触碰 `winit_window.id()`（后者 mac 上
        //      会取 windowNumber 同步派发回主线程，正是上一版残留死锁点）；
        //   ② `Application::republish_window` —— 仅 `event_loop_proxy.send_event`，非阻塞、线程安全
        //      （与 close_window/drag_window 同源）。
        // softbuffer / 其它表面 requires_main_thread_present()==false，不进此分支，行为逐字节不变；
        // 主线程自身（draw / republish / RedrawRequested 增量）on_main_thread()==true，照常 inline present。
        if !on_main_thread() && self.surface.requires_main_thread_present() {
            self.needs_full_present = true;
            let window_id = self.get_id();
            crate::app::app::Application::republish_window(window_id);
            return;
        }
        let start_time = Instant::now();
        // 提交逻辑（取回缓冲、脏矩形局部/全量提交）内聚于具体呈现表面实现，
        // 使 core 与 softbuffer/Metal 解耦（见 [`PresentSurface`]）。
        self.surface.present(self.render.as_mut());
        let end_time = start_time.elapsed();
        tracing::debug!("present cost {:.3} us", end_time.as_micros() as f64);
    }

    /// 本窗呈现面的**流层注册表**（高频视频 / 摄像头帧绕过 UI 光栅通道的第二条上屏路）。
    ///
    /// 只有支持它的呈现面返回 `Some`（当前 = 桌面 / Web 的 wgpu 直出 `GpuPresent`）；softbuffer、
    /// Metal、Android 返回 `None`，调用方据此回退到 `Surface` 组件通路即可，**不必**分平台写分支。
    ///
    /// 用法与注意（完整口径见 `huiyu-gui-render-wgpu` 的 `stream` 模块头）：
    /// ```ignore
    /// if let Some(hub) = app.stream_surface() {
    ///     let layer = hub.acquire_layer("camera", false);   // 同 id 幂等复用
    ///     // 采集/解码线程里：layer.push_frame(&rgba, w, h); layer.set_rect(x, y, lw, lh);
    ///     //                          然后 app.request_redraw_dirty() 唤醒一次 present
    /// }
    /// ```
    /// 交帧后必须自己唤醒重绘（`Application::request_redraw_dirty`）——框架**不会**因为层里有新
    /// 数据而自行攒出一次唤醒（层里没定时器、也不持事件循环句柄）；但唤醒之后不必担心零脏早退，
    /// 见 [`Window::stream_has_pending`]。
    pub fn stream_hub(&self) -> Option<Arc<dyn StreamSurface>> {
        self.surface.stream_hub()
    }

    /// 本窗呈现面的流层是否有「本帧必须提交」的理由（新帧到达 / 显示矩形变化）。
    ///
    /// 存在的唯一理由：[`Application::render_dirty_window`] 的**零脏早退**。那条早退是为「鼠标划过
    /// 静止页面不空转重绘」而存在的正常路径，可它只看 UI 组件脏位——若层里有新视频帧而 UI 一个字
    /// 没变，早退会把 present 一起吃掉，表现为**静止页面上的视频定格**（正是独立呈现面要解决的问题）。
    /// 故渲染门在判定「能不能return」时额外问这一句。
    ///
    /// 不支持流层的表面（softbuffer / Metal / Android / Web 软渲）恒 `false` ⇒ 渲染门逐位不变、
    /// 零回归；wgpu 面走 `GpuPresent` 覆写的本地快路（不 clone Arc）。
    #[inline]
    pub fn stream_has_pending(&self) -> bool {
        self.surface.stream_has_pending()
    }

    /// 把渲染器铺底底色同步为「DSL `Window { background-color }` → 主题窗口背景色」（见 `Render::set_clear_color`）。
    ///
    /// 未绘制像素（无背景容器（如根 VLayout）的透明 padding 环、wrap_content 根
    /// 未铺满窗口的剩余区）以此色填充：渲染器默认硬编码近黑深灰，与浅色主题设计
    /// 格格不入，最大化/新增区域暴露时表现为「间断黑色背景」。每次全量绘制/重建
    /// 表面前同步一次，运行时切换主题（rose/light/dark）也能随下一帧自动跟随。
    ///
    /// 现在改为「DSL 显式声明优先，未声明/非法才回落主题」——
    /// 否则多主题下业务想钉死整幅底色（登录页、引导页、全屏大图）就没有原生表达，
    /// 只能把底色改写在包裹整页的容器上。解析已在 [`WindowAttr::from_window_config`] 完成，
    /// 本函数每帧只做一次数值分支。
    pub fn sync_theme_clear_color(&mut self) {
        let (r, g, b, a) = match self.window_attr.clear_color {
            Some(c) => c,
            None => {
                let bg = crate::theme::get_theme().background_color;
                (bg.red, bg.green, bg.blue, bg.alpha)
            }
        };
        self.render.set_clear_color(r, g, b, a);
    }

    /// 原地导航后把铺屏底色换成**新内容视图**声明的 `Window { background-color }`（补口）。
    ///
    /// 与 [`Window::sync_theme_clear_color`] 的分工：那个函数每帧按 [`WindowAttr::clear_color`] 铺底、
    /// 不解析字符串；本函数只在建窗属性里改那一份解析结果（解析一次、热路径零成本），改完立刻铺一次，
    /// 免得等到下一帧全量分支才跟随（导航帧本身就带 present，不必多推一次重绘）。
    ///
    /// `raw` 为空串 = 新页面没写这条属性 ⇒ 回到「主题兜底」（与从未声明过逐位一致）；非法色值
    /// 由 [`parse_window_clear_color`] 去重告警后同样回落主题，不静默、也不 panic。
    pub fn apply_window_background(&mut self, raw: &str) {
        let parsed = parse_window_clear_color(raw);
        if parsed == self.window_attr.clear_color {
            // 底色没变（同页反复导航 / 两页写同一色）：不碰渲染器，零开销零回归。
            return;
        }
        self.window_attr.clear_color = parsed;
        self.sync_theme_clear_color();
    }

    /// 最大化/拖拽 resize 动画的「过渡帧跟尺」：把呈现表面与 pixmap 调到 OS 当前
    /// 窗口尺寸，旧内容像素原位保留、新暴露条带以主题底色填充后立即提交。
    ///
    /// 动画期间 OS 每帧都在放大窗口，而表面要到 RedrawRequested 的去抖整树重建
    /// 末尾才由 draw()→resize_surface() 重建；重建完成前旧表面小于窗口，未被覆盖
    /// 区域经合成器上屏为纯黑（「最大化过渡黑边」）。在每次 WindowEvent::Resized
    /// 调用本方法，以 O(一次位图拷贝) 的代价让表面即时跟尺，过渡帧呈现「旧内容 +
    /// 主题色延伸」；昂贵的整树重建仍走既有去抖路径不变。
    pub fn sync_surface_transition(&mut self) {
        let (pw, ph) = self.physical_client_size();
        if self.winit_window.is_minimized().unwrap_or(false) || pw == 0 || ph == 0 {
            return;
        }
        let size = winit::dpi::PhysicalSize::new(pw, ph);
        if self.last_physical_size == (size.width, size.height) {
            // 表面已跟到该尺寸（重复 Resized / 刚画过），不重复铺面提交
            return;
        }
        self.last_physical_size = (size.width, size.height);
        // 过渡帧也要按 render_scale 封顶。此前这里完全不封顶，而 macOS 启动即发
        // 一次 `Resized(2160x1440)`，于是 `resize_surface` 刚设好的低分辨率渲染面被整体
        // 还原成全物理尺寸 + 原始 scale_factor（实测：DSL 写 `render-scale: 0.5` 后
        // pixmap 仍是 2160x1440，三相数据与 1.0 档逐位相同，封顶收益归零）。
        let (ow, oh, sw, sh) = self.surface_render_sizes(size.width, size.height);
        self.surface.resize(ow, oh);
        self.render.set_output_size(ow, oh);
        self.sync_theme_clear_color();
        self.render.resize_preserving(sw, sh);
        self.render.set_scale_factor(self.render_device_scale());
        self.present();
    }

    /// 呈现面 / 渲染面的统一尺寸口径，`resize_surface` 与 `sync_surface_transition` 共用
    /// （两条路径口径不一致时，后者会把前者的封顶整体还原）。
    ///
    /// 返回 `(呈现宽, 呈现高, 渲染宽, 渲染高)`：
    /// - 渲染层支持上采样（tiny-skia）→ 呈现面恒 OS 物理尺寸，渲染面按 `render_scale` 封顶；
    /// - 不支持（GPU 直出 / canvas / 移动端 surface）→ 两者同为封顶尺寸（既有口径）。
    #[inline]
    fn surface_render_sizes(&self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let (sw, sh) = self.scaled_render_size(width, height);
        if self.render.supports_upscale_output() {
            (width, height, sw, sh)
        } else {
            if (self.render_scale_eff() - 1.0).abs() > f32::EPSILON && !RENDER_SCALE_WARNED.swap(true, Ordering::Relaxed) {
                tracing::warn!(
                    "render_scale={} 但当前渲染后端不支持上采样输出，呈现面将随之缩小（仅 tiny-skia 支持封顶+上采样）",
                    self.render_scale_eff()
                );
            }
            (sw, sh, sw, sh)
        }
    }

    /// 生效的渲染缩放封顶系数：非法值（<=0，含 `Default` 派生的 0.0）一律退化为 1.0，
    /// 保证 `set_scale_factor` 永不被乘成 0（否则整个画面塌缩到一个像素）。
    #[inline]
    pub fn render_scale_eff(&self) -> f32 {
        if self.render_scale > 0.0 { self.render_scale } else { 1.0 }
    }

    /// 渲染层应使用的**设备缩放**（OS `scale_factor` × `render_scale` 封顶系数）。
    /// 平台 handler 在 DPI 变化（Moved / Resized / ScaleFactorChanged）时改写渲染层缩放
    /// 必须走本方法，否则会把 `resize_surface` 设好的封顶乘数抹掉（实测坑）。
    #[inline]
    pub fn render_device_scale(&self) -> f32 {
        self.scale_factor * self.render_scale_eff()
    }

    /// 物理尺寸 → 封顶后的渲染尺寸。系数为 1.0 时恒等返回（桌面默认路径逐位不变、零回归）。
    #[inline]
    fn scaled_render_size(&self, width: u32, height: u32) -> (u32, u32) {
        let rs = self.render_scale_eff();
        if (rs - 1.0).abs() > f32::EPSILON {
            (
                ((width as f32 * rs).round() as u32).max(1),
                ((height as f32 * rs).round() as u32).max(1),
            )
        } else {
            (width, height)
        }
    }

    pub fn resize_surface(&mut self){
        // macOS 非主线程走缓存物理尺寸（避免 winit `inner_size()` dispatch 回主线程死锁，见
        // [`on_main_thread`]）；主线程 / 其它平台维持实时 `inner_size()` 不变。缓存由主线程在
        // Resized→sync_surface_transition、draw→resize_surface 时持续刷新，故对 UI 线程始终有效。
        let physical_size = if cfg!(target_os = "macos") && !on_main_thread() {
            let (w, h) = self.last_physical_size;
            winit::dpi::PhysicalSize::new(w, h)
        } else {
            {
                let (w, h) = self.physical_client_size();
                winit::dpi::PhysicalSize::new(w, h)
            }
        };
        let (mut width, mut height) = (physical_size.width, physical_size.height);
        if width == 0 || height == 0 {
            // wasm 首帧前 / 桌面极端时序下 inner_size 可能为 0×0：沿用上一次有效尺寸，
            // 而非解包 0 导致 panic；尺寸恢复后由后续 resize 纠正。
            (width, height) = self.last_physical_size;
        } else {
            self.last_physical_size = (width, height);
        }
        if width == 0 || height == 0 {
            tracing::warn!("resize_surface: 无有效尺寸，跳过本次 resize");
            return;
        }
    
        // 按 render_scale 封顶渲染分辨率（默认 1.0 → sw/sh 恒等 width/height，桌面零变化）。
        // last_physical_size 仍保存 OS 原始物理尺寸，供 0 尺寸回退与 transition 变化检测用。
        // 与 `sync_surface_transition` 共用 `surface_render_sizes`，避免两条路径对封顶口径不一致。
        let (ow, oh, sw, sh) = self.surface_render_sizes(width, height);

        self.surface.resize(ow, oh);
        self.render.set_output_size(ow, oh);
        self.render.resize(sw, sh);
        self.render.set_scale_factor(self.render_device_scale());
        self.sync_theme_clear_color();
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
        // 直返建窗时缓存的 id（见 `Window::id` 字段注释）：绝不可改回 `self.winit_window.id()`——
        // 后者在 macOS 上会 dispatch_sync 回主线程，被 UI 线程持窗口锁调用时即构成 ABBA 死锁。
        self.id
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

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

    /// 走真词法拿 `Window` 节点的配置（裸写 `#rrggbb` 由词法给出 `AttrValue::Color`、加引号给出
    /// `AttrValue::String`）：只测其一会漏掉「读取口改了、词法形态没对上」这类假绿。
    fn window_cfg(src: &str) -> WindowConfig {
        let comps = parse_layout(src);
        let win = comps.iter().find(|c| c.tag == "Window").expect("应有 Window 节点");
        WindowConfig::from_component(win)
    }

    ///  补口：原地导航要换的铺屏底色**只看根 `Window`**。
    ///
    /// 根非 `Window`（普通内容页）必须返 `None` 而不是 `Some("")` —— 后者会让一个本来没资格
    /// 谈铺屏底色的页面把窗口底色抹回主题兜底，属对既有页面的静默回归。
    #[test]
    fn in_place_window_background_reads_only_root_window() {
        let declared = parse_layout(r#"Window { title: "登录" background-color: #1e5eb8 }"#);
        assert_eq!(in_place_window_background(&declared).as_deref(), Some("#1e5eb8"));

        // 写了 Window 但没写底色 ⇒ 空串（而非 None）：调用方据此回落主题，与从未声明过逐位一致
        let undeclared = parse_layout("Window { title: \"主页\" width: 800px height: 600px }");
        assert_eq!(in_place_window_background(&undeclared).as_deref(), Some(""));

        let page = parse_layout("VLayout { width: match_parent height: match_parent }");
        assert_eq!(in_place_window_background(&page), None, "根非 Window ⇒ 无铺屏底色可说");

        // 嵌套在内容里的 Window 片段不算整窗底色（与 locate_impl 的建窗口径一致）
        let nested = parse_layout("VLayout { Window { background-color: #ff0000 } }");
        assert_eq!(in_place_window_background(&nested), None);

        assert_eq!(in_place_window_background(&[]), None, "空组件树不得 panic");
    }

    /// `Window { modal: true, owner: "ui/xxx" }` 不再静默无效。
    ///
    /// 钉住三件事：① 只认根 `Window`（嵌套片段 / 普通内容页不算）；② `modal` 只认布尔真
    /// （写 `modal: false` 与没写逐位等价，零回归）；③ `owner` 空串归一为 `None`。
    #[test]
    fn window_modal_decl_reads_root_only() {
        let both = parse_layout(r#"Window { title: "确认" modal: true owner: "ui/main" }"#);
        assert_eq!(window_modal_decl(&both), (true, Some("ui/main".to_string())));

        let only_modal = parse_layout("Window { modal: true }");
        assert_eq!(window_modal_decl(&only_modal), (true, None));

        // 没写 / 写 false / 写非布尔 ⇒ 一律非模态（既有顶层窗逐字不变）
        assert_eq!(window_modal_decl(&parse_layout("Window { title: \"主窗\" }")), (false, None));
        assert_eq!(window_modal_decl(&parse_layout("Window { modal: false }")), (false, None));
        assert_eq!(window_modal_decl(&parse_layout(r#"Window { modal: "true" }"#)), (false, None));

        // owner 空串 / 纯空白 ⇒ None（而不是 Some("") 去反查一个空名）
        assert_eq!(window_modal_decl(&parse_layout(r#"Window { modal: true owner: "  " }"#)), (true, None));

        // 根非 Window：页内要模态得用 Dialog，不得把内容页当成模态窗
        assert_eq!(window_modal_decl(&parse_layout("VLayout { modal: true }")), (false, None));
        // 嵌套在内容里的 Window 片段不算整窗声明
        assert_eq!(window_modal_decl(&parse_layout("VLayout { Window { modal: true } }")), (false, None));
        assert_eq!(window_modal_decl(&[]), (false, None), "空组件树不得 panic");
    }

    /// `Window { background-color }` 不再静默无效 —— 声明应流到 clear color。
    #[test]
    fn dsl_window_background_color_reaches_clear_color() {
        for src in [
            r#"Window { title: "登录" width: 400px height: 300px background-color: #1e5eb8 }"#,
            r##"Window { title: "登录" width: 400px height: 300px background-color: "#1e5eb8" }"##,
        ] {
            let cfg = window_cfg(src);
            assert_eq!(cfg.background_color, "#1e5eb8", "两种引号写法都应收下底色");
            assert_eq!(
                WindowAttr::from_window_config(&cfg).clear_color,
                Some((30, 94, 184, 255)),
                "声明的底色应解析成 clear color"
            );
        }
        // 下划线写法同样可读（与 `min_width` / `window_level` 那几支同口径）。词法的 Ident 字符类
        // 不含 `_`，故 `.ui` 文本里的 `background_color` 会被切成两段；这条路主要来自程序化构造的 Component。
        let mut comp = Component::new("Window".to_string());
        comp.attributes.insert("background_color".to_string(), AttrValue::String("red".to_string()));
        let cfg = WindowConfig::from_component(&comp);
        assert_eq!(WindowAttr::from_window_config(&cfg).clear_color, Some((255, 0, 0, 255)));
    }

    /// 没写这条属性时不得凭空产生底色（回落主题，旧行为逐位不变）。
    #[test]
    fn c6_opaque_fixup_touches_only_damage_rects() {
        let mut buf = vec![0x0011_2233u32; 12];
        let damage = [
            DamageRect { x: 1, y: 0, width: 2, height: 1 },
            DamageRect { x: 0, y: 1, width: 1, height: 1 },
            DamageRect { x: 99, y: 99, width: 5, height: 5 },
        ];
        force_opaque_in_damage(&mut buf, 4, 3, &damage);
        assert_eq!(buf[0], 0x0011_2233);
        assert_eq!(buf[1], 0xFF11_2233);
        assert_eq!(buf[2], 0xFF11_2233);
        assert_eq!(buf[3], 0x0011_2233);
        assert_eq!(buf[4], 0xFF11_2233);
        assert_eq!(buf[5], 0x0011_2233);
    }

    #[test]
    #[ignore]
    fn c6_opaque_damage_bench() {
        const W: u32 = 1920;
        const H: u32 = 1080;
        let mut full = vec![0x0011_2233u32; (W * H) as usize];
        let mut partial = full.clone();
        let damage = [DamageRect { x: 20, y: 20, width: 320, height: 240 }];
        let n = 300;
        let t0 = Instant::now();
        for _ in 0..n {
            for px in &mut full { *px |= 0xFF00_0000; }
            std::hint::black_box(&full);
        }
        let full_us = t0.elapsed().as_secs_f64() * 1e6 / n as f64;
        let t1 = Instant::now();
        for _ in 0..n {
            force_opaque_in_damage(&mut partial, W, H, &damage);
            std::hint::black_box(&partial);
        }
        let partial_us = t1.elapsed().as_secs_f64() * 1e6 / n as f64;
        println!("==> C6 alpha fixup: full {full_us:.1} -> damage {partial_us:.1} us ({:+.1}%), damage=320x240", (partial_us - full_us) * 100.0 / full_us);
    }

    #[test]
    fn absent_background_color_keeps_theme_fallback() {
        let cfg = window_cfg(r#"Window { title: "主窗" width: 400px height: 300px }"#);
        assert!(cfg.background_color.is_empty(), "未声明时不应带底色");
        assert_eq!(WindowAttr::from_window_config(&cfg).clear_color, None);
        assert_eq!(WindowAttr::new().clear_color, None, "默认构造也不得带底色");
    }

    /// 解析器本体：空/非法/渐变都回落主题，色名与 8 位十六进制（带 alpha）照收。
    #[test]
    fn clear_color_parsing_edges() {
        assert_eq!(parse_window_clear_color(""), None);
        assert_eq!(parse_window_clear_color("   "), None);
        assert_eq!(parse_window_clear_color("#1e5eb8"), Some((30, 94, 184, 255)));
        assert_eq!(parse_window_clear_color("#1e5eb800"), Some((30, 94, 184, 0)));
        assert_eq!(parse_window_clear_color("red"), Some((255, 0, 0, 255)));
        assert_eq!(parse_window_clear_color("transparent"), Some((0, 0, 0, 0)));
        // 渐变不是纯色：clear color 只能给单色 → 回落主题（而不是把整串当色名静默丢掉）
        assert_eq!(parse_window_clear_color("linear-gradient(to right, #ffffff, #000000)"), None);
        assert_eq!(parse_window_clear_color("#zxcvxz"), None);

        // 去重集合只登记非法值：合法值与空串不得进入
        let warned = CLEAR_COLOR_WARNED.lock().unwrap();
        assert!(!warned.contains(""));
        assert!(!warned.contains("#1e5eb8"));
        assert!(warned.contains("#zxcvxz"), "非法声明应登记以便后续去重告警");
    }
}
