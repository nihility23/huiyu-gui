use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_ui::tree::locate::LayoutResult;
use crate::event::{EventType, Event, Shortcut};
use crate::component::widget::common::MessageType;

/// C3 总开关：恒开（原 `HYGUI_C3_HOVER_CLIP` 环境变量通道已固化删除）。
pub fn c3_hover_clip_enabled() -> bool {
    true
}

/// 拖拽命中条目：`(索引, 文本, 屏幕矩形)`。
pub type DragItemHit = (usize, String, (f32, f32, f32, f32));
/// 宿主下钻命中：`(widget id, 指针, 坐标折算偏移)`。
pub type InnerDragHit = (u64, WidgetPtr, (f32, f32));
/// 宿主下钻按 id 查找结果：`(子件指针, 坐标折算偏移)`。
pub type InnerFindHit = (WidgetPtr, (f32, f32));
/// 对齐辅助线层状态：`(视口, 辅助线列表)`。
pub type GuideLinesState = ((f32, f32, f32, f32), Vec<(GuideAxis, f32)>);
/// 属性动画变更条目：`(目标视图, 实体名, 属性, 值, 动画 id, 是否完成, 完成回调)`。
pub type PropChange = (String, Option<String>, crate::component::widget::property_animation::AnimatableProperty, f32, u64, bool, Option<String>);
/// DnD 拖起条目：`(索引, 文本, 屏幕矩形, 类型擦除载荷)`。
pub type DndDragItemHit = (usize, String, (f32, f32, f32, f32), Option<Box<dyn std::any::Any + Send + Sync>>);
/// DnD 落点候选：`(索引, 距离, 屏幕矩形)`。
pub type DndDropCandidate = (usize, f32, (f32, f32, f32, f32));
/// Tree 展开/选中态快照：`(组件 id, 展开路径列表, 选中路径)`。
pub type TreeStateSnapshot = (u64, Vec<Vec<usize>>, Option<Vec<usize>>);
pub type ClickCallback = Box<dyn FnMut() + Send>;

/// Overlay 层渲染回调类型
/// 接收 &mut dyn Render，在所有普通组件渲染完成后调用
pub type OverlayRenderFn = Box<dyn Fn(&mut dyn Render) + Send>;

/// Overlay 层点击检测回调类型
/// 接收鼠标坐标 (x, y)，返回 true 表示点击命中了 Overlay 内容
pub type OverlayClickFn = Box<dyn Fn(f32, f32) -> bool + Send>;

/// Overlay 层条目
///
/// 弹框/下拉等需要覆盖兄弟节点的内容注册为 Overlay 条目，
/// 在所有普通组件渲染完成后统一渲染，保证始终在最上层。
pub struct OverlayEntry {
    /// 关联的源组件 ID（用于注销时匹配）
    pub source_id: u64,
    /// 渲染回调
    pub render_fn: OverlayRenderFn,
    /// 点击检测回调
    pub click_fn: OverlayClickFn,
    /// Overlay 区域的边界（用于脏渲染时判断重叠）
    pub bounds: (f32, f32, f32, f32), // (x, y, width, height)
}

/// **装饰型 Overlay 的边界判定**：`bounds` 宽或高 ≤ 0 的条目视为「只画不拦」的装饰层。
///
/// 用途：应用侧需要在最上层画一块**没有交互区域**的图形（设计器的选中框与 8 向把手）时，
/// 既想要 Overlay 的「永远盖在兄弟节点之上、且不参与预览渲染主路径」，又不能像弹层那样吞掉
/// 基础层输入。普通 Overlay 有两处拦截——`click_in_overlay_bounds`（bounds 内的点击不传播）与
/// `has_blocking_overlay`（mousemove 清除基础层 hover 并早退，连带 mousedrag 不再派发），
/// 零面积 bounds 让前者天然落空，本判定让后者与「Tooltip 悬停穿透」同等处理。
pub fn is_decorative_overlay_bounds(bounds: (f32, f32, f32, f32)) -> bool {
    bounds.2 <= 0.0 || bounds.3 <= 0.0
}

///  拖拽幽灵影像（Ghost）：拖拽进行中跟随光标，预览被拖起项。
/// 仅在 `DragCoordinator` 处于 Active 时由 [`WidgetRegistry::render_overlays`] 绘制。
///
/// 两种形态（优先前者）：
/// - **真快照**：起拖瞬间经 [`Render::peek_region`] 从已光栅化帧回读被拖项的现实像素，随光标
///   blit。所见即所得——被 ScrollView 裁掉的半行、圆角、图标、选中底色全都原样跟着走；
/// - **样式化卡片**：无快照时（GPU 后端无 CPU 像素图、区域取不到、测试里没有渲染器）回落
///   「半透明底 + 主色左条 + 行文本」的合成卡片，保证任何 `draggable` 源起拖都有影像。
pub struct DragGhost {
    /// 幽灵宽（取源行矩形宽，卡片形态用）
    pub w: f32,
    /// 幽灵高（取源行矩形高，卡片形态用）
    pub h: f32,
    /// 预览文本（行显示值，卡片形态用）
    pub label: String,
    /// 当前光标窗口坐标（幽灵左上角从此偏移）
    pub cursor: (f32, f32),
    /// 被拖项的真实像素快照（`None` = 回落卡片形态）
    pub snapshot: Option<GhostSnapshot>,
}

/// 一次拖拽的像素快照产物（预乘 RGBA8，物理像素分辨率）。
pub struct GhostSnapshot {
    /// 位图宽（物理像素）
    pub width: u32,
    /// 位图高（物理像素）
    pub height: u32,
    /// 预乘 RGBA8 像素（stride = `width * 4`）
    pub rgba: std::sync::Arc<Vec<u8>>,
    /// 采集时的伸缩因子：把物理像素还原成逻辑显示尺寸，HiDPI 下即 1:1 清晰不模糊
    pub scale: f32,
}

impl DragGhost {
    /// 幽灵显示尺寸（逻辑像素）：有快照按「物理尺寸 / 采集伸缩因子」还原原样，
    /// 无快照退化为「行宽（封顶 240）× 行高（18~48）」。
    pub fn size(&self) -> (f32, f32) {
        match &self.snapshot {
            Some(s) if s.scale > 0.0 && s.width > 0 && s.height > 0 => {
                (s.width as f32 / s.scale, s.height as f32 / s.scale)
            }
            _ => (self.w.clamp(60.0, 240.0), self.h.clamp(18.0, 48.0)),
        }
    }

    /// 幽灵落位矩形 `(x, y, w, h)`（窗口坐标）：起于光标右下 12px，并夹进窗口内——
    /// 右缘/下缘越界时改贴到光标左上，绝不把影像推出窗口外（此前 `window_width_clamp`
    /// 恒返回 `f32::MAX/2.0`，右边界从未真正夹过，拖到窗口右侧就只剩一条边）。
    /// `win_w`/`win_h` ≤ 0 视为尺寸未知，只保证非负。
    pub fn rect(&self, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
        let (gw, gh) = self.size();
        let mut gx = self.cursor.0 + 12.0;
        let mut gy = self.cursor.1 + 12.0;
        if win_w > 0.0 && gx + gw + 2.0 > win_w {
            gx = (self.cursor.0 - gw - 12.0).max(2.0);
        }
        if win_h > 0.0 && gy + gh + 2.0 > win_h {
            gy = (self.cursor.1 - gh - 12.0).max(2.0);
        }
        (gx.max(0.0), gy.max(0.0), gw, gh)
    }

    /// 幽灵需要覆盖的画面区域（含暗影底衬的一圈外扩），供 Overlay 背景快照取用。
    ///
    /// 必须与实际绘制像素严格对齐：快照区域小了，下一帧 `restore_background` 擦不干净
    /// 上一格幽灵， cursor 轨迹上会拖出一条残影带。
    pub fn coverage(&self, win_w: f32, win_h: f32) -> (f32, f32, f32, f32) {
        let (gx, gy, gw, gh) = self.rect(win_w, win_h);
        (gx - 2.0, gy - 2.0, gw + 4.0, gh + 4.0)
    }

    /// 在 Overlay 层绘制幽灵：有快照按原尺寸 blit 真实像素，否则画合成卡片。
    pub fn render(&self, render: &mut dyn Render, win_w: f32, win_h: f32) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::basic_shape::text::Text;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::font::Font;

        let theme = crate::theme::get_theme();
        let (gx, gy, gw, gh) = self.rect(win_w, win_h);

        if let Some(snap) = &self.snapshot {
            // 底衬一层半透明暗影把影像从画面里「托起来」：快照与其下方内容常常近似
            //（重排同一个列表），没有边界就看不出正拖到哪。
            let shade = Color::rgba(0, 0, 0, 70);
            let shade_rect = Rectangle::new((gx - 2.0) as i32, (gy - 2.0) as i32, (gw + 4.0) as i32, (gh + 4.0) as i32);
            let shade_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(shade)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(shade_rect, shade_attr)));
            let img = huiyu_gui_graphics::basic_shape::image_data::ImageData::new_premultiplied(
                std::sync::Arc::clone(&snap.rgba),
                snap.width,
                snap.height,
                gx,
                gy,
                gw,
                gh,
            );
            render.draw_shape(Shape::Image(img));
            return;
        }

        // 半透明底（主题 surface 色 + alpha）
        let bg = Color::rgba(theme.surface_color.red, theme.surface_color.green, theme.surface_color.blue, 200);
        let bg_rect = Rectangle::new(gx as i32, gy as i32, gw as i32, gh as i32);
        let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));

        // 主色左边条
        let strip = Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 220);
        let strip_rect = Rectangle::new(gx as i32, gy as i32, 4, gh as i32);
        let strip_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(strip)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(strip_rect, strip_attr)));

        // 预览文本
        if !self.label.is_empty() {
            let ts = 13.0;
            let ty = gy + (gh - ts) / 2.0;
            let txt = Text::new((gx + 10.0) as i32, ty as i32, self.label.clone())
                .with_font(Font::new(theme.font_family.clone(), ts));
            let fg = Color::rgba(theme.on_surface_color.red, theme.on_surface_color.green, theme.on_surface_color.blue, 230);
            let tattr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fg)));
            render.draw_shape(Shape::Text(ShapeAttr(txt, tattr)));
        }
    }
}

/// P1-6 绘制拖放指示层：`ghost=false` 画整条插入线，`ghost=true` 画半透明候选框 + 主色描边。
fn render_drop_indicator(render: &mut dyn Render, rect: (f32, f32, f32, f32), style: DropIndicatorStyle) {
    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::color_style::ColorStyle;

    let theme = crate::theme::get_theme();
    let (x, y, w, h) = rect;
    let (iw, ih) = (w.max(1.0) as i32, h.max(1.0) as i32);
    let primary = (theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue);
    let fill = if let Some((r, g, b, a)) = style.color { Color::rgba(r, g, b, a) } else {
        let a = if style.ghost { 60 } else { 235 };
        Color::rgba(primary.0, primary.1, primary.2, a)
    };
    let fill_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(fill)));
    render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x as i32, y as i32, iw, ih), fill_attr)));
    if style.ghost {
        // 候选框描边：四条 2px 实色边（颜色取自定义色或主题主色）。
        let (br, bg, bb) = match style.color {
            Some((r, g, b, _)) => (r, g, b),
            None => primary,
        };
        let border = Color::rgba(br, bg, bb, 220);
        let t = 2i32;
        for (bx, by, bw, bh) in [
            (x as i32, y as i32, iw, t),
            (x as i32, y as i32 + ih - t, iw, t),
            (x as i32, y as i32, t, ih),
            (x as i32 + iw - t, y as i32, t, ih),
        ] {
            let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(bx, by, bw.max(1), bh.max(1)), attr)));
        }
    }
}

/// 拖拽幽灵 Overlay 条目的**保留源 id**。
///
/// 选它而不是复用某个组件 id：真实组件 id 由 `COMPONENT_ID_COUNTER` 低位递增，合成快捷键 id 由
/// `GLOBAL_SHORTCUT_ID_COUNTER` 自 `0x0000_FFFF_FFFF_FFFF` 递减，两路都够不到 `u64::MAX`。
/// 保留 id 让幽灵条目不会与任何组件自身的浮层（Select 面板等）在 `register_overlay` 的
/// 按 id 去重里相互顶掉。
pub const DRAG_GHOST_OVERLAY_ID: u64 = u64::MAX;

/// 该 Overlay 条目是否为「拖拽幽灵层」——它对输入判定必须完全透明。
///
/// 拖拽期间光标恒压在幽灵自己身上：一旦让它参与四处拦截（`has_blocking_overlay` /
/// `mouse_in_overlay` / `click_in_overlay_bounds` / `overlay_hit_test`），基础层立刻收不到
/// mousemove/mousedrag，落点高亮、插入线与 `@drop` 全部失效。注册进 Overlay 层只为借两条现成
/// 能力——渲染门会把 `render_overlays` 跑起来（无浮层的普通行拖拽本来根本不走该路径），
/// 以及 `save_background_regions` 按幽灵矩形快照干净底图、供下一帧擦掉上一格影像。
pub fn is_drag_ghost_overlay(source_id: u64) -> bool {
    source_id == DRAG_GHOST_OVERLAY_ID
}

/// P1-6 框架内建**拖放指示层**（插入线 / 半透明 ghost 候选框）的保留源 id。
///
/// 取 `u64::MAX - 1`：组件 id 自低位递增、合成快捷键自 `0x0000_FFFF_FFFF_FFFF` 递减，
/// 与拖拽幽灵层（`u64::MAX`）同样绝无碰撞。
pub const DROP_INDICATOR_OVERLAY_ID: u64 = u64::MAX - 1;

/// 该 Overlay 条目是否为「框架内建拖放指示层」——对四处输入判定必须完全透明（只画不拦）。
///
/// 语义同 [`is_drag_ghost_overlay`]：指示线/ghost 只是装饰图形，不能截走拖拽自身的
/// mousemove/mousedrag 或落点组件的点击/右键；保留真实 bounds 只为让
/// `save_background_smart` 能按指示区域快照干净底图、旧指示线被正确擦除。
pub fn is_drop_indicator_overlay(source_id: u64) -> bool {
    source_id == DROP_INDICATOR_OVERLAY_ID
}

/// P1-6 拖放指示层样式（供 [`WidgetRegistry::set_drop_indicator`] 使用）。
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(Default)]
pub struct DropIndicatorStyle {
    /// `false` = 细插入线（整条着色）；`true` = 半透明候选框（ghost 底）。
    pub ghost: bool,
    /// 自定义颜色 RGBA；`None` = 主题主色（插入线 alpha 235 / ghost 底 alpha 60）。
    pub color: Option<(u8, u8, u8, u8)>,
}


/// P2-8 框架内建**辅助线层**（拖拽吸附参考线）的保留源 id。
///
/// 取 `u64::MAX - 2`（幽灵层 `u64::MAX`、拖放指示层 `u64::MAX - 1` 之下），与真实组件 id
/// 及合成快捷键 id 都不碰撞。
pub const GUIDE_LINES_OVERLAY_ID: u64 = u64::MAX - 2;

/// 该 Overlay 条目是否为「框架内建辅助线层」——对四处输入判定必须完全透明（只画不拦）。
pub fn is_guide_lines_overlay(source_id: u64) -> bool {
    source_id == GUIDE_LINES_OVERLAY_ID
}

/// P2-8 辅助线方向：`Vertical` 画在 `x = pos`，`Horizontal` 画在 `y = pos`。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuideAxis {
    Vertical,
    Horizontal,
}

/// P2-8 辅助线样式（供 [`WidgetRegistry::set_guide_lines`] 使用）。
#[derive(Clone, Copy, Debug, PartialEq)]
#[derive(Default)]
pub struct GuideLineStyle {
    /// 自定义颜色 RGBA；`None` = 主题主色（alpha 190）。
    pub color: Option<(u8, u8, u8, u8)>,
}


/// P2-8 绘制辅助线层：在 `viewport` 范围内按 `(方向, 坐标)` 画 1px 细线。
fn render_guide_lines(
    render: &mut dyn Render,
    lines: Vec<(GuideAxis, f32)>,
    viewport: (f32, f32, f32, f32),
    style: GuideLineStyle,
) {
    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::color_style::ColorStyle;

    let theme = crate::theme::get_theme();
    let (vx, vy, vw, vh) = viewport;
    let color = match style.color {
        Some((r, g, b, a)) => Color::rgba(r, g, b, a),
        None => Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 190),
    };
    let attr = || DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
    for (axis, pos) in lines {
        if !pos.is_finite() {
            continue;
        }
        let (x, y, w, h) = match axis {
            GuideAxis::Vertical => (pos - 0.5, vy, 1.0, vh.max(1.0)),
            GuideAxis::Horizontal => (vx, pos - 0.5, vw.max(1.0), 1.0),
        };
        let iw = (w.round() as i32).max(1);
        let ih = (h.round() as i32).max(1);
        render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x as i32, y as i32, iw, ih), attr())));
    }
}


/// 独立的通知 Overlay（不依赖 UI 声明的 Notification widget）
/// 通过 App::notification() 全局 API 触发
pub struct NotificationOverlay {
    /// 唯一 ID
    pub id: u64,
    /// 通知标题
    pub title: String,
    /// 通知内容
    pub message: String,
    /// 消息类型
    pub message_type: MessageType,
    /// 显示时间戳
    pub show_time: crate::common::time_compat::Instant,
    /// 自动关闭延迟（毫秒）
    pub duration_ms: u64,
    /// 淡出进度（0.0=完全可见，1.0=完全透明）
    pub fade_out_progress: f32,
    /// 是否正在淡出
    pub is_fading_out: bool,
    /// 淡出动画持续时间（毫秒）
    pub fade_out_duration_ms: u64,
    /// 通知位置
    pub position: crate::component::widget::notification::NotificationPosition,
    /// 通知宽度
    pub width: f32,
    /// 通知高度
    pub height: f32,
    /// 通知距离窗口边缘的间距
    pub margin: f32,
}

impl NotificationOverlay {
    /// 获取当前透明度
    pub fn get_opacity(&self) -> f32 {
        1.0 - self.fade_out_progress
    }

    /// 开始淡出动画
    pub fn start_fade_out(&mut self) {
        self.is_fading_out = true;
        self.fade_out_progress = 0.0;
    }

    /// 更新通知状态，返回 true 表示通知已完全消失
    pub fn update(&mut self) -> bool {
        // 到时间直接消失，不做淡出动画
        if self.duration_ms > 0
            && crate::common::time_compat::Instant::now() >= self.show_time + std::time::Duration::from_millis(self.duration_ms) {
                return true;
            }

        false
    }

    /// 根据位置和窗口尺寸计算通知的实际显示坐标
    pub fn get_display_position(&self, window_width: f32, window_height: f32) -> (f32, f32) {
        use crate::component::widget::notification::NotificationPosition;
        let margin = self.margin;
        match self.position {
            NotificationPosition::TopRight => {
                (window_width - self.width - margin, margin)
            }
            NotificationPosition::BottomRight => {
                (window_width - self.width - margin, window_height - self.height - margin)
            }
            NotificationPosition::TopLeft => {
                (margin, margin)
            }
            NotificationPosition::BottomLeft => {
                (margin, window_height - self.height - margin)
            }
            NotificationPosition::TopCenter => {
                ((window_width - self.width) / 2.0, margin)
            }
            NotificationPosition::BottomCenter => {
                ((window_width - self.width) / 2.0, window_height - self.height - margin)
            }
        }
    }

    /// 渲染通知（样式与 UI 声明的 Notification widget 共用 `draw_notification_shape`）
    pub fn render(&self, render: &mut dyn Render, window_width: f32, window_height: f32) {
        let (x, y) = self.get_display_position(window_width, window_height);
        crate::component::widget::notification::draw_notification_shape(crate::component::widget::notification::DrawNotificationShapeArgs { render, x, y, width: self.width, height: self.height, title: &self.title, message: &self.message, message_type: self.message_type, opacity: self.get_opacity(), show_close_button: true });
    }
}

pub trait Widget: Send {
    fn render(&self, render: &mut dyn Render);
    /// 是否为 ScrollView 容器。嵌套渲染时用于决定裁剪/重绘策略：父 ScrollView 在
    /// 「条带重绘」场景下对 ScrollView 子组件改用完整内容区裁剪，避免内层只重绘条带
    /// 而沿用父平移的旧像素导致错位。默认 false。
    fn is_scroll_view(&self) -> bool { false }
    /// 本次渲染是否由注册表脏渲染入口驱动。
    ///
    /// C3 限定 Table/Tree 的相邻行 hover 用它区分「增量脏帧」与「整树/全量帧」：
    /// 只有脏帧才允许消费一次性行区间裁剪；全量帧必须忽略并清掉该裁剪，避免上一帧
    /// 遗留的 hover 脏区把整树绘制裁成一行。嵌套容器子件未经脏入口直渲，默认 false，
    /// 因而天然回退整控件重绘，不改变宿主坐标空间。
    fn set_render_incremental(&mut self, _incremental: bool) {}
    /// 换肤样式重放：把主组件树中已烘好的样式同步到 widget 内部持有的组件模板
    /// （如 Table 列/行模板）。默认无模板；持有自绘模板的 widget 覆盖本方法即可，
    /// 无需在 WidgetRegistry 中新增按类型的特例分发。
    fn sync_template_styles(&mut self, _styled: &Component) {}
    /// **C3 通用钩子**：脏渲染路径渲染本控件前，控件自述「本帧只重画这些行区间」
    /// （**绝对逻辑坐标**矩形列表）。注册表据此把整帧渲染夹进区间并集并登记局部脏区
    /// （见 `WidgetRegistry::render_dirty_widget_one`）；返回 `None` = 整控件重画（默认）。
    ///
    /// 两条硬约束：
    /// 1. hint 必须与 `render()` 实际消费的剪裁**同源**——Table/Tree 直接返回
    ///    `hover_damage`（一次性行裁剪），注册表外层 clip 只是兜底，像素结果一致；
    /// 2. 只在「本帧确实会走行区间渲染」时返回（`set_render_incremental(true)` 已到、
    ///    无 tooltip 等回退条件），否则整树帧会被上一帧遗留的区间裁成一条。
    ///    声明了却画超出区间的像素会被剪掉，宁可保守回退 `None`。
    fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> { None }
    fn set_position(&mut self, x: f32, y: f32);
    fn set_size(&mut self, width: f32, height: f32);
    fn get_position(&self) -> (f32, f32);
    fn get_size(&self) -> (f32, f32);
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> { None }

    /// 设置组件旋转角度（度），用于路径动画/路径布局的朝向跟随。
    /// 默认 no-op，需要旋转支持的组件覆写本方法。
    fn set_rotation(&mut self, _deg: f32) {}
    /// 获取组件旋转角度（度），默认 0。
    fn get_rotation(&self) -> f32 { 0.0 }

    /// 是否为「可交互」组件：需要被 ScrollView / Tab 等容器命中并接收转发的鼠标事件
    /// （点击 / 拖拽 / 悬停 / 滚轮）。默认 false——纯展示组件（Label / Image / Divider /
    /// 容器 / 布局）不参与命中，避免其矩形抢占与之重叠的子组件点击。
    ///
    /// 设计意图：把「是否可交互」下沉为组件自身的能力声明，容器据此自动纳入命中集合，
    /// 新增可交互组件只需覆写本方法，无需在容器侧维护组件类型白名单/黑名单。
    fn is_interactive(&self) -> bool { false }

    /// DSL 字符串 `id`（`id: "xxx"`）访问器。
    ///
    /// **按 id 命令式寻址已与本方法解耦**：主注册表组件经 `WidgetRegistry` 的 `dsl_index`
    /// 寻址（构建期按 `id:` 属性登记，与类型无关，见 [`WidgetRegistry::register_dsl_id`]），
    /// 宿主内部件经 [`Widget::inner_dsl_entries`] 交出明细后同样按 id 命中——两者都不读
    /// `dsl_id()`。故**新组件无需覆写本方法**即可被 `with_widget_by_id` 寻址；保留它只为
    /// 「组件自身持有 `id: String` 字段」的类型，以及仍在按 `dsl_id()` 自比对的旧调用点。
    /// 默认 `""`：不影响任何寻址。
    fn dsl_id(&self) -> &str { "" }
    /// DSL 字符串 `id` 写入器：`create_widget` 拿到 `Some(WidgetPtr)` 后统一回填，
    /// 无需在每个 tag 分支手写 `widget.id = id`。默认 no-op，与 `dsl_id` 成对覆写。
    fn set_dsl_id(&mut self, _id: &str) {}

    /// 宿主自持的**内部件 id 明细**：返回 `(DSL id, 内部件)` 列表，供
    /// [`WidgetRegistry::with_widget_by_id`] 在内部件上按 id 命中。
    ///
    /// 为什么需要它：ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
    /// FloatLayout 内容区的子件由宿主内部创建并持有，**不进主注册表**，且建件发生在宿主
    /// 内部方法里、拿不到 registry，因此无法写进 `dsl_index`；改由容器自持「DSL id → 子件」
    /// 明细、经本方法统一交出，注册表按 id 逐容器询问。
    ///
    /// 明细里的 id 取自模板的 `id:` 属性（[`component_dsl_id`]），与内部件是否覆写
    /// [`Widget::dsl_id`] 无关——**任何 tag 只要写了 `id:` 即可命中**。
    /// 顺序即命中优先级（同 id 多份时取先出现者），实现应保证**当前可见内容优先**。
    /// 默认空表（非容器组件）。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> { Vec::new() }

    ///  宿主自持的**可聚焦内部件 id** 列表：供模态焦点域（Dialog/Drawer/FloatLayout）构建 `scope_ids`。
    ///
    /// 这些内部件（对话框/抽屉内的 Input/Button/…）由宿主创建并持有、**不进主注册表**，故 K1 的
    /// [`collect_focus_chain`] 按主表 `is_built` 过滤后收不到它们。宿主据自身内容子件的 tag 是否命中
    /// `focus_util::is_focusable_tag` 交出这些 id（顺序即 Tab 遍历序）。默认空表（非浮层宿主、或浮层无聚焦子件）。
    fn focusable_inner_ids(&self) -> Vec<u64> {
        Vec::new()
    }

    // =====  运行期态自述（整树重建回注的唯一入口）=====
    //
    // 为什么要有这三个钩子：整树重建（resize / 最大化还原 / 热重载 / 任何走到
    // `build_widgets_for_view_sync` 的属性变更）会 `clear()` 掉全部实例、按 DSL 重烘一件全新的，
    // 于是「只活在当前实例里、既非模型字段也非 DSL 静态初值」的运行期态必须显式搬运。此前这件事
    // 由工厂里十几对**手写**快照/回注完成（`get_all_*` + `restore_*`），每加一个有状态的组件就要
    // 去工厂里加一对，漏加即「一点就弹回初值」（本次报的 `active-group` 高亮、以及 Splitter 折叠、
    // Collapse 展开、DatePicker 选值、Table 排序/勾选都是同一成因）。并且各对快照各自维护一份
    // 「下钻哪几种容器」的白名单，嵌套覆盖极不一致（`get_all_stacked_selections` 只扫顶层 ⇒
    // 嵌在 Splitter 面板里的 Tab 选中页必丢）。
    // 改为**组件自述 + 一条通用递归**：新增容器只需覆写 `child_widget_entries`，
    // 新增有状态组件只需覆写一对 snapshot/restore，工厂侧零改动。

    /// 宿主自持的**全部内部子件** `(widget id, 指针)`，供 [`WidgetRegistry::collect_runtime_states`]
    /// 递归下钻。与 [`inner_dsl_entries`](Widget::inner_dsl_entries)（按 DSL 字符串 id 寻址）、
    /// [`host_content_children`](Widget::host_content_children)（仅浮层事件派发用）是三套不同口径，
    /// 本方法要求**无条件**交出宿主持有的全部子件（含不可见的页/面板）。
    /// 默认空表（非容器组件）。
    fn child_widget_entries(&self) -> Vec<(u64, WidgetPtr)> {
        Vec::new()
    }

    /// 按**数值 component id** 取宿主内部子件：数据/选项回灌的统一寻址口。
    ///
    /// 为什么不直接用 [`child_widget_entries`](Widget::child_widget_entries) 线性查：本方法允许宿主
    /// 保留**自己的命中优先级**。TabControl 是唯一需要覆写的容器——它的
    /// [`inner_widget_entries`](crate::component::widget::tab::TabControl::inner_widget_entries) 按
    /// **页序**交出各页子件（第 0 页在前），而同模板多页实例化时不同页的子件共享同一 component id，
    /// 线性查会命中**隐藏页**；只有 [`find_widget_by_id`](crate::component::widget::tab::TabControl::find_widget_by_id)
    /// 才带「当前可见页优先 + 缓存未建先补建」语义（与  的 DSL id 通道同口径）。
    /// 其余容器（ScrollView / Splitter / Dialog / Drawer / FloatLayout）的 `find_widget_by_id`
    /// 与本默认实现等价，无需覆写；嵌套由 `WidgetRegistry::locate_inner_widget` 的全递归兜底。
    /// 默认：在自述子件里取首个同 id 者（非容器返回 `None`）。
    fn inner_widget_by_numeric_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.child_widget_entries()
            .into_iter()
            .find(|(cid, _)| *cid == widget_id)
            .map(|(_, w)| w)
    }

    /// 交出本件的**运行期态快照**，整树重建后原样送回同 id 的新实例。
    ///
    /// 返回 `None` = 本件无需要搬运的态（绝大多数组件、以及所有纯展示件），默认即此。
    /// 载荷是组件自定义的小结构体（[`RuntimeState`] 做类型擦除），downcast 由
    /// [`restore_runtime_state`](Widget::restore_runtime_state) 自己负责，故字段类型不受
    /// 「绑定宏类型白名单」限制（`HashSet`/`Vec`/元组都能带）。
    ///
    /// `bound_attrs`：本件在 DSL 里声明了 `{{}}` 绑定的**目标属性名**清单。判据必须用它：
    /// 绑定重放发生在回注**之前**，凡已有绑定通道的态（如 `Input.text`、`Pagination.current`）
    /// 归模型所有，若再塞进快照，回注就会拿重建前的旧值盖掉模型刚推下来的新值（**新引入的回归**）。
    /// 故实现只在「该属性名不在 `bound_attrs` 里」时才认领对应的态。
    fn runtime_state_snapshot(&self, _bound_attrs: &[String]) -> Option<RuntimeState> {
        None
    }

    /// 把 [`runtime_state_snapshot`](Widget::runtime_state_snapshot) 交出的载荷回注到本（全新）实例。
    ///
    /// 实现须自行 downcast，**类型不符时静默忽略**：热重载可能把某处换成了别的 tag，
    /// 此时旧载荷与新实例无关，报 panic 或强行套用都比重置为 DSL 初值更糟。
    /// 尺寸/条数变化按「取交集、越界钳制」处理（与 `Splitter::set_boundaries` 同口径）。
    /// 默认 no-op（无态可搬的组件无需覆写）。
    fn restore_runtime_state(&mut self, _state: RuntimeState) {}

    // ===== 浮层宿主运行期显隐统一钩子 =====
    //
    // 背景：整树重建会把正显示的浮层宿主**不经任何关闭路径**抹掉（Dialog 首例，SpeedDial
    // 更早同类）。此前逐宿主手写 `get_all_*` / `restore_*` 快照对，每新增一个浮层宿主就会
    // 重犯一次；本节抽成统一口子，与  的运行期态自述机制**同一条管道**搬运：
    //
    // - 抓取：宿主覆写 [`Self::runtime_state_snapshot`]，把 [`OverlayHostState`] 塞进
    //   类型擦除载荷（沿用 `bound_attrs` 判据 —— `visible` 已声明 `{{}}` 绑定的不认领，
    //   显隐归模型所有、由绑定重放在回注前矫正，避免旧值盖新值）。
    // - 回注：宿主覆写 [`Self::restore_runtime_state`]（downcast 成 `OverlayHostState`
    //   后调 [`Self::apply_overlay_host_state`] 写回显隐；坐标**只给非布局驱动的宿主**用）。
    // - Overlay 同步：注册表在 [`WidgetRegistry::apply_runtime_states`] 里回注后统一调
    //   [`Self::overlay_host_state`] 判向：可见 ⇒ [`Self::show_host_create_overlay`] 产出
    //   条目并注册；隐藏 ⇒ 注销 + 兼并清理孤儿浮层。
    //
    // 新增浮层宿主只需覆写这四个小方法，不再手写第 N 对注册表快照函数。

    /// 浮层宿主自述：本件此刻是否开着、宿主坐标多少。`None` = 非浮层宿主（默认）。
    ///
    /// 无论开与不开都应如实返回（重建后「该关的」要被矫正回去，否则 DSL 声明
    /// `visible: true` 而运行期已被关掉的宿主会在下一次重建后复活）。
    fn overlay_host_state(&self) -> Option<OverlayHostState> {
        None
    }

    /// 把快照载荷写回本（全新）实例：至少写回显隐，坐标按宿主种类取舍。只改字段、
    /// 不触发事件 / 回调 / Overlay 注册（那是注册表在 [`WidgetRegistry::apply_runtime_states`] 里的统一职责）。
    ///
    /// **坐标回注的边界**：只能由「位置不归布局管」的宿主回注（Dialog/Popup 被用户拖过、
    /// ContextMenu 按点击坐标定锚），否则弹层会跳回 DSL 原位；而位置由布局解算给出的宿主
    /// （Select/Dropdown）**必须不回注** —— 本钩子排在 layout 之后执行，写回旧坐标等于把上一帧
    /// 的位置冻结下来（缩窗后组件整件掉出窗外、压住右邻即此病）。
    /// 默认 no-op（非浮层宿主无需覆写）。
    fn apply_overlay_host_state(&mut self, _state: &OverlayHostState) {}

    /// 以**当前态**产出 Overlay 条目（宿主内部先自置可见，如 `show()` / 重排子件）。
    /// 注册表只在「快照记为可见」时调用；返回 `None` = 本件不可注册（默认）。
    fn show_host_create_overlay(&mut self, _id: u64, _win_w: f32, _win_h: f32) -> Option<OverlayEntry> {
        None
    }

    /// 收起本件（如 `hide()`）。返回 `true` 表示需要注册表注销本件的 Overlay 条目
    /// （并做 `purge_host_child_overlays` / `overlay_inner_sources` 兼并清理）。默认 `false`。
    fn hide_host(&mut self) -> bool {
        false
    }

    // =====  浮层宿主「内容子件临时主表化」钩子（仅 Dialog / Drawer 覆写）=====
    //
    // 为什么需要这三个钩子：Dialog/Drawer 的内容子件由宿主创建并持有、**不进主注册表**，
    // 于是 `handle_mouse_click` 等通用分发链（覆盖 35+ 组件的那一条）完全够不到它们，
    // 宿主只能自己写一份 downcast 白名单（此前 Drawer 只认 7 类组件，其余静默失效，
    // 且滚轮/拖拽/悬停/双击/嵌套浮层一律不进内容区）。
    // 注册表改为：一次事件派发期间把本宿主的内容子件**临时换入** `widgets`（见
    // [`WidgetRegistry::begin_host_scope`]），通用链零改动即可服务所有组件；派发结束换回。
    // 三个钩子就是这条机制所需的全部宿主信息——**宿主自述、类型无关**，新增浮层宿主
    // 只需覆写这三个方法，无需再写第四份分发代码。

    /// 内容区的**全部**子件明细 `(widget id, 指针)`（顺序即命中优先级，越靠前越优先）。
    ///
    /// 前提：子件的 `get_position()` 已是**窗口绝对坐标**（宿主 `position_children` 已把
    /// 面板原点叠加进 base_x/base_y），否则换进主表后通用链的矩形命中会整体偏移。
    /// 默认空表（非浮层宿主、或浮层无内容子件）。
    fn host_content_children(&self) -> Vec<(u64, WidgetPtr)> {
        Vec::new()
    }

    /// 按下/双击命中判定：`(x,y)` 是否落在本**可见**宿主的某个内容子件矩形内。
    /// 为真时注册表才进入子件作用域（面板留白 / 标题栏 / ✕ / 遮罩仍走宿主自身的 chrome 链）。
    /// 默认 `false`。
    fn host_content_hit(&self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 几何包含判定：`(x,y)` 是否落在本**可见**宿主的面板矩形内（含标题栏与留白，不含遮罩）。
    /// 供滚轮与悬停这类「没有具体子件目标、但只要光标在面板内就该派发给子件」的事件使用。
    /// 默认 `false`。
    fn host_panel_contains(&self, _x: f32, _y: f32) -> bool {
        false
    }

    // =====  A3 拖拽（DnD）行级能力协议（默认不参与，List/Tree/Table/Tab 覆写）=====

    /// 命中窗口坐标 `(x,y)` 处的**可拖拽行/项**：返回 `(行索引, 显示文本, 该行矩形)`。
    /// 默认 `None`——整块作为单一拖拽源（无行级概念）。List/Tree/Table/Tab 覆写后，
    /// 注册表总线据此用 `on_press_with_item` 携带行索引/文本，并按矩形绘制幽灵影像。
    ///
    /// 矩形基准是**组件自身坐标系**（与 [`drag_insert_rect`](Widget::drag_insert_rect) 同口径），
    /// 不是窗口绝对坐标——顶层组件偏移为 0 时两者恰好同值，容器内下钻子件则须由注册表
    /// 减去 `(dx, dy)` 折算到窗口坐标（见 `resolve_drag_item`）。
    fn hit_drag_item(&self, _x: f32, _y: f32) -> Option<DragItemHit> {
        None
    }

    /// 取第 `index` 行的**完整数据**（类型擦除），供 `@drop` 回调 downcast 回原结构体。
    /// 默认 `None`。List/Tree/Table 等持有 `Vec<Box<dyn ListItemData>>` 的组件覆写。
    fn drag_item_any(&self, _index: usize) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        None
    }

    /// 作为**放置落点**：给定窗口坐标 `(x,y)` 返回插入行索引（`0..=count`）。
    /// 默认 `None`——落点无行级插入位（整块接收）。覆写后 `@dragover`/`@drop` 的
    /// `item_index` 携带该插入位，供回调与插入指示线使用。
    fn drop_index_at(&self, _x: f32, _y: f32) -> Option<usize> {
        None
    }

    /// 拖拽悬停本组件**边缘**时步进自动滚动（边缘自动滚动，tick/移动驱动）：
    /// 传入当前光标窗口坐标，命中上/下（或左/右）边缘带时滚动一小步，返回是否发生变化（需重绘）。
    /// 默认 `false`。List/Tree/Table/ScrollView 等可滚动组件覆写。
    fn drag_edge_scroll(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 作为**放置落点**时第 `index` 插入位对应的**插入指示线矩形**（组件自身坐标系 `(x,y,w,h)`，
    /// 通常为一条薄横带）。默认 `None`（无行级插入线）。List/Tree/Table/Tab 覆写后由注册表
    /// 换算到屏幕坐标在 Overlay 层绘线。命中 drilled 内部子件时，注册表按 `drag_inner_hit` 返回
    /// 的偏移把该矩形平移回屏幕坐标。
    fn drag_insert_rect(&self, _index: usize) -> Option<(f32, f32, f32, f32)> {
        None
    }

    /// 是否含**内部可拖拽/落点子件**、需注册表下钻命中的容器（ScrollView/Tab）。
    /// 默认 `false`。覆写后容器经 [`drag_inner_hit`](Widget::drag_inner_hit) 交出命中的内部子件。
    fn has_drag_inner(&self) -> bool {
        false
    }

    /// 下钻：容器把落在窗口绝对坐标 `(x,y)` 的**内部子件**中命中且面积最小者交出，返回
    /// `(子件 id, 该子件, (dx, dy))`。内部子件持久位置处于**内容空间**（含容器原点、不含滚动），
    /// 注册表须以 `(x + dx, y + dy)` 喂给该子件的 `hit_drag_item`/`drop_index_at`/`drag_edge_scroll`
    /// 才能正确命中（ScrollView 的 `dx=scroll_offset_x, dy=scroll_offset`，Tab 的 `dx=0, dy=scroll_offset`）。
    /// 默认 `None`（无内部下钻）。ScrollView/TabControl 覆写遍历其缓存子件。
    fn drag_inner_hit(&self, _x: f32, _y: f32) -> Option<InnerDragHit> {
        None
    }

    ///  下钻**按 id** 取内部子件：返回 `(该子件, (dx, dy))`，折算约定与
    /// [`drag_inner_hit`](Widget::drag_inner_hit) 逐字一致（子件自身空间坐标 = 窗口坐标 + (dx,dy)，
    /// 故其屏幕矩形 = 自身矩形减去 (dx,dy)）。
    ///
    /// 为什么需要它：容器（ScrollView/Tab）的子件由宿主内部创建并持有，**不进主注册表**，
    /// 于是 DSL 在内层子件上声明的 `draggable`/`drop-target` 既无法参与坐标命中（顶层 map 里没有它），
    /// 起拖与落点都无从谈起。总线改为「先按 id 顶层取，取不到再向声明了内层缓存的容器逐个问」，
    /// 内层子件即与顶层组件同等可寻址。默认 `None`（非容器）。
    fn dnd_inner_find(&self, _id: u64) -> Option<InnerFindHit> {
        None
    }

    /// 宿主自持内容子件中声明了 `draggable`/`drop-target` 的能力位 `(id, draggable, drop_target)`。
    ///
    /// 浮层（Dialog/Drawer/FloatLayout）的内容子件不入主注册表，主表 `draggable_ids` /
    /// `drop_target_ids` 收不到它们 ⇒ 仅靠 `dnd_inner_find`（按 id 取件）仍无法参与**坐标命中**。
    /// 本钩子让拖拽总线命中时也把这些 id 纳入候选，与 `dnd_inner_find` 的「按 id 取件」配对：
    /// 前者解决「点到了谁」，后者解决「取到谁的指针」。默认空（非浮层宿主零回归）。
    /// 返回的 id 必须能在 `dnd_inner_find` / 主表里定位，否则命中阶段会被 `dnd_widget` 过滤。
    fn host_dnd_child_caps(&self) -> &[(u64, bool, bool)] {
        &[]
    }

    // =====  框架自动接管（同源拖拽落地，默认全部不介入 = 零回归）=====

    /// 声明「`draggable: true` 时默认同时是自身落点」的能力。
    ///
    /// 同源重排 / 分屏类组件（List/Tree/Table/Tab）覆写为 `true` 后，DSL 只写
    /// `draggable: true` 即可直接拖动重排，无需再重复声明 `drop-target: true`。
    /// 默认 `false`（行为与 A3 一致）。
    fn dnd_self_target_default(&self) -> bool {
        false
    }

    /// 同源拖拽时，源容器是否**独占**该落点坐标（优先于下钻内部子件）。
    ///
    /// 典型场景：把 Tab 标签拖到自己的内容区四缘请求分屏——即使内容区里另有一个
    /// `drop-target` 子件命中该坐标，也应由 Tab 消化（否则落点会被内层 List 抢走）。
    /// 默认 `false`（照常下钻）。
    fn owns_drag_drop_zone(&self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 拖拽悬停期间向源容器登记预览意图（如 Tab 分屏四缘高亮），返回是否需要重绘。
    fn dnd_set_preview(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 拖拽收尾（抬起 / 取消 / 未命中落点）清除预览意图，返回是否需要重绘。
    fn dnd_clear_preview(&mut self) -> bool {
        false
    }

    /// 框架自动落地「同源放置」：`src_index` 为起拖时的源行/项索引，`(x, y)` 为落点窗口坐标。
    ///
    /// 返回 [`DndAuto`]：`Ignored` 表示组件不处理（完全交应用侧 `@drop` 回调，与 A3 行为一致）。
    /// 注册表仅在**落点 id == 源 id**（同源）时调用，跨组件拖放仍由应用侧回调负责。
    fn dnd_auto_drop(&mut self, _src_index: Option<usize>, _x: f32, _y: f32) -> DndAuto {
        DndAuto::Ignored
    }

    // =====  文字选区拖拽（仅文本控件按需覆写，默认全部关闭 = 零回归）=====

    /// 声明「只有命中到具体可拖项（如文字选区）才起拖」的能力。覆写为 `true` 的组件（TextArea/RichEditor），
    /// 当按下未落在有效拖拽项上时，总线**不进入待拖（Pending）**——否则整块文本区都会被当成拖拽源，
    /// 与原生「按下拖动即扩展选区」冲突。默认 `false`（List/Tree/Table/Tab 等保持 A2/A3 行为：无项也进 Pending）。
    fn dnd_requires_item_source(&self) -> bool {
        false
    }

    /// 声明本组件能接收「文字选区」跨控件放置并在落点光标处插入（跨控件复制）。
    /// 默认 `false`。文本控件覆写为 `true` 后，把一段文字拖到本组件区域松手即由框架就地插入。
    fn dnd_accepts_text(&self) -> bool {
        false
    }

    /// 在落点坐标 `(x, y)` 处插入拖拽来的文字 `text`（跨控件复制），返回是否发生插入（需重绘）。
    /// 默认 `false`。仅由注册表在「落点声明 [`dnd_accepts_text`](Widget::dnd_accepts_text) 且拖起载荷为文本、
    /// 且源≠落点（未被同源接管消化）」时调用。
    fn dnd_insert_text(&mut self, _text: &str, _x: f32, _y: f32) -> bool {
        false
    }

    ///  残余：当前文本快照。框架在**自动落地的文字拖拽**改动文本后据此补发 `@input`，
    /// 使 `text/value: {{field}}` 绑定的模型与逐键输入一样保持为权威源（否则下一次绑定重放会用旧文本盖掉拖拽结果）。
    /// 默认 `None`（非文本控件不参与）；`Input` / `TextArea` / `Code` / `RichEditor` 覆写。
    fn dnd_text_snapshot(&self) -> Option<String> {
        None
    }

    // =====  光标形状自述（默认不表态 = 沿用系统光标）=====

    /// 当前希望窗口呈现的鼠标光标形状；`None` = 不表态（沿用默认箭头）。
    ///
    /// 注册表在一轮鼠标移动派发末尾逐个询问参与 hover 处理的组件，首个 `Some` 生效，
    /// 再交窗口层映射到平台光标。实现方只在**已处于**悬停/拖拽态时表态（形状由自身状态
    /// 推导，不重复做命中测试）；容器（Splitter/ScrollView/Tab）需下钻子件，使嵌套分隔条
    /// 无需注册表感知层级。默认 `None`。
    fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        None
    }

    // =====  通道逐帧驱动钩子（补齐「自定义组件无从获得节拍」的缺口）=====

    /// 声明本组件需要**逐帧驱动**（覆写了 [`tick`](Widget::tick) 的实现者必须同时返回 `true`）。
    ///
    /// 注册表在组件登记时据此收进 ticking 集合，`LoadingTick`（~30fps）只遍历该集合，
    /// 免为绝大多数静态组件做每帧空转遍历（与 `anim_widget_ids` 同一优化惯例）。
    /// 默认 `false`（不驱动）。
    fn wants_tick(&self) -> bool {
        false
    }

    /// 逐帧驱动回调：由 `LoadingTick` 以 ~30fps 调用，`now_ms` 为单调毫秒时间戳
    /// （与内置动画组件同源时钟，见 [`crate::common::time_compat`]）。
    ///
    /// 返回 `true` 表示内部状态已变化，注册表随即标脏本组件、由下一轮增量重绘呈现。
    ///  之前框架只有按具体内置类型 downcast 的动画驱动链（`tick_loading_widgets`），
    /// 应用侧经 B 通道注册的组件拿不到节拍；本钩子即该缺口的通用出口（自绘动画组件
    /// 如波纹/粒子/进度环只需覆写这两个方法即可动起来，无需改 core 任何 match 臂）。
    /// 默认 `false`（不驱动）。
    fn tick(&mut self, _now_ms: u64) -> bool {
        false
    }

    // =====  通用鼠标协议（自定义组件的按下/抬起/悬停出口，默认全部不介入 = 零回归）=====

    /// 基座命中链的**通用按下出口**：光标落在本组件矩形内时由注册表调用，`(x, y)` 为窗口坐标
    /// （与 [`get_position`](Widget::get_position) 同基准，容器内子件已由容器折算完毕）。
    ///
    /// 返回 `true` = 已消费本次按下，注册表随即标脏本组件并派发 `@click`（与内置 Button 同语义：
    /// **按下即派发**，不等抬起）。返回 `false` 则什么都不发生。
    ///
    /// 为什么需要它：`handle_mouse_click` 的基座分发原本是一长串「按内置具体类型 downcast」的分支，
    /// 应用侧经 B 通道注册的自定义组件既不进 `as_clickable` 门禁、也不匹配任何 downcast 臂，
    /// 于是永远走不到「改状态 → 标脏 → 派发事件」——它在 `.ui` 里声明的 `@click` 形同虚设
    ///（回调本已按 tag 无关地登记进 `callback_handlers`，只缺派发这一环）。本钩子即该缺口的
    /// 通用出口，新增应用侧组件无需回头改 core 的 match 臂。
    ///
    /// 参与门禁：复用 [`is_interactive`](Widget::is_interactive)——自定义组件要接本协议**必须
    /// 覆写 `is_interactive() = true`**（覆写后它也自动进入 ScrollView 等内容区的命中集合）。
    /// 内置组件一律不覆写本方法，故默认 `false` 的 no-op 对既有行为零影响。
    fn on_mouse_press(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 通用**抬起出口**：用于复位 `:pressed` 按下态（该态由 [`on_mouse_press`](Widget::on_mouse_press)
    /// 置位）。注册表在每轮鼠标释放时遍历调用，返回 `true` 表示状态变化需重绘。默认 `false`。
    fn on_mouse_release(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// 通用**悬停出口**：注册表在每轮鼠标移动时以「光标当前是否落在本组件矩形内」调用，
    /// 实现方据此维护自身 hovered 态（即伪类 `:hover` 配色的取色来源）。
    ///
    /// 返回 `true` 表示状态跃变需重绘。等价于内置组件各自在 hover 链里的 downcast 臂，
    /// 但无需注册表认识具体类型。默认 `false`（不介入）。
    fn on_mouse_hover(&mut self, _hovered: bool) -> bool {
        false
    }

    /// 根据属性名设置属性值（用于 {{}} 绑定）
    /// 默认实现走公共兜底（width/height），各组件可覆盖以先委托派生宏 set_bound_attr
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // 默认仅处理与几何相关的通用属性 width/height（此处必须内联，
        // 不能调 widget_common_attr(&mut dyn Widget,..)，否则 &mut Self(?Sized)
        // 无法转 &mut dyn Widget）。各组件 override 时可先委托 set_bound_attr，
        // 再调用 widget_common_attr(self,..) 复用同样的 width/height 兜底。
        match attr_name {
            "width" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    let (_, h) = self.get_size();
                    self.set_size(v, h);
                }
            }
            "height" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    let (wd, _) = self.get_size();
                    self.set_size(wd, v);
                }
            }
            _ => { let _ = value; }
        }
    }
}

///  框架自动接管同源放置的结果（由 [`Widget::dnd_auto_drop`] 返回）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DndAuto {
    /// 组件不处理：保持 A3 语义，完全交应用侧 `@drop` 回调。
    Ignored,
    /// 已完成同源行/项重排：`from` 为起拖索引、`to` 为**重排后**的新索引，
    /// 供注册表标脏并回写 View 绑定模型（保持模型为权威源）。
    Reordered { from: usize, to: usize },
    /// 已完成结构变化（如 Tab 标签拖入内容区四缘分屏），无模型顺序回写语义。
    Restructured,
}

///  「把第 `from` 行取出插到 `to`」这一移动对**旧索引 → 新索引**的映射。
///
/// List/Table/Tree 重排行时，选中/悬停/编辑/勾选等按下标存储的状态需按同一映射位移，
/// 否则高亮会跟到别的行上（与行重排本身一样「跟手」）。
pub fn dnd_mapped_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        // 被拖行从上方落下：中间区间整体前移一格
        index - 1
    } else if to <= index && index < from {
        // 被拖行从下方上提：中间区间整体后移一格
        index + 1
    } else {
        index
    }
}

/// 各组件 `set_attr` 的公共兜底：处理与几何相关的通用属性 `width`/`height`。
///
/// 派生宏 `BindableWidget` 生成的 `set_bound_attr` 覆盖组件自身字段后，未识别的
/// 属性统一交由此函数收尾，避免每个组件 override `set_attr` 时丢失默认的
/// width/height 支持（旧实现里一旦 override 就丢这两个分支）。
pub fn widget_common_attr(w: &mut dyn Widget, attr_name: &str, value: &str) {
    match attr_name {
        "width" => {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                let (_, h) = w.get_size();
                w.set_size(v, h);
            }
        }
        "height" => {
            if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                let (wd, _) = w.get_size();
                w.set_size(wd, v);
            }
        }
        _ => {
            // 布局族属性落到这里说明**该组件类型没有运行期写通道**（`Layout` 已自带
            // weight/padding/space 分支，其余组件不参与布局分配）。以前一律静默 `_ => {}`，
            // 业务无法区分「写成功了」与「属性名写错」——advice §67。按属性名去重告警一次。
            if matches!(attr_name, "weight" | "space" | "padding" | "padding-left" | "padding-top"
                | "padding-right" | "padding-bottom" | "gap" | "margin") {
                warn_layout_attr_without_channel(attr_name);
            }
            let _ = value;
        }
    }
}

/// 运行期 `background-color` 的**通用写通道**（advice #63）。
///
/// 建树期 `create_widget` 通过 `get_attr_color_style(component, "background-color")` 为
/// `Tree`/`TabControl`/`ScrollView`/`List`/`Table`/`Dialog` 等 16 类宿主与内容控件设置
/// `background_color`；但其中多数既未派生 `BindableWidget`、手写 `set_attr` 也无该属性臂，
/// 运行期 `set_widget_attr` 下发 `background-color` 会被静默丢弃。
/// 一旦换肤只走样式重放而不整树重建（浮层开合后常见），这些活件便永久停在旧皮肤色，
/// 表现为「蓝 → 切暗夜黑后集合树/页签外缘残留浅色块」。
///
/// 本函数按 `as_any_mut()` 对全部持有 `background_color` 的控件统一下钻，
/// 与建树期同源 `parse_color_style` 解析；已由派生宏/手写臂处理过的控件写同值幂等。
pub fn apply_runtime_background_color(w: &mut dyn Widget, value: &str) -> bool {
    use crate::component::widget::{
        dialog::Dialog, drawer::Drawer, float_layout::FloatLayout,
        grid_view::GridView, image::Image, label::Label, list::List,
        loading::Loading, mouse_area::MouseArea, path_layout::PathLayout,
        popup::Popup, scrollview::ScrollView, select::Select, splitter::Splitter,
        sprite_animation::SpriteAnimation, surface::Surface,
        swipe_layout::SwipeLayout, tab::TabControl, table::Table,
        textarea::TextArea, tree::Tree, video::Video,
    };
    if let Some(cs) = crate::ui::gradient_util::parse_color_style(value) {
        macro_rules! try_bg {
            ($($ty:path),+ $(,)?) => {{
                let mut hit = false;
                $(
                    if !hit {
                        if let Some(widget) = w.as_any_mut().downcast_mut::<$ty>() {
                            widget.background_color = Some(cs.clone());
                            hit = true;
                        }
                    }
                )+
                hit
            }};
        }
        try_bg!(
            Dialog, Drawer, FloatLayout, GridView, Image, Label, List,
            Loading, MouseArea, PathLayout, Popup, ScrollView, Select,
            Splitter, SpriteAnimation, Surface, SwipeLayout, TabControl,
            Table, TextArea, Tree, Video,
        )
    } else {
        false
    }
}

/// 属性下发的**唯一收口**：先走控件自身的 `set_attr`，再由
/// [`apply_runtime_background_color`] 补齐「建树期读、运行期无臂」的 `background-color`。
///
/// 主注册表与所有宿主内部穿透（ScrollView/Splitter/Tab/Dialog/Drawer/FloatLayout/Badge）
/// 必须统一走这里，否则同一控件在主表能换肤、挪进宿主后换肤失效（#63 的两条分叉路径）。
pub fn set_widget_attr_with_common(w: &mut dyn Widget, attr_name: &str, value: &str) {
    w.set_attr(attr_name, value);
    if matches!(attr_name, "background-color" | "background") {
        apply_runtime_background_color(w, value);
    }
}

/// 「布局属性没有运行期写通道」的一次性告警（advice §67 建议 3）。
fn warn_layout_attr_without_channel(attr_name: &str) {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let seen = WARNED.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = match seen.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if guard.insert(attr_name.to_string()) {
        tracing::debug!(
            "layout attribute `{}` has no runtime write channel on this component \
             (only layout containers accept weight/padding/space at runtime)",
            attr_name
        );
    }
}

pub trait Clickable: Widget {
    fn on_click(&mut self);
    fn set_click_callback(&mut self, callback: ClickCallback);
}

pub type WidgetPtr = Arc<Mutex<Box<dyn Widget>>>;

/// 整树重建运行期态快照的**类型擦除载荷**。
///
/// 约定：每个组件定义自己的小结构体（如 `SplitterRuntimeState` / `TableRuntimeState`），
/// 只放「活在当前实例、无模型字段、无 `{{}}` 通道」的运行期态，必须 `Send + Sync`（
/// 载荷要跨 `clear()` → 重烘 → 回注 这一段传递，且件本身是 `Send`）。不要求 `Clone`/`Debug`：
/// 抓取即转移所有权，回注时由实现 downcast 取走。
pub type RuntimeState = Box<dyn std::any::Any + Send + Sync>;

/// 整树重建前抓取的鼠标会话快照（拖拽目标 / 悬停区域 / 最后指针位置）。
///
/// 拖拽中若回调改了绑定文本触发 `build_widgets_for_view_sync`，`clear()` 会把
/// `dragging_widget_id` 与 `mouse_area_hover` 归零，导致随后的 `MouseUp` 找不到拖拽目标
/// （`@mouseup` 丢失），且新 MouseArea 会误重发 `@mouseenter`。在重建后按 id 回注即可保住
/// 整条「按下 → 拖拽 → 抬起」事件链（widget id 跨整树重建稳定）。
#[derive(Debug, Clone, Copy, Default)]
pub struct MouseSessionSnapshot {
    pub dragging_widget_id: Option<u64>,
    pub mouse_area_hover: Option<u64>,
    pub last_pointer_pos: Option<(f32, f32)>,
}

/// 浮层宿主的**运行期显隐快照载荷**。
///
/// Dialog / Drawer / FloatLayout / SpeedDial / Popup / Dropdown / ContextMenu 七类浮层宿主
/// 的「此刻是否开着 + 宿主坐标」都是纯运行期态、不在 DSL 里，整树重建（resize / 最大化 /
/// 热重载 / 布局绑定重算）会把旧实例连同其 Overlay 条目一起销毁、新实例按 DSL 复位 ——
/// 正显示的弹框**不经任何关闭路径**被抹掉（`@close` 不派发、业务零日志）。本载荷经
/// [`Widget::runtime_state_snapshot`] 类型擦除搬运、[`Widget::restore_runtime_state`] 回注，
/// 注册表在回注后按 [`Widget::overlay_host_state`] 统一重注册 / 注销 Overlay ——
/// 取代旧的手写 `get_all_dialog_states` / `restore_dialog_states` 与
/// `get_all_speed_dial_states` / `restore_speed_dial_states` 快照对。
#[derive(Clone, Copy, Debug)]
pub struct OverlayHostState {
    /// 宿主种类名（`Dialog`/`Drawer`/`FloatLayout`/`SpeedDial`/`Popup`/`Dropdown`/`ContextMenu`），
    /// 仅供 的 `rebuild drops visible host` 诊断日志与排障阅读，回注逻辑不判它。
    pub kind: &'static str,
    /// 此刻是否可见（重建前抓的是「真实运行期态」，重建后新实例按 DSL 复位）
    pub is_visible: bool,
    /// 宿主坐标（拖过的弹框不跳回 DSL 原位；无坐标语义的宿主如 Drawer 填 0）。
    ///
    /// 是否回注由宿主种类决定：非布局驱动宿主（Dialog/Popup/ContextMenu）需要它保住位置，
    /// 布局驱动宿主（Select/Dropdown）只把它当诊断日志读，**不得**写回实例坐标。
    pub x: f32,
    pub y: f32,
    /// 坐标是否为**用户拖拽**所得（仅 Dialog 有意义）：
    /// `true` ⇒ 重建回注旧坐标保住拖拽结果；`false` ⇒ 坐标归布局管，
    /// 回注时保留新布局算出的坐标，避免首次定位/窗口尺寸变化后旧坐标把弹框钉死在偏心处。
    pub dragged: bool,
}

pub struct WidgetRegistry {
    widgets: HashMap<u64, WidgetPtr>,
    dirty_widgets: HashSet<u64>,
    /// `{{}}` 绑定重放去重记忆表：`widget_id → (attr_name → 上次下发的值字符串)`。
    /// 两级表让热路径查询（`is_binding_value_unchanged` / `set_widget_attr` / `current_attr_str`）
    /// 用 `&str` 直接命中，省掉每查询一次 `(u64, String)` 复合键的堆分配。
    /// 每次事件回调后 `apply_attr_bindings` 会把全部绑定整体重放一遍（含设计器保活帧 tick
    /// 每帧一次）。原先仅 Label 的 text 有「值不变不标脏」守卫，其余组件（Button/Icon/…）
    /// 的任意绑定即使值没变也会 `dirty_widgets.insert` → 脏集合每帧恒非空 → `render_dirty_window`
    /// 的空短路失效 → 每帧强制 present。本表把「值未变即不标脏」泛化到所有组件所有属性：
    /// `w.set_attr` 照常调用（幂等、无副作用），只在**值与上次不同**时才登记脏。
    /// 安全性：整树重建后 `build_widgets_for_view_sync` 无条件 `request_full_render()` 兜底，
    /// 即便记忆表陈旧也有一帧全屏重绘刷净，不会残留未更新像素。
    attr_value_memo: HashMap<u64, HashMap<String, String>>,
    /// 内部件几何变更在释放 widget 锁后统一回写组件树并重排宿主。
    pending_layout_attrs: HashMap<(u64, String), String>,
    reverse_bindings: HashMap<u64, String>,
    /// DSL 字符串 `id:` → 主注册表 widget id 的索引（方案 C：把「能否按 id 寻址」与组件
    /// 类型解耦）。由 `WidgetFactory::build_widgets_recursive` 在 `create_widget` + `insert`
    /// 之后按 `component.attributes["id"]` 登记：任何 tag 只要 DSL 写了 `id:` 就能被
    /// [`Self::with_widget_by_id`] 命中，无需组件自带 `id` 字段、也无需覆写 [`Widget::dsl_id`]。
    /// 只覆盖**进主注册表**的组件；宿主内部件（ScrollView/Tab 页/Splitter 面板等）不在
    /// 主表，仍由 [`Self::with_widget_by_id`] 的下钻路径兜底。
    /// 同名 id 以「先登记者为准」：比原「HashMap 遍历首个命中」更确定（后者迭代序不定）。
    dsl_index: HashMap<String, u64>,
    select_just_collapsed: bool,
    /// 标记是否需要全量渲染（如 Tree 从无数据变为有数据时）
    needs_full_render: bool,
    /// 增量帧宿主局部重绘区（绝对逻辑坐标）：Splitter/Tab 等宿主的内部子件变化时不强制
    /// clear 整帧，而是把受影响子件的盒子记在这里，由 `render_dirty_widget_one` 合并
    /// `Widget::dirty_region_hint` 裁剪重绘 + 仅提交该区域。`RefCell` 与 `mouse_ids` 同口径：
    /// 鼠标/点击循环持有 `self.widgets` 不可变借用时也能就地登记，不触发整帧。
    dirty_region_hints: RefCell<HashMap<u64, Vec<(f32, f32, f32, f32)>>>,
    /// 增量帧内「先铺父底色再重画」的局部区域（hover 背景/半透明抗锯齿切换）：
    /// 取代把这些单件视觉态升级为整帧 clear，避免旧字形/半透明底叠印。
    local_clear_regions: RefCell<HashMap<u64, (crate::component::widget::label::BgSource, (f32, f32, f32, f32))>>,
    /// Overlay 层条目列表（弹框/下拉等覆盖层，最后渲染）
    overlay_entries: Vec<OverlayEntry>,
    /// 标记 overlay 是否刚发生变化（新增/移除），需要全量渲染
    overlay_changed: bool,
    /// 标记 overlay 是否刚被移除（需要全量渲染来恢复被遮挡的内容）
    overlay_removed: bool,
    /// 标记 overlay 层自身需要重绘（如 hovered_index 变化），不触发基础层重绘
    overlay_dirty: bool,
    /// overlay 移除后跳过下一次基础层 hover 处理，避免鼠标位置在原 overlay 区域触发误 hover
    skip_next_base_hover: bool,
    /// 当前正在拖拽的 widget ID（用于快速定位，避免遍历所有 widget）
    dragging_widget_id: Option<u64>,
    /// 独立的通知 Overlay 列表（通过 App::notification() 全局 API 触发）
    notification_entries: Vec<NotificationOverlay>,
    /// 通知 ID 计数器
    notification_id_counter: u64,
    /// 标记通知层自身需要重绘（如淡出动画），不触发基础层全量渲染
    notification_dirty: bool,
    /// 窗口宽度（用于 Dialog Overlay 渲染遮罩）
    pub window_width: f32,
    /// 窗口高度（用于 Dialog Overlay 渲染遮罩）
    pub window_height: f32,
    /// 动画组件 ID 集合（Loading/SpriteAnimation/FrameAnimation/PropertyAnimation），
    /// tick_loading_widgets 时只遍历这些组件，避免遍历所有 widgets
    anim_widget_ids: HashSet<u64>,
    ///  通道：覆写了 [`Widget::tick`] 的组件 id 集合（由 [`Widget::wants_tick`] 在
    /// [`insert`](WidgetRegistry::insert) 时采集）。`LoadingTick` 据此决定是否遍历驱动，
    /// 空集合时零开销跳过（与 `anim_widget_ids` 同构的快路径）。
    tickable_ids: HashSet<u64>,
    /// 需要重注册 overlay 的 widget ID（Select filterable 模式下 filter_text 变化时设置）
    pending_overlay_reregister: HashSet<u64>,
    /// ScrollView 内部（不在顶层 widgets 中）已展开 Select 的 widget 指针映射。
    /// 内部 Select 的 Overlay 由 ScrollView 冒泡注册，命中/外部收起时需通过此表
    /// 解析到实际 widget（顶层 widgets 查不到）。
    overlay_inner_sources: HashMap<u64, WidgetPtr>,
    /// 需要处理鼠标移动的 widget id 列表（懒缓存，见 mouse_handled_ids）。
    /// handle_mouse_move 原本遍历全部 self.widgets 并对每个做一长串 downcast，
    /// 对 Image/Divider 等无鼠标逻辑的组件纯属浪费；这里只缓存实现了 hover/点击逻辑的类型，
    /// 把每次鼠标移动的遍历与 downcast 开销从 O(全部widget) 降到 O(可交互widget)。
    mouse_ids: RefCell<Option<Vec<u64>>>,
    /// 表单绑定值回写源缓存：`(主注册表绑定控件 id, 宿主控件 id)`。
    /// `get_input_bindings` 原本每轮回写都遍历全部 widgets 并对每个做多类型 downcast，
    /// 还逐宿主探测 4 类浮层/面板。这里将「可能贡献绑定值的控件位置」缓存为两份短表：
    /// 主表按 `reverse_bindings` + 控件类型筛选；宿主表缓存 Dialog/Drawer/FloatLayout/Splitter
    /// 的 id，其内部子件仍实时读取 `inner_widget_entries()`，避免内容重建时缓存过期。
    binding_source_cache: RefCell<Option<(Vec<u64>, Vec<u64>)>>,
    /// 表单字段映射：field_widget_id -> form_item_widget_id（用于失焦/变更自动校验）
    form_fields: HashMap<u64, u64>,
    /// 所有 FormItem 的 widget id（保持声明顺序，供整体校验/重置遍历）
    form_item_ids: Vec<u64>,
    /// 表单字段初始值快照：field_widget_id -> value（供 resetFields 还原）
    form_initial_values: HashMap<u64, String>,
    /// Canvas 高频鼠标事件（`@mousedrag`/`@mousemove`）上一次实际派发的时刻，按画布 widget id 记录。
    /// 配合 [`crate::component::widget::canvas::Canvas::event_throttle_ms`] 实现前缘节流：距上次派发
    /// 不足节流间隔的采样点被丢弃。时间戳置于注册表而非 Canvas，保持 Canvas 组件无状态约定。
    canvas_event_last_at: HashMap<u64, crate::common::time_compat::Instant>,
    /// 当前被光标悬停命中的 MouseArea widget id（QML containsMouse 状态机）。
    /// 用于在纯光标移动时比较前后命中区域，派发 @mouseenter/@mouseleave（进入/离开）
    /// 与 @mousemove（位置变化）。仅 hover-enabled 的 MouseArea 参与。
    mouse_area_hover: Option<u64>,
    /// 声明了 `@globalkeydown` 的组件 id（通常是 shell/根容器）：无论焦点在哪个组件，
    /// 只要窗口在前台收到按键，都会向这些 id 派发 `GlobalKeyDown`（value=组合编码），
    /// 由回调内部自行 match 关心的组合键。
    global_keydown_widgets: HashSet<u64>,
    /// 声明了 `@globalkeyup` 的组件 id（与 `global_keydown_widgets` 对称）。
    global_keyup_widgets: HashSet<u64>,
    /// 经 [`WidgetFactory::register_global_shortcut`] 编程式注册的精确组合快捷键：
    /// ([`Shortcut`] 枚举, 合成 widget id)。命中时对合成 id 派发 `GlobalKeyDown`，
    /// 该 id 已在 `callback_handlers` 里以 (合成 id, GlobalKeyDown)->处理函数名 登记，
    /// 因而无需组件实体即可路由到 View 的 `#[callback]` 方法。
    /// 组合键用枚举而非字符串比较：拼写错误无法构造，去重/命中判定走 `PartialEq`。
    global_shortcuts: Vec<(Shortcut, u64)>,
    ///  A2 内部拖拽（DnD）会话协调器（复用 A1 `DragCoordinator`），独立于各组件自理拖拽。
    drag: crate::event::drag::DragCoordinator,
    ///  M32 通用手势识别器（纯几何+时间状态机，不持视图锁）。仅 `gesture-enabled` 的组件
    /// 把按下/移动/抬起喂进来，产生 Tap/Pan/Pinch 等事件并入事件流；不做大爆炸替换。
    gesture: crate::event::gesture::GestureRecognizer,
    ///  M32 声明 `gesture-enabled` 的组件 id（DSL 静态字面量 + 运行期 `{{}}` 双路径填充）。
    gesture_ids: HashSet<u64>,
    ///  A2 当前命中的放置落点 id（供 Overlay 幽灵/落点高亮；每帧移动刷新）。
    drag_last_target: Option<u64>,
    ///  A2 声明为可拖拽源的组件 id（A3 DSL `draggable` 经双路径填充）。
    draggable_ids: HashSet<u64>,
    ///  A2 声明为放置落点的组件 id（A3 DSL `drop-target` 经双路径填充）。
    drop_target_ids: HashSet<u64>,
    ///  拖拽幽灵影像状态（Active 时随光标更新、抬起/取消清空）。None 表示无行级预览。
    drag_ghost: Option<DragGhost>,
    ///  A3 拖拽源行的完整数据（类型擦除），按下时快照、`@drop` 事件携带供 downcast。
    drag_source_any: Option<Box<dyn std::any::Any + Send + Sync>>,
    ///  拖拽插入指示线矩形（屏幕坐标 `(x,y,w,h)`）：拖拽悬停行级落点时刷新，Overlay 绘横线。
    drag_insert_rect: Option<(f32, f32, f32, f32)>,
    /// P2-8 辅助线层当前状态 `(viewport, lines)`：与上一次相同则只标脏重绘，避免整层重快照。
    guide_lines_state: Option<GuideLinesState>,
    ///  起拖时的源行/项索引（协调器在 release 内即复位载荷，故在此另存一份）。
    drag_source_index: Option<usize>,
    ///  **实际拥有被拖项的组件** `(id, 指针, 坐标折算偏移)`：顶层自身（如 Tab 标签头）或
    /// 下钻命中的内部子件（如 Tab 页面里的 List 行）。同源判定与自动接管都以该指针为准，
    /// 容器不会误吞内层组件的重排；`偏移` 为「窗口坐标 → 该组件自身空间」折算量（顶层恒为 `(0,0)`）。
    drag_source_owner: Option<(u64, WidgetPtr, (f32, f32))>,
    ///  框架自动接管已完成的同源重排：`(组件 id, from, to)`，
    /// 供 app 层在本次事件派发后把新顺序回写 View 绑定模型（模型仍为权威源）。
    dnd_reorder_pending: Option<(u64, usize, usize)>,
    ///  常驻层把手：把手组件 id → `(层 ui_name, 语义)`（DSL `layer-dock`/`layer-strip` 登记）。
    /// 拖起这些组件不为了搬数据，而是请求框架改该常驻层的停靠位/条带厚度。
    layer_handles: HashMap<u64, (String, crate::ui::persistent_layer::LayerHandleMode)>,
    ///  本次把手拖放排出的请求（含释放点）：app 层取出后调
    /// [`crate::ui::persistent_layer::apply_layer_drag`] 落地并触发重排。
    dnd_layer_pending: Option<crate::ui::persistent_layer::LayerDragRequest>,
    /// 本轮鼠标移动汇总出的光标形状意图（`None` = 无组件表态，沿用系统默认）。
    /// 由 `handle_mouse_move` 开头清零、命中循环末尾写入。
    cursor_shape: Option<crate::operation::cursor::CursorShape>,
    /// 上一次已交窗口应用的光标形状（与 `cursor_shape` 比较以去重，
    /// 使 OS 光标设置只在**变化**时发生，而非每次鼠标移动都调）。
    cursor_applied: Option<crate::operation::cursor::CursorShape>,
    /// 底层（非 ScrollView）Tooltip 悬停气泡状态机：当前正被光标悬停、且已在 Overlay 层
    /// 注册气泡的顶层 Tooltip widget id（`None` = 无）。`handle_mouse_move` 命中循环按矩形
    /// 命中刷新：进入目标区即注册气泡 Overlay、离开即注销，与 ScrollView 内部同构，但作用于
    /// 全局注册表里的顶层 Tooltip（工具条等普通布局因此也能悬浮弹提示，不再受 ScrollView 限制）。
    base_tooltip_hover: Option<u64>,
    /// （Option C 真父链冒泡）：主递归构建期登记的「子件 widget id → 直接父容器 widget id」
    /// 单向映射。仅覆盖经 [`WidgetFactory::build_widgets_recursive`](crate::ui::widget_factory::WidgetFactory)
    /// 主递归落入本注册表的组件（顶层 `Window`/布局容器 `VLayout`/`HLayout`/`BoxLayout` 及其中嵌套件）；
    /// 由宿主内部创建持有的子件（ScrollView 内容 / Dialog、Splitter、Tab 页内件）**不进主表、无此父链**，
    /// 其冒泡语义仍由各自宿主的 `take_pending_events()` 上抛承担（本映射不介入，避免与既有单层上抛双轨）。
    /// 冒泡检测见 [`WidgetRegistry::bubble_events`]。整树重建（`clear`）后由构建期重放，无需手动清旧。
    widget_parents: HashMap<u64, u64>,
    /// P1-4 单节点 patch 运行期隐藏集合：`visible: false` 直接改现有控件时登记，
    /// 渲染递归与脏帧跳过该子树（不做文本重解析）。整树重建随 `clear` 复位。
    hidden_widgets: HashSet<u64>,
    ///  冒泡阻断配置：widget id → 该件声明「命中后哪些事件不再上抛父链」的集合。
    /// DSL `stop-propagation`（E2）与 `global_api::set_widget_stop_propagation`（E3）是它的两个写入端，
    /// 读取端只有 [`WidgetRegistry::bubble_events`] 一处（保证「两套配置、一套阻断实现」不分叉）。
    stop_propagation_config: HashMap<u64, StopPropagation>,
    /// 主树 Badge 组件 id 收集表（整页末尾统一合成徽标标记用，见 [`Self::render_badge_marks`]）。
    /// 由 `WidgetFactory::render_widgets_recursive` 在主递归命中 Badge 时追加其 `layout.id`；
    /// `render_tree_for_view_sync` 每次整树渲染入口先 [`Self::reset_badge_marks`] 再收集，
    /// 故始终只反映本视图**主树**的徽标——ScrollView/Splitter/Tab/Dialog 自渲染子树内的
    /// 徽标不经主递归、天然不入表，其标记仍由宿主按视口裁剪内联绘制，不受末尾统一合成影响。
    /// 存 id（非指针）：已销毁的徽标经 [`Self::get`] 落空自动跳过，无悬垂引用；
    /// 用 [`RefCell`] 内部可变（同 `mouse_ids` 范式），使 `render_widgets_recursive(&self)` 可登记。
    badge_mark_widget_ids: RefCell<Vec<u64>>,
    ///  焦点链的**源树快照**：由 `WidgetFactory` 在每次顶层建表后写入本视图折叠完毕的
    /// `Vec<Component>`（[`Self::set_focus_source`]）。[`Self::current_focus_chain`] 据此前序遍历、
    /// 结合主注册表实际建件情况现算焦点链，故 Tab 每次按键都拿到最新链（重建件后自动反映）。
    /// 只作源树只读快照、不参与渲染/命中，不改既有 widget 生命周期。
    focus_source: Vec<Component>,
    /// 视图首次解析时（未经 Repeater 展开 / 布局绑定烘值）的 Dialog 宿主模板列表。
    /// 由 `ViewInfo::new` 在建件完成后登记；显式显示弹框前按 DSL `id` / `name` 反查主注册表
    /// widget id 并刷新 `Dialog::content_host`，避免复用同一弹框时残留上一轮烘入的字面值。
    /// 不随 `clear()` 清空。
    original_dialog_templates: Vec<Component>,
    ///  **中心焦点指针**：当前拥有键盘焦点的 widget id（`None`=无）。
    /// 与逐件 `is_focused` 取并集：文本件仍需自身 `is_focused` 才能编辑，本指针则统一驱动
    /// Tab 遍历起点、通用焦点环绘制与浮层焦点归还。写入点：Tab 遍历、[`Self::clear_base_layer_focus_and_hover`]
    /// 末尾归位、鼠标点击后经 [`Self::focus_id_hit_in_chain`] 按几何命中回填。
    focused_id: Option<u64>,
    /// **焦点来源旗标**：`true` = 最近一次聚焦来自键盘遍历（Tab/Shift-Tab），`false` =
    /// 指针路径（鼠标命中回填、模态归还）或当前无焦点。通用焦点环只认键盘来源（`focus-visible` 语义）：
    /// 鼠标点一下表行内链接就把整张表圈上 2px 蓝框，是业务侧反复反馈的「多余的蓝色方框」。
    focus_from_keyboard: bool,
    ///  模态焦点域栈：浮层（Dialog/Drawer/FloatLayout）打开时压入一帧，记录打开前焦点
    /// 与该浮层的可聚焦件作用域；Tab 遍历在栈非空时**封闭**于栈顶作用域、关闭时**归还** opener 焦点。
    /// 用栈天然支持嵌套（两层 Dialog 各压各弹）。
    modal_stack: Vec<ModalFrame>,
    ///  **当前**事件派发期间换入主表的浮层宿主内容子件作用域（`None` = 不在作用域内）。
    /// 由 [`Self::begin_host_scope`] 在通用链入口置入、[`Self::end_host_scope`] 在派发末尾换回真实主表。
    /// 作用域内被读的门：Overlay 命中/遮挡判定（宿主自身条目视为透明）、基座循环的宿主转发臂
    /// （避免宿主把自己刚被子件消费过的点击再吞成「关闭/重注册」）。
    host_scope: Option<HostScopeState>,
    ///  上一次**按下**命中的浮层宿主 id：抬起/拖拽必须回到同一宿主作用域，
    /// 否则「在抽屉里按下 Slider、拖出面板再松手」会丢复位（按下与抬起分属两次派发，
    /// 抬起点已不在子件矩形内 ⇒ 不能再靠坐标重新判定）。
    last_press_host: Option<u64>,
    /// 最后一次已知的指针位置（窗口坐标）。窗口失焦/视图切换等失配收尾时用它作为
    /// 补发 `@mouseup` 的约定坐标（见 [`Self::finish_dangling_mouse_gesture`]）。
    last_pointer_pos: Option<(f32, f32)>,
    // =============================  状态机与隐式动画 =============================
    //
    // 以下四个声明表由 `WidgetFactory::register_view_with_box` 经 `collect_state_declarations` 构建期
    // 摘除解析后写入（`set_state_declarations`），按**宿主 widget id** 分组。⚠ [`Self::clear`] 不清这四张表：
    // resize/热重载走 `build_widgets_for_view_sync` 传入的 `view_info.components` 已不含结构标签、且复用同一
    // registry Arc，若随 `clear()` 抹掉则重建后声明丢失、状态机永久失效。宿主 id = `Component.id`（跨重建稳定）。
    /// 宿主 id → 命名视觉状态列表（声明顺序即优先级，`reconcile_states` 取首个 `when` 为真者）。
    visual_states: HashMap<u64, Vec<crate::app::state::VisualStateDef>>,
    /// 宿主 id → 状态跃变过渡列表（跃变时逐覆盖属性匹配 `from`/`to`/`property`）。
    state_transitions: HashMap<u64, Vec<crate::app::state::StateTransitionDef>>,
    /// 宿主 id → 隐式动画列表（`set_widget_attr` 写入时匹配 `property`）。
    implicit_anims: HashMap<u64, Vec<crate::app::state::ImplicitAnimDef>>,
    /// 宿主 id → `(属性名 → 基态字面量)`：补间 `from` 与状态回基态的回落来源（`attr_value_memo` 未命中时）。
    state_base_values: HashMap<u64, HashMap<String, String>>,
    /// 每宿主上一激活状态名（`None` = 基态）。`reconcile_states` 据此判跃变；同样不随 `clear()` 清，
    /// 使 resize 后仍记得当前态、不重复下发。
    active_state: HashMap<u64, Option<String>>,
    /// 在途补间（状态过渡 + 隐式动画共用一条时间轴），由 `tick_loading_widgets` 每帧驱动。
    /// 随 `clear()` 清空（整树重建 = 新实例，旧补间目标已失效）。
    active_tweens: Vec<StateTween>,
    /// 本轮是否处于高频回调派发中（= `callback_pump::is_high_frequency`）：为真时状态过渡与隐式
    /// 动画一律落立即赋值、不起补间（V4「高频零补间」）。由 `invoke_callback` 前后置/清。
    pub(crate) in_high_freq_round: bool,
    /// 上一次已下发给 OS 输入法候选窗的**物理像素**光标矩形 `(x, y, w, h)`。
    /// 仅用于去重——同值不重复调 winit `set_ime_cursor_area`（IME / 点击链每次都可能触发上报）。
    /// 随 `clear()` 无需清（重建后首个焦点件矩形大概率变化，自然重报；即便同值也只是省一次 no-op 下发）。
    last_ime_cursor_rect: Option<(i32, i32, u32, u32)>,
    // =============================  IME 提交回声抑制（切换输入法重复输入）=============================
    //
    // 现象：Input/TextArea 组字过程中切换输入法（Windows Ctrl+Shift / Shift 中英切换，Android
    // 换第三方输入法 App）后，同一段提交文本被写入两遍。框架的 Commit 链与字符链各自都是
    // 单通道写入（桌面 `Ime::Commit` → handle_ime_commit、`KeyPressEvent` → handle_char_input；
    // Android `commitText` → ImeText(kind=0)），重复来自**平台/输入法在切换时把同一串文本经
    // 两条通道各送一次**（Windows：提交串的 WM_CHAR 会挂到确认键的 pending keydown 上，
    // logical_key 变成同串 `Key::Character`；或 winit 对 WM_IME_COMPOSITION /
    // WM_IME_ENDCOMPOSITION 的状态机把结果串提交两次；Android：切换时旧 IME 的 commitText
    // 与系统 finishComposingText 补提交各送一次），不是框架写了两遍 ⇒ 在编辑链入口做回声去重。
    //
    // 两条判据都刻意收紧到「零误伤正常打字」：
    // - Commit-vs-Commit：两次提交**逐字相同**且其间**没有出现过非空合成串**——合法的再次
    //   提交必先重新组字（拼音/五笔都会先 setComposingText），不经组字的逐字相同连投只出现在
    //   平台回声里。误伤面：语音/手写等「不经合成直投」的输入法连写同一个字（罕见，debug! 可查）。
    // - Commit-vs-字符回声：提交后紧随的字符键事件若**逐字命中**刚提交串的未消费部分才抑制，
    //   且**只认非 ASCII**——合成串里的字母键在组字态被 IME 吃掉、永远不会经字符通道到达；
    //   切换到英文模式后接着打的首字母（ASCII）永不匹配 ⇒ 不存在「吞掉切英文后第一个字母」。
    //   任一不匹配立即清护栏，正常输入零影响。
    /// 最近一次经编辑链上屏的提交文本（Commit-vs-Commit 去重判据）。
    last_ime_commit: Option<String>,
    /// 最近一次提交之后是否出现过**非空**合成串（真源：`handle_ime_preedit` 的 Some(非空)）。
    ime_composed_since_commit: bool,
    /// 刚提交文本中尚待按字符通道回声消费的剩余部分（Commit-vs-字符回声判据，仅非 ASCII 提交登记）。
    ime_commit_echo_pending: Option<String>,
    // =============================  组件级透明度（DSL 通用属性 `opacity`）=============================
    //
    // 本注册表**不持有**透明度数据：per-id 的自身 alpha 只存在于模块级唯一真源
    // [`set_widget_alpha_own`] / [`widget_alpha_own`]（建件点 `create_widget` seed），
    // 理由是宿主自绘的内层子件不进主注册表、却同样要能独立透明 ⇒ 宿主拿不到 registry。
    // 下面的方法只是「注册表才有的信息」的封装：`widget_alpha_effective` 需要父链
    // （`widget_parents` 在本表里），其余都是转发。
}

///  某组件的冒泡阻断范围（`stop_propagation_config` 的值域）。
///
/// 只表达「阻断哪些事件类型」，不含「是否阻断」之外的语义；`All` = 该件全部可冒泡事件都阻断，
/// `Events` = 仅列出的事件类型阻断（其余照旧上抛）。DSL 与 global_api 双通道折叠成同一种形态，
/// 由 [`WidgetRegistry::is_stop_configured`] 统一判定，杜绝两套判断口径漂移。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopPropagation {
    /// 阻断该件全部可冒泡事件（DSL `stop-propagation: true`）。
    All,
    /// 仅阻断列出的事件类型（DSL `stop-propagation: "click,change"` / `set_widget_stop_propagation(&[..])`）。
    Events(std::collections::HashSet<EventType>),
}

impl StopPropagation {
    /// 给定事件类型是否落在本件的阻断范围内。
    pub fn blocks(&self, event_type: EventType) -> bool {
        match self {
            StopPropagation::All => true,
            StopPropagation::Events(set) => set.contains(&event_type),
        }
    }
}

///  模态焦点域栈帧：一个打开的浮层（Dialog/Drawer/FloatLayout）对应一帧。
///
/// - `source_id`：宿主浮层的 widget id（供关闭时反查归还）；
/// - `opener_focus`：打开前的中心焦点 id（关闭后归还目标，判据 2 后半）；
/// - `scope_ids`：该浮层聚焦域内的可聚焦件 id（主注册表件按 id、浮层内部件经
///   `focusable_inner_ids` 钩子取），Tab 在栈非空时只在此子序列内循环（判据 1 前半：出不去）。
pub struct ModalFrame {
    pub source_id: u64,
    pub opener_focus: Option<u64>,
    pub scope_ids: Vec<u64>,
}

///  一次事件派发期间的「浮层宿主内容子件临时主表化」状态（见 [`Widget::host_content_children`]）。
///
/// 只做一件事：把宿主的 `Vec<(id, 子件)>` **换入** `WidgetRegistry::widgets`，让覆盖 35+ 组件的
/// 通用分发链原样服务这些子件，派发结束再把换出前的真实主表放回。子件坐标即窗口绝对坐标，
/// 故通用链的矩形命中、焦点链、Overlay 注册全部天然成立，无需宿主各写一份白名单分发。
pub struct HostScopeState {
    /// 换入作用域的宿主（Dialog / Drawer）widget id。
    pub host_id: u64,
    /// 换入的子件 id 集合：结束时据此识别「哪些条目是本轮临时件」，做 Overlay 源迁移与焦点回填。
    pub child_ids: HashSet<u64>,
    /// 被换出的真实主表，结束时原样放回（只换 `widgets` 一项，其余注册表状态全程不动）。
    saved_widgets: HashMap<u64, WidgetPtr>,
}

/// 一条在途补间（状态过渡与隐式动画共用）。与 `PropertyAnimation` 同一 `EasingCurve`+时间轴口径，
/// 但轻量为「向宿主某属性写值」——不建可视件。由 `tick_loading_widgets` 每帧按 `now_ms` 推进：
/// `progress = (now_ms - start_ms) / duration_ms`（钳到 1），经 `easing.apply` 得缓动进度，对 `from`/`to`
/// 两个 `TweenValue` 逐帧插值写回目标件；`progress>=1` 即完成并从 `active_tweens` 移除、终值固化进 `attr_value_memo`。
pub struct StateTween {
    /// 目标宿主 widget id。
    pub target: u64,
    /// 目标属性名。
    pub attr: String,
    /// 起始值（已从字符串解析）。
    pub from: crate::component::widget::property_animation::TweenValue,
    /// 目标值（已解析）。
    pub to: crate::component::widget::property_animation::TweenValue,
    /// 补间时长（毫秒）。
    pub duration_ms: u64,
    /// 缓动曲线。
    pub easing: crate::component::widget::property_animation::EasingCurve,
    /// 起补时刻（`tick_loading_widgets` 首次见到的 `now_ms`；0 = 尚未锚定）。
    pub start_ms: u64,
}

/// 把 `when` 经唯一求值器得到的字符串折成布尔真值。口径对齐 `interp::truth`（求值失败由
/// 调用侧的 `None` 分支处理 ⇒ 不激活）：空串 / `"false"`（不分大小写）为假；可转数者按 `!= 0`；
/// 其余非空串（含比较/逻辑表达式求出的 `"true"`）为真。仅依赖视图字段真值，不引入第二求值器。
fn when_truthy(val: &str) -> bool {
    let t = val.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("false") {
        return false;
    }
    if let Ok(n) = t.parse::<f64>() {
        return n != 0.0;
    }
    true
}

/// 「状态覆盖与 `{{}}` 绑定争同一属性」的去重告警表（同 `(host, attr)` 只 `warn` 一次，
/// 口径对齐 [`warn_unknown_tag_once`]，避免每轮跃变刷屏）。
static STATE_CONFLICT_WARNED: once_cell::sync::Lazy<std::sync::RwLock<HashSet<String>>> =
    once_cell::sync::Lazy::new(|| std::sync::RwLock::new(HashSet::new()));

/// 某宿主某属性同时被状态覆盖块与 `{{}}` 绑定声明时告警一次（绑定优先、状态让位）。
fn warn_state_conflict_once(host: u64, attr: &str) {
    let key = format!("{host}\u{1}{attr}");
    let need_warn = {
        let mut set = STATE_CONFLICT_WARNED.write().unwrap();
        set.insert(key)
    };
    if need_warn {
        tracing::warn!(
            "宿主 {} 的属性 `{}` 同时被 VisualState 覆盖块与模板绑定声明——绑定优先，状态覆盖已跳过（不生效）",
            host,
            attr
        );
    }
}

// ====================  焦点链（纯函数，供无头单测与运行期共用）====================

/// 读组件布尔属性：`true`/`false`；缺省返回 `None` 表示「未声明」，由调用方决定默认。
/// 兼容 `AttrValue::Bool` 与字符串 `"true"`/`"false"` 两种存法。
fn focus_attr_bool(c: &Component, name: &str) -> Option<bool> {
    match c.attributes.get(name) {
        Some(AttrValue::Bool(b)) => Some(*b),
        Some(AttrValue::String(s)) => match s.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// 读组件数值属性（`tab-index` 用）。
fn focus_attr_number(c: &Component, name: &str) -> Option<f32> {
    match c.attributes.get(name) {
        Some(AttrValue::Number(n, _)) => Some(*n),
        _ => None,
    }
}

/// 从源组件树**前序遍历**收集可聚焦件的 widget id，产出 Tab 焦点链。纯函数、可单测。
///
/// 入链条件（全满足）：
/// - `focus_util::is_focusable_tag(tag)` 命中白名单；
/// - 未 `hidden`（复用 `locate::is_hidden_component` 级联口径，命中即整棵子树跳过）；
/// - `visible != false`、`enabled != false`、`disabled != false`；
/// - 未显式 `focusable: false`（逐件 opt-out）；
/// - `is_built(id)` 为真（该 id 已在主注册表建件；宿主内部件不在主表 ⇒ 跳过，交 K2 作用域处理）。
///
/// 排序键：`tab-index>0` 者按升序优先；其余（`<=0`/缺省）按树序，稳定排在 `>0` 组之后。
pub fn collect_focus_chain(components: &[Component], is_built: &dyn Fn(u64) -> bool) -> Vec<u64> {
    let mut hits: Vec<(i64, u64, u64)> = Vec::new(); // (tab_index, 树序, id)
    let mut seq: u64 = 0;
    collect_focus_walk(components, is_built, &mut hits, &mut seq);
    hits.sort_by(|a, b| {
        let ga = if a.0 > 0 { 0 } else { 1 };
        let gb = if b.0 > 0 { 0 } else { 1 };
        ga.cmp(&gb)
            .then_with(|| if a.0 > 0 && b.0 > 0 { a.0.cmp(&b.0) } else { a.1.cmp(&b.1) })
    });
    hits.into_iter().map(|(_, _, id)| id).collect()
}

/// [`collect_focus_chain`] 的前序递归体（独立成函数以便携带 `seq` 计数跨子树连续）。
fn collect_focus_walk(
    components: &[Component],
    is_built: &dyn Fn(u64) -> bool,
    hits: &mut Vec<(i64, u64, u64)>,
    seq: &mut u64,
) {
    for c in components {
        // hidden 级联截断（与建件/布局同口径）：命中即整棵子树不入链。
        if huiyu_gui_ui::tree::locate::is_hidden_component(c) {
            continue;
        }
        let visible_ok = focus_attr_bool(c, "visible").unwrap_or(true);
        let enabled_ok =
            focus_attr_bool(c, "enabled").unwrap_or(true) && !focus_attr_bool(c, "disabled").unwrap_or(false);
        let focusable_opt_out = focus_attr_bool(c, "focusable") == Some(false);
        if crate::component::widget::focus_util::is_focusable_tag(&c.tag)
            && visible_ok
            && enabled_ok
            && !focusable_opt_out
            && is_built(c.id)
        {
            *seq += 1;
            let ti = focus_attr_number(c, "tab-index").unwrap_or(0.0) as i64;
            hits.push((ti, *seq, c.id));
        }
        collect_focus_walk(&c.children, is_built, hits, seq);
    }
}

/// 在源树快照里按 id 前序查 tag（供 Tab 放行判定、焦点环是否自绘判定、键盘激活判定共用）。
fn find_tag_walk(components: &[Component], id: u64) -> Option<String> {
    for c in components {
        if c.id == id {
            return Some(c.tag.clone());
        }
        if let Some(t) = find_tag_walk(&c.children, id) {
            return Some(t);
        }
    }
    None
}

/// 在源组件树里按 id 查 `@click` 处理器名（供通用点击链为声明了 `@click` 的
/// 非内置可点击件——如 HLayout/Layout/Label/Image——补派事件）。
fn find_click_handler_walk(components: &[Component], id: u64) -> Option<String> {
    for c in components {
        if c.id == id {
            if let Some(AttrValue::String(h)) = c.attributes.get("@click") {
                return Some(h.clone());
            }
            return None;
        }
        if let Some(h) = find_click_handler_walk(&c.children, id) {
            return Some(h);
        }
    }
    None
}

/// 在源组件树里按 id 查找「根 → 目标」的组件路径（供 P1-6 落点语义定位容器）。
fn find_component_path(components: &[Component], id: u64) -> Option<Vec<&Component>> {
    for c in components {
        if c.id == id {
            return Some(vec![c]);
        }
        if let Some(mut tail) = find_component_path(&c.children, id) {
            let mut path = Vec::with_capacity(tail.len() + 1);
            path.push(c);
            path.append(&mut tail);
            return Some(path);
        }
    }
    None
}

// ====================  无障碍树遍历（纯函数，供门面与无头单测共用）====================

/// 读组件文本属性（`accessible-name`/`accessible-role` 及回退的 `text`/`label`/`title` 用）。
/// 兼容以字符串形态存的字面量/插值/模板/表达式；其余类型视为未声明。
fn a11y_attr_text(c: &Component, name: &str) -> Option<String> {
    match c.attributes.get(name) {
        Some(AttrValue::String(s))
        | Some(AttrValue::Interpolation(s))
        | Some(AttrValue::Template(s))
        | Some(AttrValue::Expression(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 标签 → 默认可访问性角色（未写 `accessible-role` 时的兜底映射；不在此表者出 `generic`）。
/// 口径见 `documents/zh/accessibility.md`，刻意与 K1 可聚焦白名单解耦（角色描述语义、非可聚焦性）。
pub fn default_a11y_role(tag: &str) -> String {
    let r = match tag {
        "Button" => "button",
        "Input" | "TextArea" => "textbox",
        "Label" => "text",
        "CheckBox" => "checkbox",
        "List" => "list",
        "Table" => "table",
        "Tree" => "tree",
        _ => "generic",
    };
    r.to_string()
}

/// 从源组件树**前序遍历**产出无障碍树节点集合（[`crate::component::widget::a11y::A11yNode`]）。纯函数、可单测。
///
/// 逐节点规则（见 `documents/zh/accessibility.md`）：
/// - `accessible-hidden: true` ⇒ **整节点连同子树不进树**（判据 4）；
/// - `role` = `accessible-role`，否则 [`default_a11y_role`] 按 tag 映射；
/// - `name` = `accessible-name`，否则回退 `text`/`label`/`title`；
/// - `enabled` = `enabled`（缺省 `true`）且非 `disabled`（缺省 `false`）——禁用件仍进树、带状态位；
/// - `visible` = 非 `is_hidden_component`（框架 `hidden`）且 `visible != false`；
/// - `hidden_from_a11y` 恒 `false`（命中者已被首条剔除）。
pub fn build_a11y_nodes(components: &[Component]) -> Vec<crate::component::widget::a11y::A11yNode> {
    let mut out = Vec::new();
    for c in components {
        if focus_attr_bool(c, "accessible-hidden") == Some(true) {
            continue;
        }
        let role = a11y_attr_text(c, "accessible-role").unwrap_or_else(|| default_a11y_role(&c.tag));
        let name = a11y_attr_text(c, "accessible-name")
            .or_else(|| a11y_attr_text(c, "text"))
            .or_else(|| a11y_attr_text(c, "label"))
            .or_else(|| a11y_attr_text(c, "title"));
        let enabled =
            focus_attr_bool(c, "enabled").unwrap_or(true) && !focus_attr_bool(c, "disabled").unwrap_or(false);
        let visible = !huiyu_gui_ui::tree::locate::is_hidden_component(c)
            && focus_attr_bool(c, "visible").unwrap_or(true);
        let children = build_a11y_nodes(&c.children);
        out.push(crate::component::widget::a11y::A11yNode {
            role,
            name,
            enabled,
            visible,
            hidden_from_a11y: false,
            children,
        });
    }
    out
}

// ====================  焦点链（registry 级行为）====================
impl WidgetRegistry {
    /// 写入源树快照：`WidgetFactory` 每次顶层建表后调用，把本视图折叠完毕的 `Vec<Component>` 存入，
    /// 供 `current_focus_chain` 现算焦点链。只作只读快照，不参与渲染/命中，不改 widget 生命周期。
    pub fn set_focus_source(&mut self, components: &[Component]) {
        self.focus_source = components.to_vec();
    }

    /// 现算当前 Tab 焦点链（每次按键都反映最新建件情况：重建件后自动纳入）。
    pub fn current_focus_chain(&self) -> Vec<u64> {
        collect_focus_chain(&self.focus_source, &|id| self.widgets.contains_key(&id))
    }

    /// 按 id 在源树快照里查 tag。
    pub fn find_tag_in_focus_source(&self, id: u64) -> Option<String> {
        find_tag_walk(&self.focus_source, id)
    }

    /// 按 id 查 DSL 源树声明的 `@click` 处理器名（含浮层宿主内容子件）。
    pub fn find_click_handler_in_source(&self, id: u64) -> Option<String> {
        find_click_handler_walk(&self.focus_source, id)
    }

    /// 当前焦点件是否为「合法吃 Tab 缩进」的文本编辑器（Code/TextArea/RichEditor）。
    fn focused_is_text_editor(&self) -> bool {
        match self.focused_id {
            Some(id) => self
                .find_tag_in_focus_source(id)
                .map(|t| crate::component::widget::focus_util::eats_tab_for_indent_tag(&t))
                .unwrap_or(false),
            None => false,
        }
    }

    /// 给定 id 的件是否可点击（合成键盘 `@click` 的前置判定；`as_clickable` 需可变借用）。
    fn widget_is_clickable(&self, id: u64) -> bool {
        let Some(wptr) = self.resolve_widget_by_id(id) else {
            return false;
        };
        match wptr.lock() {
            Ok(mut w) => w.as_clickable().is_some(),
            Err(_) => false,
        }
    }

    /// 设/清某件**自身**的焦点态（仅 Input/TextArea/RichEditor/Code 有 `set_focused`、Select 有 `is_focused`）。
    /// 这些件靠自身焦点态绘制聚焦边界，故 Tab 落焦时需置起；其余可聚焦件无自带焦点态，交通用焦点环
    /// （[`render_focus_ring`]）反映，无需在此置位。
    fn set_widget_focused_state(&mut self, id: u64, focused: bool) {
        use crate::component::widget::{
            code::Code, input::Input, rich_text::RichEditor, select::Select, textarea::TextArea,
        };
        let Some(wptr) = self.resolve_widget_by_id(id) else {
            return;
        };
        if let Ok(mut w) = wptr.lock() {
            if let Some(input) = w.as_any_mut().downcast_mut::<Input>() {
                input.set_focused(focused);
            } else if let Some(ta) = w.as_any_mut().downcast_mut::<TextArea>() {
                ta.set_focused(focused);
            } else if let Some(re) = w.as_any_mut().downcast_mut::<RichEditor>() {
                re.set_focused(focused);
            } else if let Some(code) = w.as_any_mut().downcast_mut::<Code>() {
                code.set_focused(focused);
            } else if let Some(sel) = w.as_any_mut().downcast_mut::<Select>() {
                sel.is_focused = focused;
            } else {
                return;
            }
            // 补丁：焦点落进任何可聚焦件 ⇒ IME 回声护栏整组复位。护栏语义是
            // 「同一次焦点会话内、毫秒级的平台回声」，焦点一旦迁移（Tab 环 / 模态归还），
            // 旧护栏对新宿主就只剩误吞风险（回声必在焦点迁移前随提交批次抵达，
            // 跨焦点迁移动作到达的同文提交只能是合法新输入）。
            if focused {
                self.reset_ime_echo_guard();
            }
            self.dirty_widgets.insert(id);
        }
    }

    /// IME 回声护栏整组复位（焦点迁移 / 整树重建后的新会话起点）。
    /// 三件齐清：同文提交基线、组字旗标、未消费完的字符回声残余。
    fn reset_ime_echo_guard(&mut self) {
        self.last_ime_commit = None;
        self.ime_composed_since_commit = false;
        self.ime_commit_echo_pending = None;
    }

    /// 有效焦点链：K2 模态栈非空时**封闭**于栈顶作用域（主链按 `scope_ids` 过滤）；否则取全链。
    fn effective_focus_chain(&self) -> Vec<u64> {
        match self.modal_stack.last() {
            None => self.current_focus_chain(),
            Some(frame) => {
                let scoped: Vec<u64> = self
                    .current_focus_chain()
                    .into_iter()
                    .filter(|id| frame.scope_ids.contains(id))
                    .collect();
                // 栈顶作用域件可能全为浮层内部件（不在主注册表 ⇒ 主链过滤后为空）⇒ 退化用 scope 原序，
                // 保证 Tab 仍在域内循环（判据 1 前半：出不去）。
                if scoped.is_empty() {
                    frame.scope_ids.clone()
                } else {
                    scoped
                }
            }
        }
    }

    /// 纯逻辑沿链前后移动（环绕）：给定链与当前 id、方向，返回新 id；空链返回 `None`。
    /// 当前 id 不在链上（如件已销毁/被过滤）⇒ forward 取链首、backward 取链尾。
    fn advance_focus(chain: &[u64], current: Option<u64>, forward: bool) -> Option<u64> {
        if chain.is_empty() {
            return None;
        }
        let len = chain.len();
        match current.and_then(|c| chain.iter().position(|&x| x == c)) {
            None => Some(if forward { chain[0] } else { chain[len - 1] }),
            Some(i) => Some(if forward {
                chain[(i + 1) % len]
            } else {
                chain[(i + len - 1) % len]
            }),
        }
    }

    /// Tab/Shift-Tab 遍历：清当前焦点（顺带提交文本编辑的 `@blur/@change`）→ 沿有效链推进 → 置新焦点。
    /// 返回失焦件产生的事件（Tab 键本身被消费、不再派发业务）。
    fn handle_tab_navigation(&mut self, forward: bool) -> Vec<Event> {
        let mut events = Vec::new();
        let prev = self.focused_id;
        self.clear_base_layer_focus_and_hover(&mut events, None);
        let chain = self.effective_focus_chain();
        if let Some(nid) = Self::advance_focus(&chain, prev, forward) {
            self.focused_id = Some(nid);
            // 键盘遍历：通用焦点环的来源判据（指针路径一律 false，见 ）。
            self.focus_from_keyboard = true;
            self.set_widget_focused_state(nid, true);
            self.dirty_widgets.insert(nid);
            if let Some(p) = prev {
                self.dirty_widgets.insert(p);
            }
            // 焦点环绘于 overlay 末层，需整帧重绘以让旧环消失、新环浮现。
            self.needs_full_render = true;
        } else {
            self.focused_id = None;
            self.focus_from_keyboard = false;
        }
        events
    }

    /// 面向门面的向前/向后移焦（`global_api::focus_next/focus_prev`；调试/测试用）。
    pub fn focus_next(&mut self) -> Vec<Event> {
        self.handle_tab_navigation(true)
    }
    pub fn focus_prev(&mut self) -> Vec<Event> {
        self.handle_tab_navigation(false)
    }

    /// 中心焦点指针只读访问（`global_api::focused_widget_id`）。
    pub fn focused_widget_id(&self) -> Option<u64> {
        self.focused_id
    }

    /// 鼠标命中几何：在有效焦点链中取**面积最小**的、矩形包含 `(x,y)` 的件 id（最具体者优先）。
    /// 供 `handle_mouse_click` 末尾把中心焦点指针跟随到被点件（使随后 Tab 从此件续遍历）。
    fn focus_id_hit_in_chain(&self, x: f32, y: f32) -> Option<u64> {
        let chain = self.current_focus_chain();
        let mut best: Option<(f32, u64)> = None;
        for id in chain {
            if let Some(wptr) = self.widgets.get(&id)
                && let Ok(w) = wptr.lock() {
                    let (wx, wy) = w.get_position();
                    let (ww, wh) = w.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        let area = ww * wh;
                        if best.map(|(a, _)| area < a).unwrap_or(true) {
                            best = Some((area, id));
                        }
                    }
                }
        }
        best.map(|(_, id)| id)
    }

    /// 绘制通用焦点环：对 `focused_id` 件矩形画一圈 2px 圆角描边（走主题色 `focus_ring_color`，不硬编码）。
    /// 仅对「无自带焦点态」的件（`needs_generic_focus_ring`）画；文本/下拉类件自绘聚焦边界，跳过避免双框。
    /// 由 `render_overlays` 末尾调用，故在无浮层时压在最上层；**有模态帧在场时只画栈顶聚焦域内的件**
    /// （背景件已被遮罩压暗，再画环就是「遮罩压不暗环」的假象）。
    pub fn render_focus_ring(&self, render: &mut dyn Render) {
        let modal_scope = self.modal_stack.last().map(|f| f.scope_ids.as_slice());
        if !crate::component::widget::focus_util::focus_ring_should_draw(
            self.focus_from_keyboard,
            self.focused_id,
            modal_scope,
        ) {
            return;
        }
        let id = match self.focused_id {
            Some(id) => id,
            None => return,
        };
        let tag = match self.find_tag_in_focus_source(id) {
            Some(t) => t,
            None => return,
        };
        if !crate::component::widget::focus_util::needs_generic_focus_ring(&tag) {
            return;
        }
        let wptr = match self.resolve_widget_by_id(id) {
            Some(w) => w,
            None => return,
        };
        let (x, y, w, h) = if let Ok(wg) = wptr.lock() {
            let (px, py) = wg.get_position();
            let (sw, sh) = wg.get_size();
            (px, py, sw, sh)
        } else {
            return;
        };
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        use huiyu_gui_graphics::attr::{DrawAttr, StrokeAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;
        let theme = crate::theme::get_theme();
        let fr = &theme.focus_ring_color;
        let ring = Color::rgb(fr.red, fr.green, fr.blue);
        let pad = 2.0f32;
        let rect = Rectangle::new_with_radius(
            (x - pad) as i32,
            (y - pad) as i32,
            (w + pad * 2.0) as i32,
            (h + pad * 2.0) as i32,
            Radius::new_with_same(Unit::Px(3)),
        );
        let attr = DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(2).color_style(ColorStyle::Color(ring)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
    }

    // ====================  模态焦点域（封闭 + 归还）====================

    /// 压入一帧模态作用域：记录打开前的中心焦点 `opener_focus`，以及该浮层的可聚焦件 `scope_ids`。
    /// 由 [`sync_modal_frames`](Self::sync_modal_frames) 在检测到浮层新置可见时调用；单测亦可直接驱动以验证嵌套 LIFO。
    pub fn push_modal_frame_with_scope(&mut self, source_id: u64, scope_ids: Vec<u64>) {
        self.modal_stack.push(ModalFrame {
            source_id,
            opener_focus: self.focused_id,
            scope_ids,
        });
    }

    /// 弹出栈顶模态帧并**归还**焦点：恢复 `focused_id` 为该帧记录的 `opener_focus`（若仍建件存活），
    /// 对其置起焦点态、标脏。opener 已销毁/为空 ⇒ 焦点置 `None`。返回是否发生了弹出（供上层决定是否整帧重绘）。
    pub fn pop_modal_and_restore(&mut self) -> bool {
        let Some(frame) = self.modal_stack.pop() else {
            return false;
        };
        // 归还的焦点不是键盘路径产生的 ⇒ 不画焦点环（与鼠标点击同口径）。
        self.focus_from_keyboard = false;
        match frame.opener_focus {
            Some(id) if self.widgets.contains_key(&id) => {
                self.focused_id = Some(id);
                self.set_widget_focused_state(id, true);
                self.dirty_widgets.insert(id);
                true
            }
            _ => {
                self.focused_id = None;
                true
            }
        }
    }

    /// 收集某模态宿主（Dialog/Drawer/FloatLayout）当前可见时应纳入的聚焦作用域 id：
    /// 经宿主 [`Widget::focusable_inner_ids`] 钩子取浮层内部件（不在主注册表）。
    fn collect_modal_scope(&self, source_id: u64) -> Vec<u64> {
        if let Some(wptr) = self.resolve_overlay_source(source_id)
            && let Ok(w) = wptr.lock() {
                return w.focusable_inner_ids();
            }
        Vec::new()
    }

    /// 判定给定 widget id 是否为「当前可见的模态宿主」（Dialog/Drawer/FloatLayout 且 `is_visible`）。
    fn modal_host_is_visible(&self, id: u64) -> bool {
        let Some(wptr) = self.widgets.get(&id) else {
            return false;
        };
        match wptr.lock() {
            Ok(w) => {
                use crate::component::widget::{dialog::Dialog, drawer::Drawer, float_layout::FloatLayout};
                if let Some(d) = w.as_any().downcast_ref::<Dialog>() {
                    return d.is_visible;
                }
                if let Some(d) = w.as_any().downcast_ref::<Drawer>() {
                    return d.is_visible;
                }
                if let Some(f) = w.as_any().downcast_ref::<FloatLayout>() {
                    return f.is_visible;
                }
                false
            }
            Err(_) => false,
        }
    }
    /// 宿主存活判定（供 `end_host_scope` 决定子件已展开面板的去留）：
    /// 模态宿主（Dialog/Drawer/FloatLayout）按 `is_visible`；其余宿主（TabControl 等
    /// 常驻容器）仍在主表即视为存活——页内 Select/DatePicker 展开的面板不能因宿主
    /// 非模态而被误注销。
    fn host_alive_for_children(&self, id: u64) -> bool {
        let Some(wptr) = self.widgets.get(&id) else {
            return false;
        };
        match wptr.lock() {
            Ok(w) => {
                use crate::component::widget::{dialog::Dialog, drawer::Drawer, float_layout::FloatLayout};
                if let Some(d) = w.as_any().downcast_ref::<Dialog>() {
                    return d.is_visible;
                }
                if let Some(d) = w.as_any().downcast_ref::<Drawer>() {
                    return d.is_visible;
                }
                if let Some(f) = w.as_any().downcast_ref::<FloatLayout>() {
                    return f.is_visible;
                }
                true
            }
            Err(_) => false,
        }
    }

    /// 依据各浮层宿主当前 `is_visible` 状态**协调**模态栈。
    ///
    /// 为什么不钩 `register_overlay`/`unregister_overlay`：`process_overlay_reregister` 对每个 pending
    /// id 先注销再按 `is_visible` 重注册（对话框每打字一次都 churn），若挂在该链上会每次按键误弹误压。
    /// 改以「可见性 reconcile」为唯一真相（对 churn 稳定）：
    /// - 栈里已不可见（宿主隐藏/销毁）的帧 ⇒ 自顶向下逐出并归还（多个隐藏时归还最深关闭者的 opener）；
    /// - 新置可见、尚未入栈的宿主 ⇒ 依 `overlay_entries` 叠放序（不足则按 id 升序兜底）压栈、捕获 opener + scope。
    ///
    /// 由 `handle_key_event`/`handle_mouse_click` 入口调用，使 Tab 遍历与焦点归还始终反映最新可见性。
    pub fn sync_modal_frames(&mut self) {
        // 1. 当前可见模态宿主（按 overlay_entries 叠放序去重）。
        let mut visible: Vec<u64> = Vec::new();
        for e in &self.overlay_entries {
            let sid = e.source_id;
            if !visible.contains(&sid) && self.modal_host_is_visible(sid) {
                visible.push(sid);
            }
        }
        // 兜底：overlay_entries 可能因 churn 暂未含某可见宿主，直接扫主表按 id 升序补齐。
        let mut ids: Vec<u64> = self.widgets.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            if !visible.contains(&id) && self.modal_host_is_visible(id) {
                visible.push(id);
            }
        }
        // 2. 逐出栈里已不可见的帧（自顶向下 pop，归还最深关闭者的 opener）。
        let mut restored = false;
        while let Some(top) = self.modal_stack.last() {
            if visible.contains(&top.source_id) {
                break;
            }
            restored |= self.pop_modal_and_restore();
        }
        // 处理中间帧关闭（外层比内层先关的罕见情形）：清掉不在 visible 的残留帧（不归还，焦点已在上面处理）。
        self.modal_stack.retain(|f| visible.contains(&f.source_id));
        // 3. 依叠放序压入新可见宿主（尚未入栈者）。
        for id in visible {
            if !self.modal_stack.iter().any(|f| f.source_id == id) {
                let scope = self.collect_modal_scope(id);
                self.push_modal_frame_with_scope(id, scope);
            }
        }
        if restored {
            self.needs_full_render = true;
        }
    }

    /// 从本视图源树快照 `Self::focus_source` 现算无障碍树（前序、纯结构投影）。
    /// 由门面 [`crate::common::global_api::query_accessibility_tree`] 消费。只读、不驱动任何平台桥。
    pub fn query_accessibility_tree(&self) -> Vec<crate::component::widget::a11y::A11yNode> {
        build_a11y_nodes(&self.focus_source)
    }
}

impl WidgetRegistry {
    pub fn new() -> Self {
        Self {
            widgets: HashMap::new(),
            dirty_widgets: HashSet::new(),
            attr_value_memo: HashMap::new(),
            pending_layout_attrs: HashMap::new(),
            reverse_bindings: HashMap::new(),
            dsl_index: HashMap::new(),
            select_just_collapsed: false,
            needs_full_render: false,
            dirty_region_hints: RefCell::new(HashMap::new()),
            local_clear_regions: RefCell::new(HashMap::new()),
            overlay_entries: Vec::new(),
            overlay_changed: false,
            overlay_removed: false,
            overlay_dirty: false,
            skip_next_base_hover: false,
            dragging_widget_id: None,
            notification_entries: Vec::new(),
            notification_id_counter: 0,
            notification_dirty: false,
            window_width: 800.0,
            window_height: 600.0,
            anim_widget_ids: HashSet::new(),
            tickable_ids: HashSet::new(),
            pending_overlay_reregister: HashSet::new(),
            overlay_inner_sources: HashMap::new(),
            mouse_ids: RefCell::new(None),
            binding_source_cache: RefCell::new(None),
            form_fields: HashMap::new(),
            form_item_ids: Vec::new(),
            form_initial_values: HashMap::new(),
            canvas_event_last_at: HashMap::new(),
            mouse_area_hover: None,
            global_keydown_widgets: HashSet::new(),
            global_keyup_widgets: HashSet::new(),
            global_shortcuts: Vec::new(),
            drag: crate::event::drag::DragCoordinator::new(),
            gesture: crate::event::gesture::GestureRecognizer::new(),
            gesture_ids: HashSet::new(),
            drag_last_target: None,
            draggable_ids: HashSet::new(),
            drop_target_ids: HashSet::new(),
            drag_ghost: None,
            drag_source_any: None,
            drag_insert_rect: None,
            guide_lines_state: None,
            drag_source_index: None,
            drag_source_owner: None,
            dnd_reorder_pending: None,
            layer_handles: HashMap::new(),
            dnd_layer_pending: None,
            cursor_shape: None,
            cursor_applied: None,
            base_tooltip_hover: None,
            widget_parents: HashMap::new(),
            hidden_widgets: HashSet::new(),
            stop_propagation_config: HashMap::new(),
            badge_mark_widget_ids: RefCell::new(Vec::new()),
            focus_source: Vec::new(),
            original_dialog_templates: Vec::new(),
            focused_id: None,
            focus_from_keyboard: false,
            modal_stack: Vec::new(),
            host_scope: None,
            last_press_host: None,
            last_pointer_pos: None,
            // 状态机与隐式动画：声明表按宿主 id 分组、不随 clear() 清；active_tweens 随重建清空。
            visual_states: HashMap::new(),
            state_transitions: HashMap::new(),
            implicit_anims: HashMap::new(),
            state_base_values: HashMap::new(),
            active_state: HashMap::new(),
            active_tweens: Vec::new(),
            in_high_freq_round: false,
            last_ime_cursor_rect: None,
            last_ime_commit: None,
            ime_composed_since_commit: false,
            ime_commit_echo_pending: None,
        }
    }

    /// 写入构建期摘除解析的状态机/隐式动画声明（`WidgetFactory::register_view_with_box` 调用）。
    /// 整表覆盖（同一 registry 重建时声明不变，但热重载可能改了 .ui ⇒ 以最新解析为准）；
    /// `active_state` 仅剔除已不再声明的宿主（保留仍存活宿主的上一态，避免 resize 后重复下发），
    /// `active_tweens` 不在此动（由 `clear`/`drop_widgets` 管）。
    pub fn set_state_declarations(&mut self, c: crate::app::state::CollectedStates) {
        self.visual_states = c.visual_states;
        self.state_transitions = c.transitions;
        self.implicit_anims = c.implicit;
        self.state_base_values = c.host_base;
        // 剪掉不再声明状态的宿主之上一激活态（仍声明者保留）。
        self.active_state.retain(|host, _| self.visual_states.contains_key(host));
    }

    /// 登记视图首次解析时（未经 Repeater 展开 / 布局绑定烘值）的原始组件树中的 Dialog 宿主，
    /// 供显式显示弹框前刷新 `Dialog::content_host`。只摘 Dialog，避免全树双份常驻。
    pub(crate) fn set_original_components(&mut self, original: &[Component]) {
        fn walk(nodes: &[Component], out: &mut Vec<Component>) {
            for c in nodes {
                if c.tag == "Dialog" {
                    out.push(c.clone());
                }
                walk(&c.children, out);
            }
        }
        let mut out = Vec::new();
        walk(original, &mut out);
        self.original_dialog_templates = out;
    }

    /// 动态片段（`update_region`）局部装载后的状态声明合并。
    ///
    /// 片段的宿主 id 每次装载由解析器新建，故先按 `removed_ids` 剪掉旧子树宿主的四张声明表与
    /// `active_state`，再并入本次片段新摘出的声明；同一 registry 上仍存活的主视图声明原样保留。
    pub fn merge_state_declarations(
        &mut self,
        removed_ids: &[u64],
        c: crate::app::state::CollectedStates,
    ) {
        let gone = |id: &u64| removed_ids.contains(id);
        self.visual_states.retain(|k, _| !gone(k));
        self.state_transitions.retain(|k, _| !gone(k));
        self.implicit_anims.retain(|k, _| !gone(k));
        self.state_base_values.retain(|k, _| !gone(k));
        self.active_state.retain(|k, _| !gone(k));
        self.visual_states.extend(c.visual_states);
        self.state_transitions.extend(c.transitions);
        self.implicit_anims.extend(c.implicit);
        self.state_base_values.extend(c.host_base);
    }

    // ============================= 运行期：状态重评估 + 补间承载 =============================

    /// 取宿主某属性的「当前值字符串」：`attr_value_memo`（同值短路表、天然当前值）优先，
    /// 未命中回落构建期捕获的基态字面量 `state_base_values[host][attr]`（`create_widget` 不走
    /// `set_widget_attr`、故未下发过的属性 memo 为空，必须靠基态兜底）。
    fn current_attr_str(&self, host: u64, attr: &str) -> Option<String> {
        if let Some(v) = self.attr_value_memo.get(&host).and_then(|m| m.get(attr)) {
            return Some(v.clone());
        }
        self.state_base_values
            .get(&host)
            .and_then(|m| m.get(attr))
            .cloned()
    }

    /// 解析补间两端：仅当 `attr` 的 kind 为可补间（数值 / 颜色）且 `from`/`to` 均解析成功、且**同型**
    /// （同为 `Num` 或同为 `Rgba`）时返回 `Some`；否则 `None` ⇒ 调用方落「立即赋值」不补间。
    /// 数值端点已剥离单位后缀（见 [`parse_tween_value`]），故 `400px` ↔ `200px` 之类可正常插值。
    fn tween_endpoints(&self, from_str: &str, to_str: &str, attr: &str) -> Option<(
        crate::component::widget::property_animation::TweenValue,
        crate::component::widget::property_animation::TweenValue,
    )> {
        use crate::component::widget::property_animation::{parse_tween_value, TweenValue};
        let kind = crate::catalog::guess_kind(attr);
        let from = parse_tween_value(kind, from_str)?;
        let to = parse_tween_value(kind, to_str)?;
        match (&from, &to) {
            (TweenValue::Num(_), TweenValue::Num(_)) | (TweenValue::Rgba(_), TweenValue::Rgba(_)) => {
                Some((from, to))
            }
            _ => None,
        }
    }

    /// 起一条补间入 `active_tweens`（`start_ms = 0` 表尚未锚定，由 `tick_loading_widgets` 首帧置当前时刻）。
    fn push_tween(
        &mut self,
        target: u64,
        attr: &str,
        from: crate::component::widget::property_animation::TweenValue,
        to: crate::component::widget::property_animation::TweenValue,
        duration_ms: u64,
        easing: crate::component::widget::property_animation::EasingCurve,
    ) {
        self.active_tweens.push(StateTween {
            target,
            attr: attr.to_string(),
            from,
            to,
            duration_ms,
            easing,
            start_ms: 0,
        });
    }

    /// 为某次属性写入尝试起隐式补间（V4：`set_widget_attr` 命中 `implicit_anims` 时调用）。
    /// 返回 `true` = 已起补间（调用方**不再立即写**）；`false` = 不该补间（高频轮 / 无隐式声明 /
    /// 非可补间属性 / 值未变），调用方照常立即写。
    /// 高频门（判据唯一、复用  现成表）：`in_high_freq_round` 为真 ⇒ 一律落立即赋值。
    pub(crate) fn maybe_start_implicit_tween(&mut self, host: u64, attr: &str, to_str: &str) -> bool {
        if self.in_high_freq_round {
            return false;
        }
        // 命中宿主在该属性上声明的隐式动画（`property` 空 = 匹配任意）。
        let Some(def) = self
            .implicit_anims
            .get(&host)
            .and_then(|list| list.iter().find(|d| d.matches(attr)).cloned())
        else {
            return false;
        };
        let Some(from_str) = self.current_attr_str(host, attr) else {
            return false;
        };
        // 值未变 ⇒ 无补间必要（交调用方走 memo 同值短路）；逐字比较字符串，避免解析歧义。
        if from_str == to_str {
            return false;
        }
        match self.tween_endpoints(&from_str, to_str, attr) {
            Some((from, to)) => {
                self.push_tween(host, attr, from, to, def.duration_ms, def.easing);
                true
            }
            None => false,
        }
    }

    /// 逐宿主重评估视觉状态、把跃变结果下发到宿主自身属性。
    ///
    /// - `eval`：**唯一求值器**桥接（其体即 `WidgetFactory::eval_binding_expr`），既求 `when` 条件、
    ///   也解析动态覆盖值（`{{...}}`）；注册表不自建第二求值器。
    /// - `is_bound`：判 `(host, attr)` 是否有 `{{}}` 绑定（V5 绑定优先），由调用侧从 `ViewInfo.attr_bindings` 快照提供。
    ///
    /// 流程：求首个 `when` 为真的状态（全假 ⇒ 基态 `None`）→ 与 `active_state[host]` 比对判跃变 →
    /// 对「旧态覆盖 ∪ 新态覆盖」的每个属性：V5 绑定赢则跳过；命中 `state_transitions` 且可补间且非高频
    /// ⇒ 起补间入 `active_tweens`（V2，不立即写）；否则经 `set_widget_attr` 立即赋值（V3，文本 / 未命中 / 高频）。
    /// 有任一写入 / 起补 ⇒ 返回 `true`（触发脏）。首次见到的宿主仅登记基线、不重复下发。
    pub fn reconcile_states(
        &mut self,
        eval: &mut dyn FnMut(&str) -> Option<String>,
        is_bound: &dyn Fn(u64, &str) -> bool,
    ) -> bool {
        use crate::app::state::VisualStateDef;
        let mut changed = false;
        let hosts: Vec<u64> = self.visual_states.keys().copied().collect();
        for host in hosts {
            // 克隆本宿主状态定义，结束对 `self` 的不可变借用后再下发。
            let states: Vec<VisualStateDef> =
                self.visual_states.get(&host).cloned().unwrap_or_default();
            // V1：求首个 `when` 为真的状态名；无 `when` / 全假 ⇒ 基态 `None`。
            let mut new_state: Option<String> = None;
            for sd in &states {
                if let Some(cond) = &sd.when
                    && let Some(val) = eval(cond)
                        && when_truthy(&val) {
                            new_state = Some(sd.name.clone());
                            break;
                        }
            }
            let known = self.active_state.contains_key(&host);
            let old_state = self.active_state.get(&host).cloned().flatten();
            // 未跃变 ⇒ 跳过（稳态每轮回调不重复下发）。
            if known && new_state == old_state {
                continue;
            }
            // 首次登记基线：新态为基态 ⇒ 建件时 DSL 字面量已生效、无需下发。
            if !known {
                self.active_state.insert(host, new_state.clone());
                if new_state.is_none() {
                    continue;
                }
            }
            let old_for_apply: Option<String> = if known { old_state } else { None };

            // 下发属性集合 = 旧态覆盖 ∪ 新态覆盖（回基态时把旧态覆盖项复位到基态字面量）。
            let overrides_of = |name: &Option<String>| -> Vec<(String, String)> {
                match name {
                    Some(n) => states
                        .iter()
                        .find(|s| &s.name == n)
                        .map(|s| s.overrides.clone())
                        .unwrap_or_default(),
                    None => Vec::new(),
                }
            };
            let new_over = overrides_of(&new_state);
            let old_over = overrides_of(&old_for_apply);
            let mut attrs: Vec<String> = Vec::new();
            for (a, _) in &old_over {
                if !attrs.contains(a) {
                    attrs.push(a.clone());
                }
            }
            for (a, _) in &new_over {
                if !attrs.contains(a) {
                    attrs.push(a.clone());
                }
            }
            let transitions = self.state_transitions.get(&host).cloned().unwrap_or_default();

            for attr in attrs {
                // V5：绑定优先——该属性若有 `{{}}` 绑定 ⇒ 去重告警 + 跳过（绑定赢，状态让位）。
                if is_bound(host, &attr) {
                    warn_state_conflict_once(host, &attr);
                    continue;
                }
                // 目标值：新态覆盖则用新值；否则复位到基态字面量（旧态曾覆盖、新态不含此属性）。
                let target_str = match new_over.iter().find(|(a, _)| *a == attr) {
                    Some((_, v)) => Some(v.clone()),
                    None => self
                        .state_base_values
                        .get(&host)
                        .and_then(|m| m.get(&attr))
                        .cloned(),
                };
                let Some(target_str) = target_str else { continue };
                // 动态覆盖值（含 `{{}}`）经唯一求值器解析为字面量；解析失败 ⇒ 跳过该属性。
                let target_val = if target_str.contains("{{") {
                    match eval(&target_str) {
                        Some(s) => s,
                        None => continue,
                    }
                } else {
                    target_str
                };
                // from = 当前值（memo 优先，回落基态）。
                let from_str = self.current_attr_str(host, &attr).unwrap_or_else(|| target_val.clone());
                // V2：非高频 + 命中过渡 + 可补间 ⇒ 起补间（不立即写）。
                if !self.in_high_freq_round
                    && let Some(t) =
                        transitions.iter().find(|t| t.matches(old_for_apply.as_deref(), new_state.as_deref(), &attr))
                        && let Some((from, to)) = self.tween_endpoints(&from_str, &target_val, &attr) {
                            self.push_tween(host, &attr, from, to, t.duration_ms, t.easing);
                            changed = true;
                            continue;
                        }
                // V3：立即赋值（未命中过渡 / 非可补间 / 高频 / 文本内容）。
                self.set_widget_attr(host, &attr, &target_val);
                changed = true;
            }
            self.active_state.insert(host, new_state);
        }
        changed
    }

    pub fn set_reverse_bindings(&mut self, bindings: HashMap<u64, String>) {
        self.reverse_bindings = bindings;
        *self.binding_source_cache.borrow_mut() = None;
    }

    /// 追加/合并一批反向绑定（widget_id -> 字段名），用于局部子树重建时
    /// 仅增量补充新子树的绑定，而不影响其它区域已有的绑定。
    pub fn extend_reverse_bindings(&mut self, extra: HashMap<u64, String>) {
        for (k, v) in extra {
            self.reverse_bindings.insert(k, v);
        }
        *self.binding_source_cache.borrow_mut() = None;
    }

    /// 移除某组件集合相关的反向/脏/overlay 记录（用于局部子树销毁）。
    pub fn drop_widgets(&mut self, ids: &[u64]) {
        for id in ids {
            self.widgets.remove(id);
            self.dirty_widgets.remove(id);
            self.reverse_bindings.remove(id);
            self.anim_widget_ids.remove(id);
            self.tickable_ids.remove(id);
            self.overlay_entries.retain(|e| e.source_id != *id);
            self.overlay_inner_sources.remove(id);
        }
        // 绑定去重记忆表：随组件销毁剔除，避免残留 (id,attr) 无界增长。
        self.attr_value_memo.retain(|wid, _| !ids.contains(wid));
        // id 索引同理：局部子树重建（update_region）会先 drop 旧件再建新件。
        self.dsl_index.retain(|_, wid| !ids.contains(wid));
        // 主树徽标收集表：剪掉本次销毁的徽标 id，避免 update_region 局部重建后残留旧标记
        // 被整页末尾统一合成重放（新徽标会在下一次整树渲染由 reset_badge_marks 重新收集）。
        self.badge_mark_widget_ids.borrow_mut().retain(|wid| !ids.contains(wid));
        // 组件集合变化，鼠标处理缓存失效
        self.mouse_ids = std::cell::RefCell::new(None);
        // 悬停/拖拽目标若已被销毁，重置状态机，避免残留 id 引用已失效组件
        if let Some(h) = self.mouse_area_hover
            && !self.widgets.contains_key(&h) {
                self.mouse_area_hover = None;
            }
        if let Some(d) = self.dragging_widget_id
            && !self.widgets.contains_key(&d) {
                self.dragging_widget_id = None;
            }
        // A2：销毁的组件若登记为拖拽源/落点则移除；拖拽源被销毁时复位状态机，避免引用失效 id。
        for id in ids {
            self.draggable_ids.remove(id);
            self.drop_target_ids.remove(id);
            // 把手随组件一同销毁，否则残留 id 会把无关拖放误识为换锚请求。
            self.layer_handles.remove(id);
            // 局部子树销毁时同步剪掉其父链/阻断记录，避免冒泡检测命中已销毁件。
            self.widget_parents.remove(id);
            self.widget_parents.retain(|_, p| *p != *id);
            self.stop_propagation_config.remove(id);
        }
        if self.drag.source_id().map(|s| !self.widgets.contains_key(&s)).unwrap_or(false) {
            self.drag.reset();
            self.drag_last_target = None;
            self.drag_ghost = None;
            self.drag_source_any = None;
            self.drag_insert_rect = None;
            self.drag_source_index = None;
            self.drag_source_owner = None;
            // 拖拽层的保留 Overlay 条目同样要撤，否则源已销毁而幽灵层还挂在表上占着 Overlay 分支。
            self.clear_drag_overlay();
        }
        // ==================== M106·C 补齐的侧表 ====================
        //
        // 上面那段是 `update_region` 时代写下的口径，当时只关心「主表 + 渲染/鼠标」几张表。Repeater
        // 增量建件（`build_widgets_incremental_for_view_sync`）第一次把「局部摘件」用在一个**长期存活**
        // 的注册表上（整树重建那条路每轮都会 `clear()` 兜住漏网表，所以漏了也看不出来），漏摘的账就此
        // 可观察。逐条按「键是 widget id ⇒ 不剪就会引用已销毁件」筛，与 `clear()` 清的那批一一对齐：
        let gone = |id: u64| ids.contains(&id);
        // 待重注册 Overlay 的件：留着会让下一轮 `pending_overlay_reregister` 扫到已销毁 id 去 `get` 落空。
        self.pending_overlay_reregister.retain(|id| !gone(*id));
        // 全局快捷键声明件：这两张表是按键派发的入口集合，陈旧 id 会让每轮按键都白跑一次回调查表。
        self.global_keydown_widgets.retain(|id| !gone(*id));
        self.global_keyup_widgets.retain(|id| !gone(*id));
        // 表单三张表：`form_fields` 是双向的（字段件 → FormItem 件），两端任一端被摘都要剪，否则失焦
        // 校验会把事件推给已销毁的 FormItem；`form_item_ids`/`form_initial_values` 同理。
        self.form_fields.retain(|k, v| !gone(*k) && !gone(*v));
        self.form_item_ids.retain(|id| !gone(*id));
        self.form_initial_values.retain(|k, _| !gone(*k));
        // Canvas 节流时间戳按画布 id 存，不剪则每轮换一个新画布就净增一项（无界增长）。
        self.canvas_event_last_at.retain(|k, _| !gone(*k));
        // 顶层 Tooltip 悬停态：与 `mouse_area_hover` 同规矩——只有「正悬停的那个件被摘了」才归零。
        if let Some(t) = self.base_tooltip_hover
            && gone(t) {
                self.base_tooltip_hover = None;
            }
        // 未完成的重排请求：宿主已销毁则没人再消费它，留着会被下一次无关拖放误认成待回写。
        if let Some((owner, _, _)) = self.dnd_reorder_pending
            && gone(owner) {
                self.dnd_reorder_pending = None;
            }
        // 在途补间的目标件消失 ⇒ 继续插值只会写向查无此件（`tick` 侧 `get` 落空但条目永不自愈）。
        self.active_tweens.retain(|t| !gone(t.target));
        // 模态焦点域栈：摘掉的正是浮层宿主时必须整帧弹出，否则焦点链永久封闭在一个已不存在的
        // 作用域里（Tab 键在该页彻底失效）。帧内的作用域成员同样按 id 剪，避免链上留死件。
        self.modal_stack.retain(|f| !gone(f.source_id));
        for frame in &mut self.modal_stack {
            frame.scope_ids.retain(|id| !gone(*id));
        }
        // 状态机五张声明表按**宿主 id** 分组。⚠ 它们与上面几张不同：`clear()` 故意不清它们
        //（resize 传入的树已不含结构标签、不会重跑 `collect_state_declarations`，抹掉即永久失效）。
        // 但本函数是「这些宿主确实已从组件树消失」的显式对账点，留着就是无界增长 + 换发同值 id 时
        // 串到无关件上，故在此按 id 剪；幸存宿主的声明一律不动（增量档正是靠这一点不重跑 collect）。
        self.visual_states.retain(|k, _| !gone(*k));
        self.state_transitions.retain(|k, _| !gone(*k));
        self.implicit_anims.retain(|k, _| !gone(*k));
        self.state_base_values.retain(|k, _| !gone(*k));
        self.active_state.retain(|k, _| !gone(*k));
    }

    pub fn set_window_size(&mut self, w: f32, h: f32) {
        self.window_width = w;
        self.window_height = h;
    }

    pub fn get_binding_field(&self, widget_id: u64) -> Option<&str> {
        self.reverse_bindings.get(&widget_id).map(|s| s.as_str())
    }

    /// 登记 DSL 字符串 `id:` → 主注册表 widget id（[`Self::with_widget_by_id`] 的写入端）。
    /// 空 id 忽略；同名 id 保留先登记者，避免后插入的子树抢占先声明的同名组件。
    pub fn register_dsl_id(&mut self, dsl_id: &str, widget_id: u64) {
        if dsl_id.is_empty() {
            return;
        }
        self.dsl_index.entry(dsl_id.to_string()).or_insert(widget_id);
    }

    /// 按 DSL 字符串 `id:` 解析主注册表中的组件（[`Self::with_widget_by_id`] 的读取端）。
    /// 未登记、或登记后组件已被销毁时返回 `None`。
    pub fn resolve_dsl_id(&self, dsl_id: &str) -> Option<(u64, WidgetPtr)> {
        if dsl_id.is_empty() {
            return None;
        }
        let widget_id = *self.dsl_index.get(dsl_id)?;
        self.widgets.get(&widget_id).map(|p| (widget_id, p.clone()))
    }

    /// 按 DSL 字符串 `id:` 解析**数值 widget id**（只做寻址，不取指针）。
    ///
    /// 为何要单开一条：回调路由表 `ViewInfo::callback_handlers` 的键是 `(数值 id, EventType)`，
    /// 而 `.ui` 里能写下来的只有字符串 `id:`。合成鼠标消息既然进不了框架输入路径（口径见
    /// `documents/zh/ui_automation.md`），进程内注入就必须自己把这个串换成数值 id —— 以前这条
    /// 换算只存在于 [`Self::with_widget_by_id`] 的**改控件**路径里，拿不到 id 本身。
    ///
    /// 三档口径与 [`Self::with_widget_by_id`] 的寻址逐字一致（同一套 id、同一套下钻）：
    /// ① `dsl_index`（主表件，构建期按 `id:` 登记）→ ② 主表逐件比对 `Widget::dsl_id()`
    ///（索引未命中时的旧形态）→ ③ 宿主内部件（ScrollView 内容 / Tab 页 / Splitter 面板 /
    /// Dialog、Drawer、FloatLayout 内容区）。
    ///
    /// ③ 是本函数唯一的新逻辑：宿主交出的两份明细**形状不同** —— [`Widget::inner_dsl_entries`]
    /// 给 `(DSL id, 指针)`、[`Widget::child_widget_entries`] 给 `(数值 id, 指针)`，两者源自同一批
    /// 实例，故按**指针同一性**配对即得数值 id；本层配不上就逐子件递归（孙件的 id 由其直接宿主
    /// 交出，与容器自己下钻 `inner_dsl_entries` 的递归深度对称）。
    pub fn resolve_dsl_widget_id(&self, dsl_id: &str) -> Option<u64> {
        if dsl_id.is_empty() {
            return None;
        }
        if let Some((widget_id, _)) = self.resolve_dsl_id(dsl_id) {
            return Some(widget_id);
        }
        for (widget_id, ptr) in &self.widgets {
            if let Ok(w) = ptr.lock()
                && w.dsl_id() == dsl_id {
                    return Some(*widget_id);
                }
        }
        for ptr in self.widgets.values() {
            if let Some(widget_id) = Self::dsl_widget_id_in_host(ptr, dsl_id) {
                return Some(widget_id);
            }
        }
        None
    }

    /// [`Self::resolve_dsl_widget_id`] 的第 ③ 档：在某个宿主的内部件里按 DSL id 求数值 id。
    ///
    /// 先取完两份明细**再出宿主锁**才去比配对下钻 —— 锁序铁律：不同时持有多把 widget 锁
    ///（与 [`Self::with_widget_by_id`] 的内部件分支同一写法）。指针比较本身不需要锁子件。
    fn dsl_widget_id_in_host(host: &WidgetPtr, dsl_id: &str) -> Option<u64> {
        let (named, owned) = match host.lock() {
            Ok(w) => (w.inner_dsl_entries(), w.child_widget_entries()),
            Err(_) => return None,
        };
        for (dsl, ptr) in &named {
            if dsl != dsl_id {
                continue;
            }
            // 同一实例才算配上：两份明细都是宿主自持的那批 Arc，不存在被克隆成第二份的情形。
            if let Some((widget_id, _)) = owned.iter().find(|(_, other)| Arc::ptr_eq(other, ptr)) {
                return Some(*widget_id);
            }
        }
        for (_, child) in &owned {
            if let Some(widget_id) = Self::dsl_widget_id_in_host(child, dsl_id) {
                return Some(widget_id);
            }
        }
        None
    }

    pub fn insert(&mut self, id: u64, widget: WidgetPtr) {
        // 检测是否为动画组件，记录到 anim_widget_ids 以优化 tick_loading_widgets
        if let Ok(w) = widget.lock() {
            let is_anim = w.as_any().downcast_ref::<crate::component::widget::loading::Loading>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::sprite_animation::SpriteAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::frame_animation::FrameAnimation>().is_some()
                // Timer 与 FrameAnimation 同构：非可视的 tick 驱动器。登记进本集合是为了让
                // 「运行期经 `running: {{flag}}` 绑定才启动」的定时器也能被 tick 扫到（insert
                // 时按 running 过滤会让后置启动的定时器永久无人驱动）；代价与 FrameAnimation 一致。
                || w.as_any().downcast_ref::<crate::component::widget::timer::Timer>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::property_animation::PropertyAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::path_animation::PathAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::behavior_animation::BehaviorAnimation>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::swipe_layout::SwipeLayout>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some()
                || w.as_any().downcast_ref::<crate::component::widget::audio::Audio>().is_some();
            // Scene3D 仅在 3d feature 下存在（非 3d 构建组件类型已剔除）
            #[cfg(feature = "3d")]
            let is_anim = is_anim
                || w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>().is_some();
            if is_anim {
                self.anim_widget_ids.insert(id);
            }
            // 通道：组件自述需要逐帧驱动 → 收进 ticking 集合（一次虚调用，构建期成本）。
            if w.wants_tick() {
                self.tickable_ids.insert(id);
            }
        }
        self.widgets.insert(id, widget);
        // 组件集合变化，鼠标处理与绑定源缓存失效（下次按需重建）
        *self.mouse_ids.borrow_mut() = None;
        *self.binding_source_cache.borrow_mut() = None;
    }

    /// 建件期声明式 `focused: true` 的聚焦收口：清旧焦点并令新件成为当前焦点。
    /// 用于内联重命名等场景——双击重建模板后输入框立即获得键盘焦点，无需二次点击。
    /// 不返回 Blur/Change 事件（建件期不派发回调）。
    pub(crate) fn focus_by_id_on_build(&mut self, id: u64) {
        let mut ignored = Vec::new();
        self.clear_base_layer_focus_and_hover(&mut ignored, None);
        self.focused_id = Some(id);
        self.set_widget_focused_state(id, true);
        self.dirty_widgets.insert(id);
    }

    /// 宿主内层内容子件的建件期聚焦：子件自身已由宿主 `focus_declared_input` 置为聚焦，
    /// 此处仅把注册表焦点指针指向它，避免整树重建持锁期间再次遍历/清理全部主表控件。
    pub(crate) fn focus_inner_id_on_build(&mut self, id: u64) {
        self.focused_id = Some(id);
        self.dirty_widgets.insert(id);
    }

    pub fn get(&self, id: u64) -> Option<WidgetPtr> {
        self.widgets.get(&id).cloned()
    }

    pub fn remove(&mut self, id: u64) -> Option<WidgetPtr> {
        let removed = self.widgets.remove(&id);
        if removed.is_some() {
            // id 索引与组件集合同生共死：留着会指向已销毁组件的旧 id。
            self.dsl_index.retain(|_, wid| *wid != id);
            // 父链与阻断配置同样随组件销毁剔除——既删本件作为子/父的记录，也删其阻断声明。
            self.widget_parents.remove(&id);
            self.widget_parents.retain(|_, p| *p != id);
            self.stop_propagation_config.remove(&id);
        }
        removed
    }

    pub fn clear(&mut self) {
        self.widgets.clear();
        self.dirty_widgets.clear();
        self.reverse_bindings.clear();
        // id 索引必须随整树清空：整树重建（resize/热重载/布局重排）后新实例会重新登记，
        // 残留旧条目会让 with_widget_by_id 命中旧视图的已销毁组件。
        self.dsl_index.clear();
        self.attr_value_memo.clear();
        self.tickable_ids.clear();
        // 装饰型 Overlay（零面积 bounds，如设计器选中框/橡皮筋）不依附任何 widget 实例，
        // render_fn 以窗口坐标自主绘制。整树重建（resize / update_region / 布局绑定重排）常由
        // 异步消息触发，若在此一并清掉，业务侧在重建前同步注册的装饰层会被随后到来的
        // `clear()` 静默抹掉 ⇒ 表现为「选中组件看不到框选框」。故重建时保留装饰条目并标
        // `overlay_changed` 令下一帧重新合成；普通有面积 Overlay 照旧清空（防悬空 source_id）。
        let decorative: Vec<OverlayEntry> = self
            .overlay_entries
            .drain(..)
            .filter(|e| is_decorative_overlay_bounds(e.bounds))
            .collect();
        if !decorative.is_empty() {
            self.overlay_entries = decorative;
            self.overlay_changed = true;
        }
        self.mouse_ids = RefCell::new(None);
        self.binding_source_cache = RefCell::new(None);
        self.mouse_area_hover = None;
        self.base_tooltip_hover = None;
        self.dragging_widget_id = None;
        self.drag.reset();
        self.drag_last_target = None;
        self.draggable_ids.clear();
        self.drop_target_ids.clear();
        self.drag_ghost = None;
        self.drag_source_any = None;
        self.drag_insert_rect = None;
        self.drag_source_index = None;
        self.drag_source_owner = None;
        self.dnd_reorder_pending = None;
        // 父链由构建期主递归重放，运行期阻断配置随之复位（整树重建 = 新实例，
        // 与 dsl_index/tickable_ids 同口径清空，避免残留 id 引用已销毁组件）。
        self.widget_parents.clear();
        self.hidden_widgets.clear();
        self.stop_propagation_config.clear();
        // 主树徽标收集表随整树清空复位：残留 id 指向旧实例（get 落空虽无害，但会无界增长）。
        self.badge_mark_widget_ids.borrow_mut().clear();
        // 在途补间随整树重建清空（旧补间目标已失效）；⚠ 状态声明表 visual_states/
        // state_transitions/implicit_anims/state_base_values/active_state **故意不清**——resize/热重载传入
        // 的 view_info.components 已不含结构标签、不会重跑 collect，若在此抹除则重建后声明永久丢失。
        self.active_tweens.clear();
        self.in_high_freq_round = false;
        // 透明度**故意不在此清**。per-id alpha 活在模块级全局表里（宿主内层件也要能
        // 独立透明，而宿主拿不到 registry ⇒ 只能共享一张表），若在这里批量抹除，并存的多份
        // registry（设计器画布 + 运行期预览、以及并行跑的单测）就会互相抹掉对方的数据。
        // 不清也不会漂移：`create_widget` 每次建件都按 DSL 重灌同 id 的条目（含 255 撤销），
        // 于是「整树重建 ⇒ 运行期写入回落 DSL」天然成立，与 X/Y 动画写控件字段同规格；
        // 代价仅为已消失节点的残留条目（每个 id 只占一项、读不到即无害，不随帧数增长）。
    }

    /// 返回需要处理鼠标移动的 widget id 列表（懒计算并缓存）。
    ///
    /// 仅包含实现了 hover/拖拽/点击等鼠标逻辑的组件类型，过滤掉 Image/Divider 等
    /// 不参与鼠标事件的组件。`handle_mouse_move` 用此列表替代对全部 `self.widgets` 的遍历，
    /// 显著降低每次鼠标移动时的遍历与 downcast 开销（从 O(全部widget) 降到 O(可交互widget)）。
    fn mouse_handled_ids(&self) -> Vec<u64> {
        if let Some(ids) = &*self.mouse_ids.borrow() {
            return ids.clone();
        }
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                let any = w.as_any();
                if any.downcast_ref::<crate::component::widget::input::Input>().is_some()
                    || any.downcast_ref::<crate::component::widget::textarea::TextArea>().is_some()
                    || any.downcast_ref::<crate::component::widget::rich_text::RichEditor>().is_some()
                    // Code：通用悬浮说明卡走 hover 路径（未开启时仅一次廉价 downcast）
                    || any.downcast_ref::<crate::component::widget::code::Code>().is_some()
                    || any.downcast_ref::<crate::component::widget::slider::Slider>().is_some()
                    || any.downcast_ref::<crate::component::widget::splitter::Splitter>().is_some()
                    || any.downcast_ref::<crate::component::widget::calendar::Calendar>().is_some()
                    || any.downcast_ref::<crate::component::widget::carousel::Carousel>().is_some()
                    || any.downcast_ref::<crate::component::widget::date_picker::DatePicker>().is_some()
                    || any.downcast_ref::<crate::component::widget::color_picker::ColorPicker>().is_some()
                    || any.downcast_ref::<crate::component::widget::cascader::Cascader>().is_some()
                    || any.downcast_ref::<crate::component::widget::tree_select::TreeSelect>().is_some()
                    || any.downcast_ref::<crate::component::widget::collapse::Collapse>().is_some()
                    || any.downcast_ref::<crate::component::widget::button::Button>().is_some()
                    || any.downcast_ref::<crate::component::widget::link::Link>().is_some()
                    || any.downcast_ref::<crate::component::widget::label::Label>().is_some()
                    || any.downcast_ref::<crate::component::widget::check_box::CheckBox>().is_some()
                    || any.downcast_ref::<crate::component::widget::switch::Switch>().is_some()
                    || any.downcast_ref::<crate::component::widget::select::Select>().is_some()
                    || any.downcast_ref::<crate::component::widget::radio::RadioGroup>().is_some()
                    || any.downcast_ref::<crate::component::widget::list::List>().is_some()
                    // GridView：本列表是 hover 路径的**唯一入口**（见 mouse_handled_ids
                    // 的调用方 `handle_mouse_move`），漏登记等于单元悬停高亮整条臂成了死代码
                    // ——组件既不进列表，`is_interactive()` 默认又是 false，兜底也接不住。
                    || any.downcast_ref::<crate::component::widget::grid_view::GridView>().is_some()
                    || any.downcast_ref::<crate::component::widget::tree::Tree>().is_some()
                    || any.downcast_ref::<crate::component::widget::table::Table>().is_some()
                    || any.downcast_ref::<crate::component::widget::tab::TabControl>().is_some()
                    || any.downcast_ref::<crate::component::widget::scrollview::ScrollView>().is_some()
                    || any.downcast_ref::<crate::component::widget::pagination::Pagination>().is_some()
                    || any.downcast_ref::<crate::component::widget::badge::Badge>().is_some()
                    || any.downcast_ref::<crate::component::widget::dialog::Dialog>().is_some()
                    || any.downcast_ref::<crate::component::widget::drawer::Drawer>().is_some()
                    || any.downcast_ref::<crate::component::widget::float_layout::FloatLayout>().is_some()
                    || any.downcast_ref::<crate::component::widget::popup::Popup>().is_some()
                    || any.downcast_ref::<crate::component::widget::tooltip::Tooltip>().is_some()
                    // 能力位兜底——内置臂一个都不匹配的组件（应用侧经 B 通道注册的
                    // 自定义组件即此类）只要自述可交互，就同样进入 hover 处理集合，
                    // 由循环末尾的通用 on_mouse_hover 出口收到悬停跃变。
                    || w.is_interactive()
                {
                    ids.push(*id);
                }
            }
        }
        *self.mouse_ids.borrow_mut() = Some(ids.clone());
        ids
    }

    /// 取（懒构建）绑定值回写源：`(主绑定控件 id, 宿主控件 id)`。
    /// 只扫描一次全树并在 `insert` / `set_reverse_bindings` / `extend_reverse_bindings` / `clear`
    /// 时失效，把每轮 `get_input_bindings` 的 O(全部 widget × 多类型 downcast) 降为 O(绑定控件 + 宿主)。
    fn binding_sources(&self) -> (Vec<u64>, Vec<u64>) {
        if let Some(cached) = self.binding_source_cache.borrow().as_ref() {
            return cached.clone();
        }
        let mut main_ids = Vec::new();
        let mut host_ids = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                let any = w.as_any();
                if self.reverse_bindings.contains_key(id)
                    && (any.downcast_ref::<crate::component::widget::input::Input>().is_some()
                        || any.downcast_ref::<crate::component::widget::textarea::TextArea>().is_some()
                        || any.downcast_ref::<crate::component::widget::select::Select>().is_some())
                {
                    main_ids.push(*id);
                } else if any.downcast_ref::<crate::component::widget::dialog::Dialog>().is_some()
                    || any.downcast_ref::<crate::component::widget::drawer::Drawer>().is_some()
                    || any.downcast_ref::<crate::component::widget::float_layout::FloatLayout>().is_some()
                    || any.downcast_ref::<crate::component::widget::splitter::Splitter>().is_some()
                {
                    host_ids.push(*id);
                }
            }
        }
        let result = (main_ids, host_ids);
        *self.binding_source_cache.borrow_mut() = Some(result.clone());
        result
    }

    pub fn contains(&self, id: u64) -> bool {
        self.widgets.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.widgets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.widgets.is_empty()
    }

    /// P1-4：运行期设置单节点隐藏态（`global_api::patch_widget_attrs` 的 `visible:false`
    /// 落点）。只改渲染/脏帧跳过集合，**不重解析组件树**；置脏且需整帧擦除旧像素。
    pub fn set_widget_hidden(&mut self, id: u64, hidden: bool) {
        let changed = if hidden {
            self.hidden_widgets.insert(id)
        } else {
            self.hidden_widgets.remove(&id)
        };
        if changed {
            self.dirty_widgets.insert(id);
            self.needs_full_render = true;
        }
    }

    /// P1-4：该 widget 当前是否被单节点 patch 置为隐藏。
    pub fn is_widget_hidden(&self, id: u64) -> bool {
        self.hidden_widgets.contains(&id)
    }

    /// P1-4：读取某 widget 当前绝对几何 `(x, y, width, height)`（不存在返回 `None`）。
    /// 供增量 patch 调用方以「按下基准 + 几何增量」换算目标位置（避开布局偏移/缩放等换算）。
    pub fn widget_geometry(&self, id: u64) -> Option<(f32, f32, f32, f32)> {
        let ptr = self.widgets.get(&id)?;
        let w = ptr.lock().ok()?;
        let (x, y) = w.get_position();
        let (width, height) = w.get_size();
        Some((x, y, width, height))
    }

    /// P1-4 单节点增量更新：直接在当前 widget 实例上应用一批**几何/显示类**属性，
    /// 不重解析 DSL 文本（区别于 `WidgetFactory::update_region`）。
    ///
    /// 首期支持：`x` / `y` / `width` / `height` / `visible` / `opacity`。任一属性不受支持、
    /// 值无法解析或 widget id 不存在时**整体拒绝并返回 `false`**（不动树，交调用方回退
    /// 整篇重建）；全部成功返回 `true`，并已标脏/置全帧并同步 `attr_value_memo` 去重记忆。
    ///
    /// 父容器为布局容器（`Layout`，覆盖 V/H/Grid/Box/Frame/Stack）且本次改了尺寸时，
    /// 额外标记父布局 `layout_dirty` 与父容器脏位（重排由所属布局路径消费）。
    pub fn patch_widget_attrs(&mut self, id: u64, attrs: &[(&str, &str)]) -> bool {
        for (name, _) in attrs {
            if !matches!(*name, "x" | "y" | "width" | "height" | "visible" | "opacity") {
                return false;
            }
        }
        if !self.widgets.contains_key(&id) {
            return false;
        }
        // 先全量校验几何数值与 visible 取值，避免写到一半失败留下半更新状态。
        for (name, value) in attrs {
            match *name {
                "x" | "y" | "width" | "height" => {
                    if crate::ui::attr_parse::parse_f32(value).is_none() {
                        return false;
                    }
                }
                "visible" => {
                    let t = value.trim();
                    if !matches!(t, "true" | "false" | "1" | "0" | "on" | "off") {
                        return false;
                    }
                }
                "opacity" => {}
                _ => return false,
            }
        }
        let mut size_changed = false;
        let mut geometry_touched = false;
        for (name, value) in attrs {
            match *name {
                "x" | "y" | "width" | "height" => {
                    let Some(v) = crate::ui::attr_parse::parse_f32(value) else { continue; };
                    if let Some(ptr) = self.widgets.get(&id)
                        && let Ok(mut w) = ptr.lock() {
                            let (px, py) = w.get_position();
                            let (pw, ph) = w.get_size();
                            match *name {
                                "x" => w.set_position(v, py),
                                "y" => w.set_position(px, v),
                                "width" => {
                                    w.set_size(v, ph);
                                    size_changed = true;
                                }
                                "height" => {
                                    w.set_size(pw, v);
                                    size_changed = true;
                                }
                                _ => {}
                            }
                        }
                    self.attr_value_memo.entry(id).or_default().insert(name.to_string(), value.to_string());
                    geometry_touched = true;
                }
                "visible" => {
                    let target = matches!(value.trim(), "true" | "1" | "on");
                    // 浮层宿主 / 自带 visible 字段的组件走既有通道（同步显隐与 Overlay 注册）。
                    self.set_widget_attr(id, "visible", value);
                    self.set_widget_hidden(id, !target);
                    self.attr_value_memo.entry(id).or_default().insert(name.to_string(), value.to_string());
                }
                "opacity" => {
                    // 复用既有透明度作用域通道（写 ALPHA_OWN 并置全帧）。
                    self.set_widget_attr(id, "opacity", value);
                    self.attr_value_memo.entry(id).or_default().insert(name.to_string(), value.to_string());
                }
                _ => {}
            }
        }
        if geometry_touched {
            // 移动/缩放后旧位置像素需整帧清掉，增量帧无法擦除。
            self.dirty_widgets.insert(id);
            self.needs_full_render = true;
        }
        if size_changed
            && let Some(pid) = self.widget_parents.get(&id).copied() {
                // 父容器是布局容器：标记待重排 + 父脏位。
                if let Some(pptr) = self.widgets.get(&pid)
                    && let Ok(mut pw) = pptr.lock()
                        && let Some(layout) = pw
                            .as_any_mut()
                            .downcast_mut::<crate::component::widget::layout::Layout>()
                        {
                            layout.layout_dirty = true;
                        }
                self.dirty_widgets.insert(pid);
                self.needs_full_render = true;
            }
        true
    }

    pub fn mark_dirty(&mut self, id: u64) {
        self.dirty_widgets.insert(id);
    }

    /// 清空 `{{}}` 绑定去重记忆表：整树重建后组件实例是全新的，需让重建尾部的绑定重放
    /// 对每条绑定都「视作首次」下发并标脏，配合本路径末尾的 `request_full_render` 保证像素正确。
    pub fn clear_binding_memo(&mut self) {
        self.attr_value_memo.clear();
    }

    /// 只读查询：这条 `{{}}` 绑定的**本次值**是否与上次下发的值逐字相同（计数判据）。
    ///
    /// 为什么要开这个口子而不是让调用方自己再记一份「上次值」：判据必须与
    /// [`Self::set_widget_attr`] 里「值不变不标脏」的 memo **同源**，否则仪表报的
    /// `replay_skipped` 和真实的短路行为会漂移（A0 的全部意义就是回答「B 组值不值得做」，
    /// 一个会漂移的下界等于没有下界）。
    ///
    /// ⚠ 仅供记账调用，且只在 `HYGUI_PERF` 门内使用：key 含 `String`，查询本身要分配一次，
    /// 门外的热路径绝不该付这笔钱（调用方负责门控）。能力位类属性（`draggable` /
    /// `stop-propagation` 等）在 `set_widget_attr` 里提前 return、不写 memo ⇒ 本函数恒回
    /// `false`，即「每次都算真下发」——与它们的实际行为一致。
    pub fn is_binding_value_unchanged(&self, id: u64, attr_name: &str, value: &str) -> bool {
        self.attr_value_memo
            .get(&id)
            .and_then(|m| m.get(attr_name))
            .map(|prev| prev == value)
            .unwrap_or(false)
    }

    // =====  组件级透明度（DSL 通用属性 `opacity`）的注册表侧出口 =====
    //
    // 「自身系数」的读写一律走模块级唯一真源 [`set_widget_alpha_own`] / [`widget_alpha_own`]
    // （建件点 `create_widget` 灌入，动画 / 绑定 / VisualState 三条运行期腿同样写它），本注册表只提供
    // 一件它才能做的事：**按父链累积**。

    /// 某件的**累积生效**系数（父链逐级相乘，CSS opacity 级联口径；无父链即自身值）。
    ///
    /// 供**脏渲染路径**使用（[`Self::render_dirty_widgets`] /
    /// [`Self::render_dirty_widgets_only`]）：那条路径不经过主递归，拿不到「父链已压到什么值」，
    /// 只能按 `Self::widget_parents`（建期登记的父链、与冒泡同源）现算。
    /// 乘法满足交换律，故自内向外边爬边折即可，无需先收集再反序。
    ///
    /// 为什么全量帧不需要它：主递归本身就是按树压弹的，父链已在渲染栈上，再乘一遍会双暗。
    ///
    /// 限深 256 纯属防御：`set_parent` 只在建期按真实树登记，正常不可能成环。
    pub fn widget_alpha_effective(&self, id: u64) -> u8 {
        let mut eff = widget_alpha_own(id);
        let mut cur = id;
        let mut depth = 0usize;
        while let Some(&parent) = self.widget_parents.get(&cur) {
            if parent == cur || depth >= 256 {
                break;
            }
            eff = huiyu_gui_graphics::render::blend_alpha(eff, widget_alpha_own(parent));
            cur = parent;
            depth += 1;
        }
        eff
    }

    // ===== （Option C 真父链冒泡 + stop-propagation 检测）=====

    /// 构建期登记「子件 → 直接父容器」的单向父链（`parent == child` 自环忽略，防误登记成环）。
    /// 仅主递归落入本表的件调用；宿主内部件不走此路径（其冒泡仍由宿主 `take_pending_events` 承担）。
    pub fn set_parent(&mut self, child: u64, parent: u64) {
        if child != parent {
            self.widget_parents.insert(child, parent);
        }
    }

    /// 取某件的直接父容器 id（无父链返回 `None`）。
    pub fn parent_of(&self, child: u64) -> Option<u64> {
        self.widget_parents.get(&child).copied()
    }

    /// 某件某事件类型是否被配置为「命中后不再上抛父链」——DSL（E2）与 global_api（E3）双通道
    /// 折叠到这里的唯一判定，冒泡检测只读本方法，杜绝两套口径漂移。
    pub fn is_stop_configured(&self, widget_id: u64, event_type: EventType) -> bool {
        self.stop_propagation_config
            .get(&widget_id)
            .map(|cfg| cfg.blocks(event_type))
            .unwrap_or(false)
    }

    /// 登记某件的冒泡阻断范围（E3 `set_widget_stop_propagation` / E2 DSL 的落点）。
    /// `events` 为 `None` = 阻断全部可冒泡事件（`StopPropagation::All`）；
    /// `Some(list)` = 仅阻断列出的事件类型。反复调用 = 覆盖（与「动态版 DSL 属性、可覆盖」一致）。
    pub fn mark_widget_stop(&mut self, widget_id: u64, events: Option<Vec<EventType>>) {
        let cfg = match events {
            None => StopPropagation::All,
            Some(list) => StopPropagation::Events(list.into_iter().collect()),
        };
        self.stop_propagation_config.insert(widget_id, cfg);
    }

    /// 撤销某件的冒泡阻断配置（E3 `clear_widget_stop_propagation`），回到「照旧上抛父链」。
    pub fn clear_widget_stop(&mut self, widget_id: u64) {
        self.stop_propagation_config.remove(&widget_id);
    }

    /// 是否参与父链冒泡的事件类型（离散交互事件族）。
    ///
    /// 只放行「点击/选中/取值」这类「内层动作可能连带触发外层同型回调」的事件；
    /// 指针移动/悬停/滚轮/键盘等高频或语义上不该冒泡的派发原样保留。后续如需扩族，改这一处即可。
    fn is_bubbling_event(event_type: EventType) -> bool {
        matches!(
            event_type,
            EventType::Click
                | EventType::DoubleClick
                | EventType::ContextMenu
                | EventType::Change
                | EventType::Input
                | EventType::Select
        )
    }

    ///  冒泡检测核心：把一次命中产出的事件按父链**自内向外**补齐祖先同型事件，供上层
    /// 派发。规则：
    /// - 仅对 `is_bubbling_event`` 族且件确在本表（有父链可走）者补祖先事件；
    /// - 走到某一层，若该层事件带 `stop_propagation`（运行期 `stop_current_propagation` 置位）
    ///   或其源件按 [`is_stop_configured`](Self::is_stop_configured) 配了阻断 ⇒ **到此为止，不再上抛更外层**；
    /// - 合成的祖先事件不带 value ⇒ 未注册该回调的祖先在派发时判 Miss、无副作用，向后兼容；
    /// - 输出顺序保持「每个来源的链：子 → 父 → 祖父」，派发循环据此天然实现「内层先处理、可阻断外层」。
    ///   非冒泡族事件原样透传。祖先 id 不在本表也照常合成（派发端按 (id,type) 查路由，命中才跑）。
    pub fn bubble_events(&self, events: Vec<Event>) -> Vec<Event> {
        // 无父链 ⇒ 无嵌套可冒泡，快速短路（绝大多数扁平页面走这条，零开销、零行为变化）。
        if self.widget_parents.is_empty() {
            return events;
        }
        let mut out = Vec::with_capacity(events.len());
        for ev in events {
            if !Self::is_bubbling_event(ev.event_type) || !self.widget_parents.contains_key(&ev.widget_id) {
                out.push(ev);
                continue;
            }
            // 源件已配阻断 ⇒ 只发自身、不上抛（emit 本件事件后即停）。
            let source_stops = self.is_stop_configured(ev.widget_id, ev.event_type);
            out.push(ev.clone());
            if source_stops || ev.stop_propagation {
                continue;
            }
            // 自内向外走父链，逐层合成同型祖先事件；某层配了阻断则该层仍发、但不再更外层。
            let mut node = ev.widget_id;
            let mut guard = std::collections::HashSet::new();
            guard.insert(node);
            while let Some(parent) = self.widget_parents.get(&node).copied() {
                if !guard.insert(parent) {
                    break; // 环保护
                }
                out.push(Event::new(ev.event_type, parent));
                if self.is_stop_configured(parent, ev.event_type) {
                    break;
                }
                node = parent;
            }
        }
        out
    }

    pub(crate) fn take_pending_layout_attrs(&mut self) -> HashMap<(u64, String), String> {
        std::mem::take(&mut self.pending_layout_attrs)
    }

    /// C8 配套守卫：Label 文本改变后的**预测绘制足迹**若与 z-order 更后的主表兄弟件正面积相交，
    /// 增量帧只重画本件会把新增的下缘/宽度余量（单行 `font_size + 2`、`wrap_content` 实测余量）
    /// 盖到兄弟身上，必须退回整帧由整树按声明顺序重新合成。
    /// `id` 升序即 z-order（与 [`Self::sorted_dirty_ids`] 同口径）。
    fn label_footprint_hits_later_sibling(&self, id: u64, rect: (f32, f32, f32, f32)) -> bool {
        let (rx, ry, rw, rh) = rect;
        if rw <= 0.0 || rh <= 0.0 {
            return false;
        }
        for (&oid, other_ptr) in &self.widgets {
            if oid <= id {
                continue;
            }
            let Ok(other) = other_ptr.lock() else { continue };
            // 不可见的浮层宿主不占画面（隐藏态的 Dialog/Drawer/FloatLayout 等仍留在主表）。
            if let Some(h) = other.overlay_host_state()
                && !h.is_visible {
                    continue;
                }
            let (ox, oy) = other.get_position();
            let (ow, oh) = other.get_size();
            if ow <= 0.0 || oh <= 0.0 {
                continue;
            }
            if ox < rx + rw && ox + ow > rx && oy < ry + rh && oy + oh > ry {
                return true;
            }
        }
        false
    }

    /// 设置指定 widget 的属性值（用于 {{}} 绑定），并标记为脏
    pub fn set_widget_attr(&mut self, id: u64, attr_name: &str, value: &str) {
        // advice #33：`TabPage { data-*={{field}} }` 的声明式逐页 header_vars 回灌。
        // 伪属性名 `page:{页索引}:{变量名}` 由 register_bindings 登记进 attr_bindings，
        // 走与标量绑定同一条视图模型求值/重放通道，整树重建后亦自动重推，不依赖命令式补画。
        if let Some(rest) = attr_name.strip_prefix("page:") {
            if let Some((idx_s, key)) = rest.split_once(':')
                && let Ok(idx) = idx_s.parse::<usize>()
                && let Some(ptr) = self.find_tab_ptr_by_id(id)
                && let Ok(mut w) = ptr.lock()
                && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.set_page_header_var(idx, key, value.to_string());
                    self.mark_dirty_full(id);
                    self.request_full_render();
                }
            return;
        }
        // A3 运行期双路径：`draggable`/`drop-target` 是注册表级 DnD 能力位（不属组件字段），
        // 在此拦截并写入能力集合（供 `{{field}}` 绑定驱动），不下发给组件（组件 set_attr 对其无感）。
        match attr_name {
            "draggable" => {
                self.set_draggable(id, matches!(value.trim(), "true" | "1" | "on"));
                return;
            }
            "drop-target" => {
                self.set_drop_target(id, matches!(value.trim(), "true" | "1" | "on"));
                return;
            }
            // M32 运行期双路径：`gesture-enabled` 是注册表级手势 opt-in 位（不属组件字段），
            // `{{field}}` 绑定回灌经此折叠进 gesture_ids（与静态字面量同一份集合）。
            "gesture-enabled" => {
                self.set_gesture_enabled(id, matches!(value.trim(), "true" | "1" | "on"));
                return;
            }
            // 常驻层把手（运行期 `{{}}` 双路径）：值为目标层 ui_name，空串 = 取消登记。
            "layer-dock" => {
                self.set_layer_handle(id, value, crate::ui::persistent_layer::LayerHandleMode::Move);
                return;
            }
            "layer-strip" => {
                self.set_layer_handle(id, value, crate::ui::persistent_layer::LayerHandleMode::Resize);
                return;
            }
            // 运行期双路径：`stop-propagation` 也是注册表级能力位（不属组件字段），
            // `{{block}}` 绑定回灌经此折叠进与 DSL 字面量 / `global_api::set_widget_stop_propagation`
            // **同一份** `stop_propagation_config`（判据唯一）。真值/`all`/`*`/事件名列表 ⇒ 开阻断；
            // `false`/`0`/`off`/空 ⇒ 撤销（回到照旧冒泡）；其余无法识别取值保守撤销，绝不误阻断。
            // 依 ReadMe §11.3「静态 + 运行期两处都接」铁律，与 draggable/drop-target 同族处理。
            "stop-propagation" => {
                let t = value.trim();
                if t.is_empty()
                    || t.eq_ignore_ascii_case("false")
                    || t == "0"
                    || t.eq_ignore_ascii_case("off")
                {
                    self.clear_widget_stop(id);
                } else if let Some(events) = crate::ui::widget_factory::parse_stop_propagation_str(t) {
                    self.mark_widget_stop(id, events);
                } else {
                    self.clear_widget_stop(id);
                }
                return;
            }
            _ => {}
        }
        // 隐式动画拦截：宿主自身经 `set_widget_attr` 写入「已声明 `ImplicitAnimation` 且可补间」
        // 的属性、且非高频轮 ⇒ 起补间入 `active_tweens`、**不立即写**（值未变 / 非可补间 / 无声明
        // ⇒ 返回 false、照常立即写）。主表命中走本门；主表 miss 的内部件宿主另有一道同型门
        // （见下方补口），两道门共用 `maybe_start_implicit_tween` 这唯一判据、不分叉。
        if self.widgets.contains_key(&id) && self.maybe_start_implicit_tween(id, attr_name, value) {
            return;
        }
        if let Some(widget_ptr) = self.widgets.get(&id) {
            // `opacity` 不是任何控件的字段，它是**渲染层作用域**（见 ALPHA_OWN 唯一真源）
            // ⇒ 在主表落笔口拦截：写全局表 + 标脏，控件自身一概不动。
            // 位置刻意在 V4 隐式动画门**之后**：声明了 `transition` ⇒ 起补间、由 tick 拦截腿逐帧写值；
            // 未声明 ⇒ 立即落值。若拦在门之前，「加了过渡反而不动」就是  要消灭的缺陷。
            // 「值未变不标脏」沿用 attr_value_memo 同款去重：本函数会在每次事件回调后被整体重放，
            // 不去重会让绑定重放逐帧触发 needs_full_render（编辑器视图实测卡死那类事故）。
            if attr_name == "opacity" {
                let unchanged = self
                    .attr_value_memo
                    .get(&id)
                    .and_then(|m| m.get(attr_name))
                    .map(|prev| prev == value)
                    .unwrap_or(false);
                if !unchanged {
                    self.attr_value_memo
                        .entry(id)
                        .or_default()
                        .insert(attr_name.to_string(), value.to_string());
                    if let Some(alpha) = huiyu_gui_ui::tree::locate::alpha_from_text(value) {
                        set_widget_alpha_own(id, alpha);
                        self.dirty_widgets.insert(id);
                        self.needs_full_render = true;
                    }
                }
                return;
            }
            let mut overlay_visible: Option<bool> = None;
            // C8：放行增量但需在锁外核对「新足迹是否压到 z-order 更后的兄弟」。
            let mut label_footprint: Option<(f32, f32, f32, f32)> = None;
            if let Ok(mut w) = widget_ptr.lock() {
                // Label 绑定文本「发生变化」→ 按【本件能否自擦净上一帧】决定是否请整帧
                //（**C8**，2026-12-09 由「一律全量」收口到这里）。
                //
                // 改造前这里只要 `text` 变了就无条件 `needs_full_render = true`，而
                // `app.rs::render_dirty_window` 把该标志排在一切增量 / overlay 分支之前 ⇒ 一帧只改
                // 一个 Label 也把增量帧打成全量帧（G0 实测 `dyn_text` 段 40/40 全量，p50 5 827µs vs
                // 同页纯视频腿增量 3 298µs）。而「全量」从来不是防残影的
                // 充要手段：`Label::render` 本来就画一块不透明底色矩形 + 一条
                // `[本帧右缘, 上帧右缘)` 的擦除条带（`prev_bg_w`）——文本变短的尾部残留靠的就是它。
                // 真正非整帧不可的只有两类：本件要擦 / 要画的像素**越出了自身布局盒**（旧足迹不
                // 被新足迹包含，只有整帧 clear 能擦掉）；或新足迹**压到 z-order 更后的兄弟件**
                // （那些像素属于兄弟，增量帧不重画兄弟件）。第一类由
                // [`Label::text_change_needs_full_render`] 这**唯一出口**判（含
                // `HYGUI_LABEL_TEXT_INCR` 回退档）；第二类在锁外由
                // [`Self::label_footprint_hits_later_sibling`] 判。
                let (text_changed, label_needs_full) = match w
                    .as_any()
                    .downcast_ref::<crate::component::widget::label::Label>()
                {
                    Some(l) if attr_name == "text" => {
                        let changed = l.text != value;
                        let needs_full = l.text_change_needs_full_render(value);
                        if changed && !needs_full {
                            label_footprint = l.text_change_footprint(value);
                        }
                        (changed, needs_full)
                    }
                    _ => (false, false),
                };
                // 泛化「值不变不标脏」到所有组件所有属性（详见 attr_value_memo 字段注释）：
                // 与上次下发的值逐字相同 → 像素沿用上一帧即可，本帧不登记脏，避免绑定重放把
                // 未变组件塞进脏集合导致 render_dirty_window 空短路失效、每帧强制 present。
                let attr_unchanged = self
                    .attr_value_memo
                    .get(&id)
                    .and_then(|m| m.get(attr_name))
                    .map(|prev| prev == value)
                    .unwrap_or(false);
                // Badge 的标记是浮在包裹内容之上的覆盖层：增量帧既画不出被标记遮住的
                // 兄弟件，也无法用「祖先底色」真正恢复它们（例如 BoxLayout 里 Badge 覆盖
                // active Button 时，擦除会铺成父容器的白色，留下截图中的白框）。因此徽标
                // 视觉属性一旦真变，必须交回整帧按声明顺序重合成；同值绑定重放仍走 memo 去重。
                let badge_visual_changed = !attr_unchanged
                    && w.as_any()
                        .downcast_ref::<crate::component::widget::badge::Badge>()
                        .is_some()
                    && matches!(
                        attr_name,
                        "value"
                            | "max"
                            | "is-dot"
                            | "hidden"
                            | "show-zero"
                            | "type"
                            | "color"
                            | "font-size"
                            | "prefix"
                            | "suffix"
                            | "text-color"
                            | "border-color"
                            | "border-width"
                            | "corner"
                            | "offset-x"
                            | "offset-y"
                            | "width"
                            | "height"
                    );
                set_widget_attr_with_common(&mut **w, attr_name, value);
                self.attr_value_memo
                    .entry(id)
                    .or_default()
                    .insert(attr_name.to_string(), value.to_string());
                if !attr_unchanged {
                    self.dirty_widgets.insert(id);
                }
                if badge_visual_changed {
                    self.needs_full_render = true;
                }
                if text_changed {
                    // 文本真变了就必须标脏：`attr_value_memo` 可能因别的写入路径（宿主直改
                    // `l.text`）已把同值记进 memo 而判「未变」，此时若不补这一手，本次改动既不走
                    // 全量也不进脏集合 ⇒ 画面永远停在旧值（静默失效，比慢更糟）。
                    self.dirty_widgets.insert(id);
                    if label_needs_full {
                        self.needs_full_render = true;
                    }
                }
                // 浮层宿主 `{{visible}}` 绑定：泛化到全部浮层宿主
                // —— 经 `overlay_host_state` 自述识别，不再逐类型枚举。原先只认 FloatLayout /
                // SpeedDial，Dialog 写了既不注册也不注销 Overlay（文档推荐的假口径， 病例根源）。
                // 只在**状态跃变**时才动作：本函数会在每次事件回调后被整体重放一遍，而 show/hide
                // 内部置 needs_full_render，无条件调用会让每帧都退化成整屏重合成。锁内读到的
                // is_visible 就是切换前的真实态（各宿主 set_attr 均不识别 visible）。
                if attr_name == "visible" {
                    let target = matches!(value.trim(), "true" | "1" | "on");
                    if let Some(h) = w.overlay_host_state()
                        && h.is_visible != target {
                    overlay_visible = Some(target);
                        }
                }
            }
            if let Some(rect) = label_footprint
                && self.label_footprint_hits_later_sibling(id, rect) {
                    self.needs_full_render = true;
                }
            if let Some(vis) = overlay_visible {
                if vis {
                    self.show_overlay_host(id);
                } else {
                    self.hide_overlay_host(id);
                }
            }
            return;
        }
        // 隐式动画拦截（主表 miss 侧补口）：目标若是「不进主表但确实存在」的宿主
        // 内部件、且它声明了 `ImplicitAnimation` ⇒ 同样起补间、不立即写。两道门共用
        // `maybe_start_implicit_tween` 这**唯一判据**，只是命中路径不同。
        // `implicit_anims.contains_key` 作**前置门**：绝大多数穿透下发并不声明隐式动画 ⇒ 一次
        // HashMap 查询即短路返回，不给绑定重放热路径叠加 `locate_inner_widget` 的全递归成本。
        // `.is_some()` 那趟寻址保证只给「真实存在的件」起补 —— 件已随子树重建消失时不留悬空补间。
        if self.implicit_anims.contains_key(&id)
            && self.locate_inner_widget(id).is_some()
            && self.maybe_start_implicit_tween(id, attr_name, value)
        {
            return;
        }
        // 兜底：id 可能是宿主（ScrollView/Tab/Splitter/Dialog/Drawer/FloatLayout/Badge）的内部件
        // （不进主注册表）⇒ 穿透下发并按宿主类型选正确的刷新方式。这里把它抽成独立出口，
        // 供补间 tick 复用（见 [`Self::set_inner_attr_penetrating`]）。
        self.set_inner_attr_penetrating(id, attr_name, value);
    }

    /// [`set_widget_attr`] 兜底穿透臂的独立出口：把 `(id, attr, value)` 下发给**不进主注册表**的
    /// 宿主内部件，命中返回 `true`、未命中返回 `false`。
    ///
    /// 抽出的唯一理由是：补间目标可以是宿主内部件（构建期
    /// `collect_states_walk` 是全树递归，内部件早已进 `visual_states` / `implicit_anims` /
    /// `state_base_values`），但 tick 此前只查主表 ⇒ 一发现 miss 就把**在途补间整条丢弃**，
    /// 于是内部件的 V2 状态过渡与 V4 隐式动画全都静默无效果。
    ///
    /// ⚠ 补间 tick 必须调**本函数**、不能调 `set_widget_attr`：后者开头有 V4 隐式动画拦截，
    /// 会让「补间写回」再起一条补间 ⇒ 补间自增殖。
    /// ⚠ 各宿主的刷新方式刻意不统一（Overlay 重注册 / 整帧重绘 / 仅标脏），逐字沿用下方既有
    /// 每臂口径，不另造第三套脏约定。
    fn set_inner_attr_penetrating(&mut self, id: u64, attr_name: &str, value: &str) -> bool {
        if crate::ui::widget_factory::WidgetFactory::is_layout_attr(attr_name)
            && attr_name != "opacity"
            && !self.is_binding_value_unchanged(id, attr_name, value)
            && self.locate_inner_widget(id).is_some()
        {
            self.pending_layout_attrs.insert((id, attr_name.to_string()), value.to_string());
            self.needs_full_render = true;
        }

        //
        // `opacity` 的**内层件**腿。下面每一臂都是 `host.set_inner_widget_attr(id, …)`
        // 宿主找到子件后调它的 `set_attr`，而 `opacity` 不是任何控件的字段（它是渲染层作用域，
        // 唯一真源 = `ALPHA_OWN`）⇒ 那条路必然静默落空。故在这里先拦一手：按件 id 直接写全局表。
        // 位置刻意在函数**最顶**、在 `inner_memo_key` 之前：未命中（件已随子树重建消失）时
        // 绝不能先把 memo 污染成这个值，否则绑定重放下次来同值会被判「未变」而永不重发。
        // 命中与否用 `locate_inner_widget` 判（与其它臂的宿主下钻同源）。
        // 脏约定：alpha 变是让件自身像素与背景的混合比例变，增量帧只重画该件、擦不掉它上一帧
        // 的不透明像素 ⇒ 必须整帧（见 app.rs `render_dirty_window` 增量分支不 clear）。
        if attr_name == "opacity" {
            if self.locate_inner_widget(id).is_none() {
                return false;
            }
            let changed = self
                .attr_value_memo
                .get(&id)
                .and_then(|m| m.get(attr_name))
                .map(|prev| prev != value)
                .unwrap_or(true);
            self.attr_value_memo
                .entry(id)
                .or_default()
                .insert(attr_name.to_string(), value.to_string());
            if let Some(alpha) = huiyu_gui_ui::tree::locate::alpha_from_text(value) {
                set_widget_alpha_own(id, alpha);
            }
            if changed {
                self.needs_full_render = true;
            }
            return true;
        }
        //
        // 内部件穿透的「值不变只下发不标脏」去重（详见 attr_value_memo 字段注释）：
        // 绑定重放每帧都会把页内件的 {{}} 属性整体重推一遍。此处**照常下发最新值**（不提前
        // return，绝不与模型脱节），仅当本次值与上次「不同」时才把容器标脏 + 置全屏。
        // 若不去重，Splitter/Tab 页内件每帧重放都会 dirty 容器 + needs_full_render=true →
        // 编辑器视图每帧强制一次 2560×1680 全屏 present（实测 present≈32ms 钉死 UI 线程，
        // 表现为「打开工程后卡死、项目树点不开」）。
        //
        // 关键安全点：页内交互控件（Tree/Tab/Table…）自身在顶层 widgets 中注册，其点击/展开
        // 后的重绘由 `handle_mouse_click` 里各自的 `dirty_widgets.insert + needs_full_render`
        // 独立触发（见 Tree 分支），**不依赖**本处的重放标脏；故本处按值去重不会让展开结果画不出来。
        let inner_changed = self
            .attr_value_memo
            .get(&id)
            .and_then(|m| m.get(attr_name))
            .map(|prev| prev != value)
            .unwrap_or(true);
        self.attr_value_memo
            .entry(id)
            .or_default()
            .insert(attr_name.to_string(), value.to_string());
        // 先取内件几何快照：下方遍历会持有宿主 widget 的 MutexGuard，
        // 此时再递归 locate_inner_widget 会回锁同一把宿主锁而自死锁。
        let inner_rect = if inner_changed {
            self.locate_inner_widget(id).and_then(|ptr| {
                ptr.lock().ok().map(|w| {
                    let (x, y) = w.get_position();
                    let (rw, rh) = w.get_size();
                    (x, y, rw, rh)
                })
            })
        } else {
            None
        };
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.set_inner_widget_attr_marked(id, attr_name, value, inner_changed) {
                        // 内部子组件重绘由该 ScrollView 的渲染路径驱动，需把容器本身登记为脏
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                        }
                        return true;
                    }
                // Splitter：S1 兜底——id 可能是其面板内部子件（不进主注册表），穿透设置并标脏容器
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.set_inner_widget_attr(id, attr_name, value) {
                        // 下钻已兼及 Splitter→Tab 页内件：只把受影响内件盒登记为该 Splitter
                        // 的增量脏区，由宿主自底向上重画该局部，不请求整帧 clear。
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            if let Some(r) = inner_rect {
                                Self::push_dirty_region(&self.dirty_region_hints, *sid, r);
                            } else {
                                self.needs_full_render = true;
                            }
                        }
                        return true;
                    }
                // Tab：同 Splitter，页内子件属性变化登记局部脏区而非整帧。
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            if let Some(r) = inner_rect {
                                Self::push_dirty_region(&self.dirty_region_hints, *sid, r);
                            } else {
                                self.needs_full_render = true;
                            }
                        }
                        return true;
                    }
                // Dialog：id 可能是其内容子组件（不进主注册表），穿透设置并重注册 Overlay 刷新面板
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                    && dialog.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return true;
                    }
                // Drawer：同 Dialog，id 可能是其内容子组件，穿透设置并重注册 Overlay 刷新面板
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>()
                    && drawer.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return true;
                    }
                // FloatLayout：同 Dialog，id 可能是其内容子组件，穿透设置并重注册 Overlay 刷新面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.set_inner_widget_attr(id, attr_name, value) {
                        if inner_changed {
                            self.pending_overlay_reregister.insert(*sid);
                        }
                        return true;
                    }
                // Badge： 实机补口——**直接放在页面上**（不在 ScrollView 内）的 Badge，其内容
                // 子件同样由宿主内部创建并持有（`content_widgets`、不进主注册表），登记侧
                // （`register_badge_inner_bindings`）一直按子件 id 收着 `{{}}`/表达式绑定，但此前本兜底
                // 循环**没有 Badge 分支**：`Badge::set_child_attr` 全仓唯一调用点在
                // `ScrollView::set_inner_widget_attr` 里（只覆盖「嵌在 ScrollView 内的 Badge」）。于是
                // 顶层 Badge 的内层绑定「登记了却永不下发」，内层文本恒停在构建期初值（实机表现为
                // 内层 Label 只画出空文本），且因不走主注册表而毫无 WARN 日志——静默缺口。
                // Badge 本体在主注册表内、其 `render` 连内容子件一起画，故与 ScrollView 同侧：仅需把
                // 宿主登记为脏，不必 Overlay 重注册。
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && badge.set_child_attr(id, attr_name, value) {
                        if inner_changed {
                            self.dirty_widgets.insert(*sid);
                            // 内层文本变短时的残影防护：与上面顶层 Label 的 `text_changed → 全量帧`同一条
                            // 铁律（子件底色多为继承而来、不自铺清除条带，增量重绘擦不掉旧字形尾部）。
                            if attr_name == "text" {
                                self.needs_full_render = true;
                            }
                        }
                        return true;
                    }
            }
        }
        // 全递归兜底（0.1.16）：上面逐宿主手写通道只覆盖一层/白名单组合，
        // Splitter→ScrollView/Tab/Dialog→行模板{Repeater/Tree} 等任意嵌套会「件存在但到不了」，
        // 表现为换肤/绑定更新时行背景色、名称颜色与文本停在首帧初值（advice §66 建议 4 兜底告警）。
        // 直接复用与 `locate_inner_widget_with_host` 同源的全递归寻址写入属性，并按宿主类型标脏：
        // ScrollView 标脏宿主；Splitter/Tab 面板登记内件盒走增量；浮层仍须整帧重绘。
        if let Some((host_id, host_is_scroll, target)) = self.locate_inner_widget_with_host(id)
            && let Ok(mut w) = target.lock()
        {
            set_widget_attr_with_common(&mut **w, attr_name, value);
            if inner_changed {
                if host_is_scroll {
                    self.mark_dirty(host_id);
                } else if self.host_is_overlay(host_id) {
                    // 浮层内容不在基础层增量提交路径内，仍须整帧刷新。
                    self.mark_dirty_full(host_id);
                } else {
                    // Splitter/Tab 面板内件变化：登记内件盒为局部脏区，
                    // 消除「单个深层内件换色/改字 → 整帧 clear + 全屏 swizzle」。
                    let (tx, ty) = w.get_position();
                    let (tw, th) = w.get_size();
                    self.dirty_widgets.insert(host_id);
                    if tw > 0.0 && th > 0.0 {
                        Self::push_dirty_region(&self.dirty_region_hints, host_id, (tx, ty, tw, th));
                    } else {
                        self.needs_full_render = true;
                    }
                }
            }
            return true;
        }
        false
    }

    /// 标记脏 widget 并设置需要全量渲染
    ///
    /// 适用于展开/收起等会改变组件可见行数的操作，
    /// 增量渲染无法清除旧内容，必须全量重绘。
    pub fn mark_dirty_full(&mut self, id: u64) {
        self.dirty_widgets.insert(id);
        self.needs_full_render = true;
    }

    /// 请求下一帧走全量渲染路径（clear + render_tree + present）。
    /// 用于整树重建后：所有控件实例均为全新对象，其内部增量防残影状态（如 Label::prev_bg_w）
    /// 被清零，而持久 pixmap 仍留着重建前的旧像素。若紧接着走增量渲染，只有脏控件被重绘、
    /// 父容器背景不刷新 → 动态文本（如 ecg_status）变短后旧长文字的尾部残留无法被擦除。
    /// 故重建后必须强制一次全量渲染，由父容器背景刷净整帧再重绘各控件。
    pub fn request_full_render(&mut self) {
        self.needs_full_render = true;
    }

    /// 登记宿主增量帧的局部重绘区（不请求整帧；调用方须自行把 host_id 插入脏集）。
    /// 外扩 2px 覆盖 1px 描边/抗锯齿足迹，故足以擦净旧文字尾部而不放大到整窗。
    pub fn record_dirty_region(&self, host_id: u64, rect: (f32, f32, f32, f32)) {
        Self::push_dirty_region(&self.dirty_region_hints, host_id, rect);
    }

    /// 单件视觉态（hover 背景切换等）局部清底重绘：增量帧先按父底色铺净控件盒，
    /// 再让控件自绘，消除半透明/抗锯齿边缘在旧像素上的逐次叠印，无需升级整帧。
    pub fn request_local_clear(
        &self,
        id: u64,
        parent_bg: crate::component::widget::label::BgSource,
        rect: (f32, f32, f32, f32),
    ) {
        self.local_clear_regions.borrow_mut().insert(id, (parent_bg, rect));
        self.record_dirty_region(id, rect);
    }

    /// 宿主是否为浮层（Dialog/Drawer/FloatLayout）：浮层内容不进基础层增量提交路径，
    /// 其内部件变化仍须 `mark_dirty_full`；Splitter/Tab 面板则可走局部脏区。
    fn host_is_overlay(&self, host_id: u64) -> bool {
        let Some(host) = self.get(host_id) else { return false; };
        let Ok(h) = host.lock() else { return false; };
        let a = h.as_any();
        a.downcast_ref::<crate::component::widget::dialog::Dialog>().is_some()
            || a.downcast_ref::<crate::component::widget::drawer::Drawer>().is_some()
            || a.downcast_ref::<crate::component::widget::float_layout::FloatLayout>().is_some()
    }

    /// 与 `record_dirty_region` 同口径，但直接接 `dirty_region_hints` 字段：
    /// 遍历 `self.widgets` 的循环里可只借这一 disjoint 字段，避免与 `&self.widgets` 冲突。
    fn push_dirty_region(
        hints: &RefCell<HashMap<u64, Vec<(f32, f32, f32, f32)>>>,
        host_id: u64,
        rect: (f32, f32, f32, f32),
    ) {
        let (x, y, w, h) = rect;
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let pad = 2.0;
        hints
            .borrow_mut()
            .entry(host_id)
            .or_default()
            .push((x - pad, y - pad, w + pad * 2.0, h + pad * 2.0));
    }

    /// 宿主内件变更的局部标脏：直接接已定位的内件指针，求其绝对布局盒登记到宿主脏区；
    /// 找不到有效几何时返回 false，由调用方保留整帧兜底。
    fn record_inner_region_by_ptr(&self, host_id: u64, inner: &WidgetPtr) -> bool {
        let Ok(w) = inner.lock() else { return false; };
        let (x, y) = w.get_position();
        let (rw, rh) = w.get_size();
        if rw <= 0.0 || rh <= 0.0 {
            return false;
        }
        Self::push_dirty_region(&self.dirty_region_hints, host_id, (x, y, rw, rh));
        true
    }

    /// 取走本帧登记的宿主局部重绘区；与控件自身 `dirty_region_hint()` 合并消费。
    fn take_dirty_region_hint(&self, id: u64) -> Option<Vec<(f32, f32, f32, f32)>> {
        let v = self.dirty_region_hints.borrow_mut().remove(&id)?;
        if v.is_empty() { None } else { Some(v) }
    }

    /// 测试专用：读取当前是否挂着全量重绘请求（用于钉住 `set_style_tokens` 换肤契约第 ③ 环）。
    #[cfg(test)]
    pub(crate) fn pending_full_render(&self) -> bool {
        self.needs_full_render
    }

    // ========== Form 表单校验编排 ==========

    /// 注册一个 FormItem 与其字段控件的关联，并快照字段初始值（供 resetFields 还原）。
    /// 在 build_widgets_recursive 处理 FormItem 时调用。
    /// 当前视图是否包含需要校验的表单字段
    pub fn has_form(&self) -> bool {
        !self.form_fields.is_empty()
    }

    pub fn register_form_item(&mut self, form_item_id: u64, field_id: u64) {
        self.form_fields.insert(field_id, form_item_id);
        if !self.form_item_ids.contains(&form_item_id) {
            self.form_item_ids.push(form_item_id);
        }
        let init = Self::read_widget_value(&self.widgets, field_id).unwrap_or_default();
        self.form_initial_values.insert(field_id, init);
    }

    /// 读取字段控件当前值（支持 Input/TextArea/Select/CheckBox/Switch）
    fn read_widget_value(widgets: &HashMap<u64, WidgetPtr>, id: u64) -> Option<String> {
        let ptr = widgets.get(&id).cloned()?;
        Self::read_value_from_widget_ptr(&ptr)
    }

    /// 从任意 widget 指针读取字段值，供顶层与 ScrollView 内层共用同一口径。
    fn read_value_from_widget_ptr(ptr: &WidgetPtr) -> Option<String> {
        let w = ptr.lock().ok()?;
        if let Some(i) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
            return Some(i.text.clone());
        }
        if let Some(t) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
            return Some(t.text.clone());
        }
        if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
            return Some(s.get_selected_value_string());
        }
        if let Some(c) = w.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
            return Some(if c.checked { "true".to_string() } else { String::new() });
        }
        if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
            return Some(if s.checked { "true".to_string() } else { String::new() });
        }
        None
    }

    /// 深查字段控件当前值：先查顶层主注册表，再下钻 ScrollView/Tab/Splitter 等宿主内件。
    /// 表单片段经 `update_region` 注入 `content_slot` ScrollView 时，其 FormItem/Input 不进主注册表，
    /// 只在宿主 inner cache 中；没有这一腿，校验/重置读到的恒为空值。
    fn read_field_value_deep(&self, id: u64) -> Option<String> {
        if let Some(v) = Self::read_widget_value(&self.widgets, id) {
            return Some(v);
        }
        let ptr = self.locate_inner_widget(id)?;
        Self::read_value_from_widget_ptr(&ptr)
    }

    /// 向任意 widget 指针写回字段值，供顶层与内层共用。
    fn write_value_to_widget_ptr(ptr: &WidgetPtr, value: &str) {
        if let Ok(mut w) = ptr.lock() {
            if let Some(i) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                i.set_text(value);
                return;
            }
            if let Some(t) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                t.set_text(value);
                return;
            }
            if let Some(c) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                c.checked = value == "true";
                return;
            }
            if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                s.checked = value == "true";
            }
        }
    }

    /// 深写字段值：顶层优先，未命中再下钻宿主内件。写的是 widget 对象自身（Arc<Mutex>），
    /// 内容不变时 ScrollView 的 `reuse_or_build` 会复用同一实例 ⇒ 重置值在后续帧保持。
    fn write_field_value_deep(&mut self, id: u64, value: &str) {
        if let Some(ptr) = self.widgets.get(&id).cloned()
            && Self::ptr_is_field_widget(&ptr) {
                Self::write_value_to_widget_ptr(&ptr, value);
                return;
            }
        if let Some(ptr) = self.locate_inner_widget(id) {
            Self::write_value_to_widget_ptr(&ptr, value);
        }
    }

    fn ptr_is_field_widget(ptr: &WidgetPtr) -> bool {
        match ptr.lock() {
            Ok(w) => {
                w.as_any().is::<crate::component::widget::input::Input>()
                    || w.as_any().is::<crate::component::widget::textarea::TextArea>()
                    || w.as_any().is::<crate::component::widget::check_box::CheckBox>()
                    || w.as_any().is::<crate::component::widget::switch::Switch>()
            }
            Err(_) => false,
        }
    }

    /// 深查 FormItem 指针：返回 (指针, 是否宿主内件)。内件需整帧重绘才能刷掉旧错误文字。
    fn find_form_item_widget(&self, id: u64) -> Option<(WidgetPtr, bool)> {
        let is_fi = |ptr: &WidgetPtr| -> bool {
            ptr.lock().map(|w| w.as_any().is::<crate::component::widget::form::FormItem>()).unwrap_or(false)
        };
        if let Some(ptr) = self.widgets.get(&id).cloned()
            && is_fi(&ptr) {
                return Some((ptr, false));
            }
        let ptr = self.locate_inner_widget(id)?;
        if is_fi(&ptr) {
            Some((ptr, true))
        } else {
            None
        }
    }

    /// 对单个字段执行校验：读取字段值 → 交给其 FormItem 校验 → 写回错误并标脏。
    /// 返回 (是否通过, 错误消息, prop)
    fn validate_single_field(&mut self, field_id: u64) -> (bool, String, String) {
        let form_item_id = match self.form_fields.get(&field_id).copied() {
            Some(f) => f,
            None => return (true, String::new(), String::new()),
        };
        let value = self.read_field_value_deep(field_id).unwrap_or_default();
        let mut ok = true;
        let mut message = String::new();
        let mut prop = String::new();
        if let Some((ptr, is_inner)) = self.find_form_item_widget(form_item_id) {
            if let Ok(mut w) = ptr.lock()
                && let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                    prop = fi.prop.clone();
                    fi.error = fi.validate(&value);
                    if let Some(m) = &fi.error {
                        ok = false;
                        message = m.clone();
                    }
                }
            self.dirty_widgets.insert(form_item_id);
            // 内件不进主注册表，增量脏区触不到 ⇒ 必须整帧重绘才能显示/擦除错误文字。
            if is_inner {
                self.needs_full_render = true;
            }
        }
        (ok, message, prop)
    }

    /// 在事件批次产出后调用：对其中 Blur/Change 命中的表单字段执行自动校验，
    /// 并为每个被校验字段追加一条 @validate 事件（value=是否通过, item_data=prop, old_value=错误消息）。
    pub fn run_form_validation(&mut self, events: &mut Vec<Event>) {
        if self.form_fields.is_empty() {
            return;
        }
        let mut targets: Vec<u64> = Vec::new();
        {
            let ff = &self.form_fields;
            for e in events.iter() {
                if (e.event_type == EventType::Blur || e.event_type == EventType::Change)
                    && ff.contains_key(&e.widget_id)
                {
                    targets.push(e.widget_id);
                }
            }
        }
        for field_id in targets {
            let form_item_id = self.form_fields[&field_id];
            let (ok, message, prop) = self.validate_single_field(field_id);
            events.push(
                Event::new(EventType::Validate, form_item_id)
                    .with_value(ok)
                    .with_item_data(prop)
                    .with_old_value(message),
            );
        }
    }

    /// 校验所有表单字段（提交时调用）；返回整体是否通过
    pub fn validate_all_forms(&mut self) -> bool {
        let fields: Vec<u64> = self.form_fields.keys().copied().collect();
        let mut all_ok = true;
        for field_id in fields {
            let (ok, _, _) = self.validate_single_field(field_id);
            if !ok {
                all_ok = false;
            }
        }
        self.needs_full_render = true;
        all_ok
    }

    /// 重置所有字段到初始值并清除错误（resetFields）
    pub fn reset_all_form_fields(&mut self) {
        let entries: Vec<(u64, u64)> = self.form_fields.iter().map(|(f, i)| (*f, *i)).collect();
        for (field_id, form_item_id) in entries {
            if let Some(init) = self.form_initial_values.get(&field_id).cloned() {
                self.write_field_value_deep(field_id, &init);
            }
            self.dirty_widgets.insert(field_id);
            if let Some((ptr, _is_inner)) = self.find_form_item_widget(form_item_id) {
                if let Ok(mut w) = ptr.lock()
                    && let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                        fi.clear_error();
                    }
                self.dirty_widgets.insert(form_item_id);
            }
        }
        // 表单片段多在 ScrollView 内件里，整帧重绘擦除旧值/旧错误文字（见 validate_single_field）。
        self.needs_full_render = true;
    }

    /// 清除所有校验提示（clearValidate），不改动字段值
    pub fn clear_all_form_validate(&mut self) {
        let items: Vec<u64> = self.form_item_ids.clone();
        for form_item_id in items {
            if let Some((ptr, _is_inner)) = self.find_form_item_widget(form_item_id) {
                if let Ok(mut w) = ptr.lock()
                    && let Some(fi) = w.as_any_mut().downcast_mut::<crate::component::widget::form::FormItem>() {
                        fi.clear_error();
                    }
                self.dirty_widgets.insert(form_item_id);
            }
        }
        self.needs_full_render = true;
    }

    pub fn clear_dirty(&mut self) {
        self.dirty_widgets.clear();
        self.dirty_region_hints.borrow_mut().clear();
        self.select_just_collapsed = false;
        self.needs_full_render = false;
        self.overlay_changed = false;
        self.overlay_removed = false;
        self.overlay_dirty = false;
        self.notification_dirty = false;
        // skip_next_base_hover 不在这里重置，需要在 handle_mouse_move 中消费
    }

    pub fn get_dirty_widgets(&self) -> &HashSet<u64> {
        &self.dirty_widgets
    }

    /// 已注册组件总数（性能诊断用：与脏组件数对照给 `dirty=n/total` 附加指标）。
    pub fn widget_count(&self) -> usize {
        self.widgets.len()
    }

    pub fn needs_full_render(&self) -> bool {
        self.needs_full_render
    }

    /// 脏集合里出现 Badge ⇒ 必须走整帧重合成（渲染入口把本值并入 `needs_full_render` 读数）。
    ///
    /// Badge 标记浮在包裹内容、父容器与兄弟件之上，属覆盖层；其盒外足迹会压到蓝色顶栏、
    /// 选中灰底按钮等**不同色**的像素上。增量帧只重画脏件本身，既画不出被遮住的兄弟件，
    /// 也没有任何「透明补底」能恢复它们（普通透明绘制是 no-op；`punch_transparent` 只打洞露出
    /// 窗口/3D 下层；铺单色底必然留下色块，即真机截图里的白框）。因此 Badge 一旦进脏集合，
    /// 就由整帧 `clear()` + 按声明顺序重合成统一收口，与 Label 文本压到后续兄弟件同属 C8 判据。
    /// 仅 `dirty_widgets` 非空时遍历，且 Badge 件数很少，常态零成本。
    pub fn dirty_badge_needs_full_render(&self) -> bool {
        if self.dirty_widgets.is_empty() {
            return false;
        }
        self.dirty_widgets.iter().any(|id| {
            self.widgets
                .get(id)
                .and_then(|ptr| ptr.lock().ok())
                .map(|w| {
                    w.as_any()
                        .downcast_ref::<crate::component::widget::badge::Badge>()
                        .is_some()
                })
                .unwrap_or(false)
        })
    }

    pub fn set_needs_full_render(&mut self, value: bool) {
        self.needs_full_render = value;
    }

    // ========== Overlay 层管理 ==========

    /// 注册 Overlay 条目
    ///
    /// 弹框/下拉等内容展开时调用，将弹出内容注册到 Overlay 层。
    /// 如果该 source_id 已有 Overlay 条目，先移除旧的再添加新的。
    pub fn register_overlay(&mut self, entry: OverlayEntry) {
        // 移除同 source_id 的旧条目
        self.overlay_entries.retain(|e| e.source_id != entry.source_id);
        self.overlay_entries.push(entry);
        self.overlay_changed = true;
    }

    /// 注销指定源组件的 Overlay 条目
    ///
    /// 弹框/下拉等内容收起时调用。
    pub fn unregister_overlay(&mut self, source_id: u64) {
        let before = self.overlay_entries.len();
        self.overlay_entries.retain(|e| e.source_id != source_id);
        if self.overlay_entries.len() != before {
            self.overlay_changed = true;
            self.overlay_removed = true;
            self.skip_next_base_hover = true;
        }
    }

    /// 是否存在任何 Overlay 条目
    pub fn has_overlay(&self) -> bool {
        !self.overlay_entries.is_empty()
    }

    /// 当前 Overlay 条目数（`perf|render.ovl_*` 插桩的 `ovl=` 列用）。
    ///
    /// 为什么要单独出口而不让调用方判 `has_overlay`：G0 取证时 `overlay_toggle` 段只有
    /// 「有/无」两态，无法区分「一个浮层 hover」与「多层浮层叠加」的耗时差——而这两者
    /// 恰好是本分支最主要的成本变量（`render_overlays` 逐条目重画）。成本仅一次 `Vec::len`。
    pub fn overlay_count(&self) -> usize {
        self.overlay_entries.len()
    }

    /// Overlay 源是否为 Tooltip（悬停穿透）。
    ///
    /// Tooltip 气泡由鼠标悬停驱动：不能参与鼠标移动的 Overlay 短路
    /// （否则气泡存在时基础层收不到移动事件，离开目标区后永远无法注销），
    /// 也不应拦截基础层点击（气泡对点击穿透，click_fn 恒返回 false）。
    fn is_tooltip_overlay(&self, source_id: u64) -> bool {
        match self.resolve_overlay_source(source_id) {
            Some(w) => match w.lock() {
                Ok(g) => g
                    .as_any()
                    .downcast_ref::<crate::component::widget::tooltip::Tooltip>()
                    .is_some(),
                Err(_) => false,
            },
            None => false,
        }
    }

    /// 是否存在非 Tooltip 的 Overlay（鼠标移动 hover 短路判定用）
    ///
    /// 装饰型 Overlay（零面积 bounds，见 [`is_decorative_overlay_bounds`]）同样不算遮挡：
    /// 它只是画在最上层的无交互图形，若按「有 Overlay」短路，基础层将收不到 mousemove/mousedrag
    /// ——设计器选中框一出现就会拖不动组件、悬停也没了高亮。
    /// 拖拽幽灵层（[`is_drag_ghost_overlay`]）同理必须透明：它出现时拖拽正在进行，短路一次
    /// 就等于此后的 mousedrag 全部不再派发，落点高亮与 `@drop` 直接失效。
    fn has_blocking_overlay(&self) -> bool {
        self.overlay_entries
            .iter()
            .any(|e| !self.is_tooltip_overlay(e.source_id) && !is_decorative_overlay_bounds(e.bounds) && !self.is_scope_host(e.source_id) && !is_drag_ghost_overlay(e.source_id) && !is_drop_indicator_overlay(e.source_id) && !is_guide_lines_overlay(e.source_id))
    }

    /// 解析 Overlay 源组件指针：先查顶层 widgets，再查 ScrollView 内部 Select 映射。
    fn resolve_overlay_source(&self, source_id: u64) -> Option<WidgetPtr> {
        self.widgets.get(&source_id).cloned()
            .or_else(|| self.overlay_inner_sources.get(&source_id).cloned())
    }

    // ==========  浮层宿主内容子件作用域（临时主表化）==========
    //
    // 一句话：一次事件派发期间，把 Dialog/Drawer 的内容子件**换进** `widgets`，跑完再换回。
    // 子件坐标已是窗口绝对坐标，所以通用链（那条件了 35+ 组件的 downcast 大海）原样就能
    // 点亮/滚动/拖拽/悬停/键盘地服务它们，也能让子件自己的下拉面板正常注册 Overlay。
    // 不新增任何「第四份分发代码」，也不会踩到 ScrollView/Tab/Splitter 的既有链路。

    /// 当前是否处于某个宿主的内容子件作用域内。
    #[inline]
    fn scope_active(&self) -> bool {
        self.host_scope.is_some()
    }

    /// 给定 Overlay 源是否为「当前作用域正在主表化的宿主自身」。
    ///
    /// 作用域内宿主自身的 Overlay 条目必须对**命中判定与遮挡判定都透明**，否则：
    /// - `overlay_hit_test` 恒返回宿主 id → 走 Overlay 分支 → 在 `return events` 处早退，子件通用链永远进不去；
    /// - Drawer 的 bounds 恒为全窗 → `click_in_overlay_bounds` 必真 → 在硬门处无条件早退。
    ///   宿主的 chrome（✕ / 遮罩关闭 / 标题栏拖拽）不受影响：那些点不落在子件矩形内，根本不会进入作用域。
    #[inline]
    fn is_scope_host(&self, source_id: u64) -> bool {
        match &self.host_scope {
            Some(s) => s.host_id == source_id,
            None => false,
        }
    }

    /// 内层 Overlay 源（容器缓存、不在主表的展开件）扫描出口。
    ///
    /// **作用域内恒空**：抽屉里按下另一个子件时，基础层 ScrollView 里展开着的下拉不该
    /// 抢走这次点击（各 finder 命中即 `return`，会把子件事件整个吞掉）；而本作用域自己的
    /// 子件此刻已在主表里，被 finder 的第一段扫到，无遗漏。
    fn inner_overlay_sources(&self) -> Box<dyn Iterator<Item = (&u64, &WidgetPtr)> + '_> {
        if self.scope_active() {
            Box::new(std::iter::empty())
        } else {
            Box::new(self.overlay_inner_sources.iter())
        }
    }

    /// 找出 `(x,y)` 处应进入作用域的浮层宿主：按 Overlay 叠放序**自顶向下**取第一个
    /// 命中为真的宿主（后注册的浮层在更上层，优先于下层抽屉）。
    /// `content = true` 按「子件矩形」判定（按下/双击），`false` 按「面板矩形」（滚轮/悬停）。
    fn scope_host_at(&self, x: f32, y: f32, content: bool) -> Option<u64> {
        for entry in self.overlay_entries.iter().rev() {
            let sid = entry.source_id;
            let Some(ptr) = self.resolve_overlay_source(sid) else {
                continue;
            };
            let Ok(w) = ptr.lock() else {
                continue;
            };
            // 非宿主（Select 下拉/Popup/Tooltip 等）交出空子件表，直接跳过
            if w.host_content_children().is_empty() {
                continue;
            }
            let hit = if content {
                w.host_content_hit(x, y)
            } else {
                w.host_panel_contains(x, y)
            };
            if hit {
                return Some(sid);
            }
        }
        // 常驻容器宿主（TabControl 等主表件，不在 Overlay 层注册）兜底。
        // 页内子件命中时同样进入宿主作用域，让通用链（弹层臂 / active-group 单选）
        // 服务页内子件。Overlay 宿主与不可见模态宿主跳过，避免双路径与误命中。
        for (hid, wptr) in &self.widgets {
            if self.overlay_entries.iter().any(|e| e.source_id == *hid) {
                continue;
            }
            if !self.host_alive_for_children(*hid) {
                continue;
            }
            let Ok(w) = wptr.lock() else {
                continue;
            };
            if w.host_content_children().is_empty() {
                continue;
            }
            let hit = if content {
                w.host_content_hit(x, y)
            } else {
                w.host_panel_contains(x, y)
            };
            if hit {
                tracing::debug!("resident host scope fallback hit id={}", hid);
                return Some(*hid);
            }
        }
        None
    }

    /// 键盘/IME 事件应进入哪个宿主的作用域：中心焦点指针指向某宿主的**内容子件**时返回该宿主 id。
    ///
    /// 兜底：`focused_id` 已被上一轮清成 `None`、但子件自身仍持文本焦点
    /// （`ime_mode_of_widget != 0` 即「正在光标闪烁的可编辑件」）时同样入作用域，
    /// 避免「点进抽屉输入框后打不出字」这种只能靠真机才能发现的问题。
    /// 焦点在主表件或容器内部件（ScrollView/Tab 页内，自有下钻链）时返回 `None`。
    fn focused_host_id(&self) -> Option<u64> {
        let fid = self.focused_id;
        if let Some(id) = fid
            && (self.widgets.contains_key(&id) || self.overlay_inner_sources.contains_key(&id)) {
                return None;
            }
        for (id, wptr) in &self.widgets {
            if !self.modal_host_is_visible(*id) {
                continue;
            }
            let Ok(w) = wptr.lock() else {
                continue;
            };
            let children = w.host_content_children();
            if children.is_empty() {
                continue;
            }
            if let Some(target) = fid {
                if children.iter().any(|(cid, _)| *cid == target) {
                    return Some(*id);
                }
                continue;
            }
            for (_, cptr) in &children {
                let focused = cptr
                    .lock()
                    .map(|cw| ime_mode_of_widget(&**cw) != 0)
                    .unwrap_or(false);
                if focused {
                    return Some(*id);
                }
            }
        }
        None
    }

    /// 把宿主的内容子件**临时换入**主注册表。
    /// 返回 `false` = 未进入（已在作用域内 / 宿主不在主表 / 无内容子件），调用方照常跑原始派发。
    fn begin_host_scope(&mut self, host_id: u64) -> bool {
        if self.host_scope.is_some() {
            return false;
        }
        let Some(host_ptr) = self.widgets.get(&host_id).cloned() else {
            return false;
        };
        let children: Vec<(u64, WidgetPtr)> = match host_ptr.lock() {
            Ok(w) => w.host_content_children(),
            Err(_) => return false,
        };
        if children.is_empty() {
            return false;
        }
        let mut child_ids = HashSet::with_capacity(children.len());
        let mut table: HashMap<u64, WidgetPtr> = HashMap::with_capacity(children.len() + 1);
        // 宿主自身留在表内：Overlay 重注册、可见性 reconcile、模态栈同步都按主表查它
        table.insert(host_id, host_ptr);
        for (cid, ptr) in children {
            child_ids.insert(cid);
            table.insert(cid, ptr);
        }
        let saved = std::mem::replace(&mut self.widgets, table);
        self.host_scope = Some(HostScopeState {
            host_id,
            child_ids,
            saved_widgets: saved,
        });
        true
    }

    /// 结束作用域：换回真实主表，并把本轮临时件的状态变化折算为宿主 Overlay 重绘 + 浮层源迁移。
    fn end_host_scope(&mut self) {
        let Some(state) = self.host_scope.take() else {
            return;
        };
        let HostScopeState { host_id, child_ids, saved_widgets } = state;
        // 换回前摘出临时件指针（换回后主表里就查不到了）
        let children: Vec<(u64, WidgetPtr)> = child_ids
            .iter()
            .filter_map(|id| self.widgets.get(id).map(|ptr| (*id, std::sync::Arc::clone(ptr))))
            .collect();
        let mut child_dirty = false;
        for id in &child_ids {
            if self.dirty_widgets.remove(id) {
                child_dirty = true;
            }
        }
        self.widgets = saved_widgets;
        if child_dirty {
            // 换回主表后，子件 id 已不在真实主表：`dirty_widgets` 留着它画不出来（空转）。
            // 但「折算去向」必须按宿主类型分流，否则会静默丢帧：
            //  - 模态浮层宿主（Dialog/Drawer/FloatLayout）：子件像素由宿主 Overlay 的 render_fn
            //    现读现画，置 overlay_dirty 重绘那一层即可（不重注册，避免条目抖动）。
            //  - 常驻容器宿主（TabControl 等，主表件、页内内容走基础层 render_tree）：子件像素
            //    是基础层内容的一部分。此前一律转 overlay_dirty ⇒ 基础层脏集为空、渲染早退门
            //    （render_dirty_window 的 no_dirty）直接跳过，宿主内容区一帧都不重绘。真机症状：
            //    统计页 TabPage 内 ScrollView 拖滚动条，offset 一路改到 165、滚动条几何也在变，
            //    但画面逐像素不动（滑块和内容都不动）——就是这个分流缺失。改法：把脏标折到宿主
            //    自身（主表件，可正常重绘其页内内容），并保留 overlay_dirty 供子件展开面板使用。
            let host_is_modal_overlay = self.widgets.get(&host_id).map(|wptr| {
                wptr.lock().map(|w| {
                    use crate::component::widget::{dialog::Dialog, drawer::Drawer, float_layout::FloatLayout};
                    w.as_any().is::<Dialog>() || w.as_any().is::<Drawer>() || w.as_any().is::<FloatLayout>()
                }).unwrap_or(false)
            }).unwrap_or(false);
            if !host_is_modal_overlay {
                self.dirty_widgets.insert(host_id);
            }
            self.overlay_dirty = true;
        }
        let host_alive = self.host_alive_for_children(host_id);
        for (id, ptr) in &children {
            let entry_present = self.overlay_entries.iter().any(|e| e.source_id == *id);
            if entry_present && host_alive {
                // 子件展开的下拉/日期面板：离开主表后仍需被 finder 解析 → 迁入内层源映射
                self.overlay_inner_sources.insert(*id, std::sync::Arc::clone(ptr));
            } else {
                // 本轮收起（或宿主已关）：清掉内层源；收起路径里的 `unregister_overlay` 已由通用链做过
                self.overlay_inner_sources.remove(id);
                if entry_present {
                    self.unregister_overlay(*id);
                }
            }
            if !host_alive && self.focused_id == Some(*id) {
                self.focused_id = None;
            }
        }
        // 焦点指针回填：通用链可能只写了子件自身的 `is_focused`（如 Tab 遍历之外的鼠标聚焦），
        // 而 `focused_id` 因换表回滚为空 → 后续打字/按键无从定位宿主。
        if self.focused_id.is_none() {
            for (id, ptr) in &children {
                let focused = ptr
                    .lock()
                    .map(|cw| ime_mode_of_widget(&**cw) != 0)
                    .unwrap_or(false);
                if focused {
                    self.focused_id = Some(*id);
                    break;
                }
            }
        }
    }

    /// 按 id 解析组件指针：主表 → 内层 Overlay 源 → 浮层宿主内容子件（三层兵底）。
    /// 供焦点态回填、焦点环绘制这类「拿着 id 就要到件」的旁路使用：子件作用域结束后
    /// `focused_id` 仍可能指向抽屉里的 Input，而此刻它既不在主表也不在内层源表。
    fn resolve_widget_by_id(&self, id: u64) -> Option<WidgetPtr> {
        if let Some(ptr) = self.widgets.get(&id) {
            return Some(std::sync::Arc::clone(ptr));
        }
        if let Some(ptr) = self.overlay_inner_sources.get(&id) {
            return Some(std::sync::Arc::clone(ptr));
        }
        for wptr in self.widgets.values() {
            let Ok(w) = wptr.lock() else {
                continue;
            };
            for (cid, cptr) in w.host_content_children() {
                if cid == id {
                    return Some(cptr);
                }
            }
        }
        None
    }

    /// 注销某浮层宿主**内容子件**留下的全部浮层痕迹（展开的下拉面板 + 内层源映射 + 残留脏/焦点）。
    fn purge_host_child_overlays(&mut self, host_id: u64) {
        let Some(host) = self.resolve_overlay_source(host_id) else {
            return;
        };
        let child_ids: Vec<u64> = match host.lock() {
            Ok(w) => w.host_content_children().into_iter().map(|(id, _)| id).collect(),
            Err(_) => return,
        };
        if child_ids.is_empty() {
            return;
        }
        let mut removed = false;
        for id in &child_ids {
            if self.overlay_entries.iter().any(|e| e.source_id == *id) {
                self.unregister_overlay(*id);
                removed = true;
            }
            self.overlay_inner_sources.remove(id);
            self.dirty_widgets.remove(id);
            if self.focused_id == Some(*id) {
                self.focused_id = None;
            }
        }
        if removed {
            self.needs_full_render = true;
        }
    }

    ///  孤儿浮层自愈：宿主已不可见时，其子件展开的下拉会永久留在 Overlay 层并吃掉点击。
    ///
    /// 为什么需要它：Dialog/Drawer 的 `visible: {{字段}}` 绑定走 `set_widget_attr` 的**兵底穿透**
    /// （只拦 FloatLayout/SpeedDial），既不经 `show_drawer` 也不经 `hide_drawer`，于是「绑定直接置
    /// is_visible=false」的关闭路径不会注销任何 Overlay——上一轮在抽屉里展开的下拉就成了孤儿。
    /// 改为在每次按下入口清理一遍（宿主数量极少，成本可忽略），不依赖任何单一关闭入口。
    fn gc_orphan_host_overlays(&mut self) {
        let hosts: Vec<u64> = self
            .widgets
            .iter()
            .filter_map(|(id, wptr)| {
                let Ok(w) = wptr.lock() else {
                    return None;
                };
                if w.host_content_children().is_empty() {
                    None
                } else {
                    Some(*id)
                }
            })
            .collect();
        for hid in hosts {
            if !self.host_alive_for_children(hid) {
                self.purge_host_child_overlays(hid);
            }
        }
    }

    /// 当前是否有**任何**展开的下拉/日期/颜色/级联/菜单面板（主表 + 内层源）。
    /// Escape 键据此决定「先收面板」还是「关宿主」（面板开着时 Escape 不该穿透去关抽屉）。
    fn any_expanded_popup_panel(&self) -> bool {
        self.find_expanded_select().is_some()
            || self.find_expanded_dropdown().is_some()
            || self.find_expanded_date_picker().is_some()
            || self.find_expanded_pagination().is_some()
            || self.find_open_color_picker().is_some()
            || self.find_open_cascader().is_some()
            || self.find_open_tree_select().is_some()
            || self.find_expanded_menu_bar().is_some()
    }

    /// 查找当前展开的 Select（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_select(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>()
                    && select.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>()
                    && select.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 Dropdown（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_dropdown(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(dd) = w.as_any().downcast_ref::<crate::component::widget::dropdown::Dropdown>()
                    && dd.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(dd) = w.as_any().downcast_ref::<crate::component::widget::dropdown::Dropdown>()
                    && dd.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 把当前窗口逻辑尺寸注入 Dropdown（供 `panel_rect()` 做贴屏翻转与夹取），
    /// 并把可能已越界的面板滚动偏移夹回 `[0, max]` 后同步给共享原子。
    ///
    /// 凡是要读/写 Dropdown 面板几何的入口（点击、鼠标移动、滚轮、命令式 show/toggle）都必须
    /// 先过这一步：漏注入 ⇒ 该帧面板退回旧几何（不翻不夹），绘制矩形与命中矩形就会分叉。
    fn sync_dropdown_viewport(&self, dd: &mut crate::component::widget::dropdown::Dropdown) {
        dd.viewport = (self.window_width, self.window_height);
        dd.clamp_panel_scroll();
    }

    /// 收集所有处于展开态的可搜索 Select：顶层注册表 + 容器内部。
    ///
    /// ScrollView 等容器缓存的 Select **不在** `widgets` 中，只在展开时经
    /// `overlay_inner_sources` 登记一份指针。键盘处理若只扫顶层 `widgets`，
    /// 「Select 写在片段/ScrollView 里」这一最常见写法在展开后打字毫无反应、
    /// 下拉也不过滤。返回 (组件 id, 指针)，id 即事件源（内部件为模板 id）。
    fn expanded_filterable_selects(&self) -> Vec<(u64, WidgetPtr)> {
        let mut out: Vec<(u64, WidgetPtr)> = Vec::new();
        for (id, ptr) in self.widgets.iter().chain(self.inner_overlay_sources()) {
            let hit = if let Ok(w) = ptr.lock() {
                w.as_any()
                    .downcast_ref::<crate::component::widget::select::Select>()
                    .map(|s| s.is_expanded && s.is_filterable)
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                out.push((*id, std::sync::Arc::clone(ptr)));
            }
        }
        out
    }

    /// 查找当前「展开且可搜索」的 TreeSelect（含顶层与 ScrollView 内部），供键盘/IME 截获。
    /// 与 [`Self::expanded_filterable_selects`] 同构：容器缓存的内容子件不在 `widgets` 里，
    /// 只在展开时经 `overlay_inner_sources` 登记一份指针，必须一并扫。
    fn expanded_searchable_tree_selects(&self) -> Vec<(u64, WidgetPtr)> {
        let mut out: Vec<(u64, WidgetPtr)> = Vec::new();
        for (id, ptr) in self.widgets.iter().chain(self.inner_overlay_sources()) {
            let hit = if let Ok(w) = ptr.lock() {
                w.as_any()
                    .downcast_ref::<crate::component::widget::tree_select::TreeSelect>()
                    .map(|ts| ts.is_searching())
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                out.push((*id, std::sync::Arc::clone(ptr)));
            }
        }
        out
    }

    /// 查找当前「展开且数值框正在编辑」的 ColorPicker（含顶层与 ScrollView 内部），
    /// 供字符/功能键截获。与 filterable Select 同构（§84 ColorPicker 键盘编辑）。
    fn expanded_editing_color_pickers(&self) -> Vec<(u64, WidgetPtr)> {
        let mut out: Vec<(u64, WidgetPtr)> = Vec::new();
        for (id, ptr) in self.widgets.iter().chain(self.inner_overlay_sources()) {
            let hit = if let Ok(w) = ptr.lock() {
                w.as_any()
                    .downcast_ref::<crate::component::widget::color_picker::ColorPicker>()
                    .map(|cp| cp.is_expanded && cp.is_editing())
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                out.push((*id, std::sync::Arc::clone(ptr)));
            }
        }
        out
    }

    /// 标脏展开态 Select 所在宿主：顶层件直接进 `dirty_widgets`；容器内部件（其 id 不在
    /// `widgets` 里，直接塞 `dirty_widgets` 画不出来）改为标脏缓存它的那个 ScrollView。
    fn mark_select_host_dirty(&mut self, id: u64, target: &WidgetPtr) {        if self.widgets.contains_key(&id) {
            self.dirty_widgets.insert(id);
            return;
        }
        let mut host: Option<u64> = None;
        for (sid, widget) in &self.widgets {
            let hit = if let Ok(mut w) = widget.lock() {
                w.as_any_mut()
                    .downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    .map(|s| s.mark_inner_dirty(target))
                    .unwrap_or(false)
            } else {
                false
            };
            if hit {
                host = Some(*sid);
                break;
            }
        }
        if let Some(sid) = host {
            self.dirty_widgets.insert(sid);
        }
    }

    /// 查找当前展开的 DatePicker（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_date_picker(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(dp) = w.as_any().downcast_ref::<crate::component::widget::date_picker::DatePicker>()
                    && dp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(dp) = w.as_any().downcast_ref::<crate::component::widget::date_picker::DatePicker>()
                    && dp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的每页条数下拉（Pagination，含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_pagination(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>()
                    && pg.is_size_expanded() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>()
                    && pg.is_size_expanded() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 ColorPicker（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_color_picker(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(cp) = w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(cp) = w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 Cascader（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_cascader(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>()
                    && ca.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>()
                    && ca.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 TreeSelect（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_open_tree_select(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_expanded {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 MenuBar（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_menu_bar(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>()
                    && mb.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>()
                    && mb.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 查找当前展开的 SpeedDial（含顶层与 ScrollView 内部），返回其 id 与 widget 指针
    fn find_expanded_speed_dial(&self) -> Option<(u64, WidgetPtr)> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>()
                    && sd.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        for (id, widget) in self.inner_overlay_sources() {
            if let Ok(w) = widget.lock()
                && let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>()
                    && sd.is_open() {
                        return Some((*id, std::sync::Arc::clone(widget)));
                    }
        }
        None
    }

    /// 标记 overlay 层需要重绘（不触发基础层重绘）
    pub fn mark_overlay_dirty(&mut self) {
        self.overlay_dirty = true;
    }

    /// overlay 层是否需要重绘
    pub fn is_overlay_dirty(&self) -> bool {
        self.overlay_dirty
    }

    /// 通知层是否需要重绘（淡出动画等）
    pub fn is_notification_dirty(&self) -> bool {
        self.notification_dirty
    }

    /// 是否注册了动画组件（Loading/SpriteAnimation/FrameAnimation/PropertyAnimation）
    /// 用于 LoadingTick 在无动画时跳过锁与遍历，避免空转
    pub fn has_animation_widgets(&self) -> bool {
        if !self.anim_widget_ids.is_empty() {
            return true;
        }
        // 在途状态过渡 / 隐式动画补间需逐帧推进（否则 `tick_loading_widgets` 不会被调用、
        // 补间卡在首帧）。无可视动画件但仍有 tween 在跑时，靠本门保持 `LoadingTick` 节拍。
        if !self.active_tweens.is_empty() {
            return true;
        }
        // ScrollView 内部可能含有 Loading / 不确定态 Progress，这些子组件不在顶层
        // anim_widget_ids 中；若不检查，LoadingTick 会直接跳过、内部动画不会旋转。
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.has_animation() {
                        return true;
                    }
                // 顶层 List 的滚动渐进/惯性动画在跑时需保持逐帧驱动（与 SV 同一惯例）。
                if let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>()
                    && list.scroll_anim_active() {
                        return true;
                    }
                // Splitter 面板子件（Path A 展平）同样不进 anim_widget_ids，
                // 面板内 FrameAnimation/Loading 需下钻判定，否则 LoadingTick 直接跳过、
                // on_frame_tick 永不触发（设计器设备轮询/流水线全挂）。
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && splitter.has_animation() {
                        return true;
                    }
                // TabPage 内嵌 ScrollView 同样不进 anim_widget_ids：滚轮增量只写入动画 target，
                // 若本门不下钻，app 会跳过 LoadingTick ⇒ tick_loading_widgets 里的 Tab 推进
                // 永远不执行，统计页表现为「滚动条可拖、滚轮无效」（拖滚动条走即时落位）。
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && tab.has_animation() {
                        return true;
                    }
                // 顶层 Tree/Table/TextArea/RichEditor 同理（与 SV/List 同一惯例）。
                if let Some(grid) = w.as_any().downcast_ref::<crate::component::widget::grid_view::GridView>()
                    && grid.scroll_anim_active() { return true; }
                if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                    && tree.scroll_anim_active() {
                        return true;
                    }
                if let Some(table) = w.as_any().downcast_ref::<crate::component::widget::table::Table>()
                    && table.scroll_anim_active() {
                        return true;
                    }
                if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                    && ta.scroll_anim_active() {
                        return true;
                    }
                if let Some(re) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && re.scroll_anim_active() {
                        return true;
                    }
            }
        }
        false
    }

    /// 是否有组件声明需要逐帧驱动（通道）。
    /// `LoadingTick` 据此跳过锁与遍历，避免无 ticking 组件时 30fps 空转。
    pub fn has_tickable_widgets(&self) -> bool {
        !self.tickable_ids.is_empty()
    }

    /// 驱动全部覆写 [`Widget::tick`] 的组件（含 B 通道自定义组件）。
    ///
    /// 与 `tick_loading_widgets` 的区别：后者按具体内置类型 downcast（应用侧类型无从参与），
    /// 本方法只走 [`Widget`] trait 上的通用钩子，**无需知道组件具体类型**。返回 `true` 表示
    /// 至少一个组件状态变化并已标脏，调用方据此触发一次增量重绘。
    pub fn tick_tickable_widgets(&mut self) -> bool {
        if self.tickable_ids.is_empty() {
            return false;
        }
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let ids: Vec<u64> = self.tickable_ids.iter().copied().collect();
        let mut changed = false;
        for id in ids {
            let Some(widget) = self.widgets.get(&id) else {
                // 组件已随子树重建消失：从集合剔除，免后续空转
                self.tickable_ids.remove(&id);
                continue;
            };
            if let Ok(mut w) = widget.lock()
                && w.tick(now_ms) {
                    self.dirty_widgets.insert(id);
                    changed = true;
                }
            // 锁被占（正在渲染/事件处理）：本帧跳过，下一帧自然补上，不阻塞循环
        }
        changed
    }

    /// 驱动 Loading、SpriteAnimation 和 FrameAnimation 的动画
    /// 返回 (has_anim, events)：has_anim 表示是否有动画组件，events 为动画触发的事件
    /// 优化：只遍历 anim_widget_ids 中的组件，避免遍历所有 widgets
    pub fn tick_loading_widgets(&mut self) -> (bool, Vec<crate::event::event::Event>) {
        let now_ms = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let mut has_anim = false;
        let mut events = Vec::new();

        // 收集 PropertyAnimation 的属性变更（延迟应用，避免借用冲突）
        // (target_ui_name, entity_name, property, value, anim_id, just_finished, on_finished)
        let mut prop_changes: Vec<PropChange> = Vec::new();

        // BehaviorAnimation 任意数值属性目标（Custom）：(target_ui_name, 属性名, 值)，延迟经 Widget::set_attr 应用
        let mut ba_custom_changes: Vec<(String, String, f32)> = Vec::new();

        // 只遍历动画组件，避免遍历所有 widgets
        let anim_ids: Vec<u64> = self.anim_widget_ids.iter().copied().collect();
        for id in anim_ids {
            if let Some(widget) = self.widgets.get(&id)
                && let Ok(mut w) = widget.lock() {
                    if let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                        loading.tick();
                        has_anim = true;
                        self.dirty_widgets.insert(id);
                    }
                    if let Some(anim) = w.as_any_mut().downcast_mut::<crate::component::widget::sprite_animation::SpriteAnimation>() {
                        if anim.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                        } else if anim.is_playing() {
                            has_anim = true;
                        }
                    }
                    if let Some(fa) = w.as_any_mut().downcast_mut::<crate::component::widget::frame_animation::FrameAnimation>() {
                        if fa.tick() {
                            has_anim = true;
                            // FrameAnimation 是非可视组件（render() 空实现），它本身不产生任何像素，
                            // 绝不能把「自己」登记进脏集合——否则一个 `running: true` 的帧驱动器（设计器
                            // 用它做设备/logcat 保活轮询）会让脏集合每帧恒非空，render_dirty_window 的
                            // 「脏集合空 + 无全屏标志即早退」短路永久失效，于是每帧都强制 present（vsync
                            // 全幅提交，桌面软高分下约 32ms/帧），UI 线程被钉死在满负荷重绘，鼠标事件排队
                            // 体感「卡死」。它的视觉副作用全部来自 @triggered 回调去 dirty 真正的目标控件：
                            // 回调改了字段 → 目标控件入脏集合 → 本帧正常重绘；回调没改任何东西 → 脏集合为空
                            // render_dirty_window 早退，不再空刷。故此处只发事件、不自标脏。
                            if fa.on_triggered.is_some() {
                                let event = crate::event::event::Event::new(
                                    crate::event::event::EventType::Triggered,
                                    id,
                                ).with_value(fa.current_frame as f64);
                                events.push(event);
                            }
                        } else if fa.is_running() {
                            has_anim = true;
                        }
                    }
                    // Timer：到点即冒泡 @triggered（value = 累计触发次数）。与 FrameAnimation 同款
                    // **绝不把自己登记进脏集合**：它 render() 空实现、不产生像素，一旦自身入脏，
                    // 「脏集合空即早退」的短路就永久失效，整窗会被钉在每帧 present 上。真正的像素变化
                    // 由 @triggered 回调去 dirty 目标控件产生；running 期间只置 has_anim 保住节拍。
                    if let Some(tm) = w.as_any_mut().downcast_mut::<crate::component::widget::timer::Timer>() {
                        if tm.tick(now_ms) {
                            has_anim = true;
                            if tm.on_triggered.is_some() {
                                let event = crate::event::event::Event::new(
                                    crate::event::event::EventType::Triggered,
                                    id,
                                ).with_value(tm.fire_count() as f64);
                                events.push(event);
                            }
                        } else if tm.is_running() {
                            has_anim = true;
                        }
                    }
                    if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::property_animation::PropertyAnimation>() {
                        let was_running = pa.is_running();
                        if pa.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                            // 收集属性变更
                            if let Some(ref target) = pa.target {
                                prop_changes.push((
                                    target.clone(),
                                    pa.entity.clone(),
                                    pa.property.clone(),
                                    pa.current_value,
                                    id,
                                    false,
                                    None,
                                ));
                            }
                        }
                        if pa.is_running() {
                            has_anim = true;
                        }
                        // 检查动画是否刚完成
                        if was_running && pa.is_finished()
                            && let Some(ref handler) = pa.on_finished {
                                prop_changes.push((
                                    String::new(), // 不需要应用属性
                                    None,
                                    pa.property.clone(),
                                    pa.current_value,
                                    id,
                                    true,
                                    Some(handler.clone()),
                                ));
                            }
                    }
                    // 沿路径位置驱动
                    if let Some(pa) = w.as_any_mut().downcast_mut::<crate::component::widget::path_animation::PathAnimation>() {
                        let was_running = pa.is_running();
                        if pa.tick(now_ms) {
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                            if let Some(ref target) = pa.target {
                                for (prop, val) in pa.current_changes() {
                                    prop_changes.push((
                                        target.clone(),
                                        None,
                                        prop,
                                        val,
                                        id,
                                        false,
                                        None,
                                    ));
                                }
                            }
                        }
                        if pa.is_running() {
                            has_anim = true;
                        }
                        if was_running && pa.is_finished()
                            && let Some(ref handler) = pa.on_finished {
                                prop_changes.push((
                                    String::new(),
                                    None,
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionX,
                                    0.0,
                                    id,
                                    true,
                                    Some(handler.clone()),
                                ));
                            }
                    }
                    // 回弹/展开动画帧驱动（Snapping 态下逐帧插值偏移）
                    if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>()
                        && swipe.is_animating() {
                            has_anim = true;
                            if swipe.tick(now_ms) {
                                self.dirty_widgets.insert(id);
                            }
                        }
                    // 每帧轮询驱动源采集量→区间映射+缓动→写回目标属性。
                    // 仅当映射结果较上次变化时才推送 prop_changes（避免无谓标脏/全量重绘）。
                    if let Some(ba) = w.as_any_mut().downcast_mut::<crate::component::widget::behavior_animation::BehaviorAnimation>() {
                        has_anim = true;
                        let src_name = ba.source.clone();
                        let tgt_name = ba.target.clone();
                        let sp = ba.source_property;
                        let tp = ba.target_property.clone();
                        if let (Some(src_name), Some(tgt_name)) = (src_name, tgt_name) {
                            // 采集驱动控件当前值（源控件锁独立于当前 ba 的 w，不冲突）
                            let src_val_opt: Option<f32> = self.get_widget_id_by_binding(&src_name)
                                .and_then(|sid| self.widgets.get(&sid).cloned())
                                .and_then(|sw| sw.lock().ok().map(|guard| crate::component::widget::behavior_animation::read_source_value(&**guard, sp)));
                            if let Some(src_val) = src_val_opt {
                                let new_val = ba.resolve(src_val);
                                if ba.needs_apply(new_val) {
                                    ba.last_target_value = new_val;
                                    // 几何/透明度目标沿用 AnimatableProperty 通路；任意数值属性走 set_attr 通路
                                    match tp {
                                        crate::component::widget::behavior_animation::TargetProperty::Custom(name) => {
                                            ba_custom_changes.push((tgt_name, name, new_val));
                                        }
                                        other => {
                                            let prop = match other {
                                                crate::component::widget::behavior_animation::TargetProperty::X => crate::component::widget::property_animation::AnimatableProperty::X,
                                                crate::component::widget::behavior_animation::TargetProperty::Y => crate::component::widget::property_animation::AnimatableProperty::Y,
                                                crate::component::widget::behavior_animation::TargetProperty::Width => crate::component::widget::property_animation::AnimatableProperty::Width,
                                                crate::component::widget::behavior_animation::TargetProperty::Height => crate::component::widget::property_animation::AnimatableProperty::Height,
                                                crate::component::widget::behavior_animation::TargetProperty::Opacity => crate::component::widget::property_animation::AnimatableProperty::Opacity,
                                                crate::component::widget::behavior_animation::TargetProperty::Custom(_) => unreachable!(),
                                            };
                                            prop_changes.push((tgt_name, None, prop, new_val, id, false, None));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // Video：读取最新帧驱动重绘，派发 @time/@ended
                    if let Some(video) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                        has_anim = true;
                        let info = video.tick();
                        if info.frame_changed {
                            self.dirty_widgets.insert(id);
                        }
                        if video.has_time_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Time,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                        if info.ended_edge && video.has_ended_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Ended,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                    }
                    // Audio：检测进度与结束，派发 @time/@ended
                    if let Some(audio) = w.as_any_mut().downcast_mut::<crate::component::widget::audio::Audio>() {
                        has_anim = true;
                        let info = audio.tick();
                        if audio.has_time_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Time,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                        if info.ended_edge && audio.has_ended_cb {
                            let e = crate::event::event::Event::new(
                                crate::event::event::EventType::Ended,
                                id,
                            ).with_value(info.position_secs);
                            events.push(e);
                        }
                    }
                    // Scene3D：自动旋转动画驱动（仅 3d feature，组件类型非 3d 构建不存在）
                    #[cfg(feature = "3d")]
                    if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                        if s3d.auto_rotate {
                            s3d.tick();
                            has_anim = true;
                            self.dirty_widgets.insert(id);
                        }
                    }
                }
        }

        // 应用 PropertyAnimation 的属性变更到目标控件
        for (target_name, entity_name, property, value, anim_id, just_finished, on_finished) in &prop_changes {
            // `entity_name` 仅在 3d 构建下参与 Scene3D 实体变换旁路；
            // 非 3d 时不消费，以下 cfg 提醒编译器保持无告警。
            #[cfg(not(feature = "3d"))]
            let _ = entity_name;
            // （`opacity` 动画）：透明度目标不落控件字段，而是落模块级 per-id 表
            // （[`set_widget_alpha_own`]，与 DSL 静态声明、伪类写入同一张表、同一个读取口）。
            // 此处**先记下、出块再写**：写表要取全局锁，而下面那段代码正持有 `target_widget` 的
            // Mutex guard——依「锁序铁律」绝不在持控件锁期间去够另一把锁（出块后 guard 已释放）。
            let mut pending_alpha: Option<(u64, f32)> = None;
            if !just_finished {
                // 查找目标控件并应用属性
                if let Some(target_id) = self.get_widget_id_by_binding(target_name)
                    && target_id != *anim_id
                        && let Some(target_widget) = self.widgets.get(&target_id)
                            && let Ok(mut tw) = target_widget.lock() {
                                // Scene3D 实体变换旁路——直接写入实体字段，
                                // 不走 set_position/set_size（Widget 几何 API），也不需 anim_rects
                                // 覆盖（Scene3D render 每帧从 entities 重新采集，下帧自然推新视口）。
                                #[cfg(feature = "3d")]
                                if property.is_entity3d() {
                                    if let Some(s3d) = tw
                                        .as_any_mut()
                                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                                    {
                                        s3d.apply_entity3d_transform(
                                            entity_name.as_deref(),
                                            property.clone(),
                                            *value,
                                        );
                                        drop(tw);
                                        self.dirty_widgets.insert(target_id);
                                    }
                                    continue;
                                }
                                match property {
                                    crate::component::widget::property_animation::AnimatableProperty::X => {
                                        let (_, y) = tw.get_position();
                                        tw.set_position(*value, y);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Y => {
                                        let (x, _) = tw.get_position();
                                        tw.set_position(x, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Width => {
                                        let (_, h) = tw.get_size();
                                        tw.set_size(*value, h);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Height => {
                                        let (w, _) = tw.get_size();
                                        tw.set_size(w, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::Opacity => {
                                        // 已接线（原 `TODO: Widget trait 暂不支持 opacity`）：
                                        // 值域沿用 `from/to` 的 f32（≤1.0 分数、>1.0 按 0..255 字节），
                                        // 换算与 DSL 静态属性同走 `locate::normalize_alpha` 一把尺。
                                        // 几何四档（X/Y/W/H）改的是控件自身，透明度改的是**渲染层作用域**，
                                        // 故不改控件、只记入待写表（出块后落全局 per-id 表）。
                                        pending_alpha = Some((target_id, *value));
                                    }
                                    // PathAnimation 位置/朝向应用
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionX => {
                                        let (_, y) = tw.get_position();
                                        tw.set_position(*value, y);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::PathPositionY => {
                                        let (x, _) = tw.get_position();
                                        tw.set_position(x, *value);
                                    }
                                    crate::component::widget::property_animation::AnimatableProperty::PathRotation => {
                                        tw.set_rotation(*value);
                                    }
                                    // 任意数值属性（CustomAttr）：经 Widget::set_attr 按名写回
                                    // （BehaviorAnimation 的 Custom 通路同款）。写的是控件自身
                                    // 状态/外观，几何矩形不变，故只靠下面那句 dirty 标脏即可；
                                    // 需要整帧重绘的控件（如 ScrollView 滚动）由其 render 侧的
                                    // 偏移变化判定自行升级为全量重绘。
                                    crate::component::widget::property_animation::AnimatableProperty::CustomAttr(attr_name) => {
                                        tw.set_attr(attr_name, &format!("{}", value));
                                    }
                                    // 非 3d 构建下，Scene3D 不存在，实体变换属性无目标，自然 no-op
                                    _ => {}
                                }
                                self.dirty_widgets.insert(target_id);
                            }
            }
            // 透明度目标出块落表（此时 `target_widget` 的 Mutex guard 已释放）。
            // 落表即生效于**下一帧渲染**：主递归与脏路径都读同一张全局表（上面已
            // `dirty_widgets.insert` 标脏），故本帧就会被重绘。
            if let Some((target_id, value)) = pending_alpha {
                set_widget_alpha_own(
                    target_id,
                    huiyu_gui_ui::tree::locate::normalize_alpha(value, None),
                );
                // 透明度必须整帧，不能只靠上面那句 `dirty_widgets.insert`——
                // 增量帧只重画该件、不会先擦掉它上一帧的像素（`render_dirty_window` 的增量分支
                // 不 clear），淡出时旧的不透明像素会与新的半透明叠加，实测表现为「淡不下去」。
                self.needs_full_render = true;
            }
            // 触发 @finished 回调
            if let Some(_handler) = on_finished {
                let event = crate::event::event::Event::new(
                    crate::event::event::EventType::Triggered,
                    *anim_id,
                ).with_value(*value as f64);
                events.push(event);
            }
        }

        // BehaviorAnimation 任意数值属性目标（Custom）应用：按 binding 名命中目标控件，
        // 经 Widget::set_attr 按属性名写回（组件的 BindableWidget 生成实现负责解析回填字段），
        // 命中即标脏触发局部重绘。几何/透明度目标已在上面 prop_changes 通路处理，此处不重复。
        for (target_name, attr_name, value) in &ba_custom_changes {
            if let Some(target_id) = self.get_widget_id_by_binding(target_name)
                && let Some(target_widget) = self.widgets.get(&target_id)
                    && let Ok(mut tw) = target_widget.lock() {
                        tw.set_attr(attr_name, &format!("{}", value));
                        self.dirty_widgets.insert(target_id);
                    }
        }

        // 注：光标闪烁由 app 的 LoadingTick 分支单独驱动（registry.tick_cursor_blink），
        // 此处不再调用，避免动画存在时被重复驱动导致闪烁频率翻倍。

        // 驱动 ScrollView 内部（非顶层）动画组件：这些子组件不在 anim_widget_ids 中，
        // 上面的循环触达不到，需单独取出 ScrollView 推进其内部 Loading/Progress。
        // 同一次扫描顺带收集顶层 List（其滚动渐进/惯性动画需逐帧推进，与 SV 同一惯例）。
        let mut scroll_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        let mut list_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // 顶层 Tree/Table/TextArea/RichEditor：滚动渐进/惯性动画同样需逐帧推进（与 SV/List 同一惯例）
        let mut scroll_adv_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // 顶层 Splitter 面板子件（Path A 展平、不进主注册表）的动画需宿主下钻驱动，
        // 与 ScrollView 内部动画同一惯例（设计器编辑区 FrameAnimation 即挂在此处）。
        let mut splitter_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // 顶层 TabControl 的页内 ScrollView 同样不在主注册表：滚轮走渐进/惯性时需要宿主
        // 下钻逐帧推进（与 Splitter 同一惯例），否则 offset 停在动画 target、画面不动。
        let mut tab_entries: Vec<(u64, WidgetPtr)> = Vec::new();
        // 滚动帧里冒泡的 Overlay 注册/注销请求。循环内持有各 SV 的锁，
        // 注册还要反查宿主内部件指针，故先收集、循环后统一应用（与鼠标移动路径同构）。
        let mut tick_inner_regs = Vec::new();
        let mut tick_inner_unregs: Vec<u64> = Vec::new();
        for (id, w) in &self.widgets {
            if let Ok(gw) = w.lock() {
                if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    .is_some()
                {
                    scroll_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::splitter::Splitter>()
                    .is_some()
                {
                    splitter_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::tab::TabControl>()
                    .is_some()
                {
                    tab_entries.push((*id, w.clone()));
                } else if gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::list::List>()
                    .is_some()
                {
                    list_entries.push((*id, w.clone()));
                } else if gw.as_any().is::<crate::component::widget::grid_view::GridView>()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::tree::Tree>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::table::Table>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::textarea::TextArea>()
                    .is_some()
                    || gw
                    .as_any()
                    .downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    .is_some()
                {
                    scroll_adv_entries.push((*id, w.clone()));
                }
            }
        }
        for (sid, sptr) in scroll_entries {
            // 返回 (needs_repaint, keep_alive, events, overlays)：
            // - needs_repaint：自身滚动动画推进或内部子件确有像素变化 ⇒ 把整个 ScrollView 标脏重渲染；
            // - keep_alive：内部仅存在在跑的动画（如 running 的 FrameAnimation 心跳帧）⇒ 只保活
            //   LoadingTick、不标脏宿主。二者混同（旧实现把 keep 也当 advanced）会让含心跳帧的
            //   ScrollView 每帧被整块标脏，damage 越过渲染器全幅 swizzle 阈值退化成整屏刷新。
            let (needs_repaint, keep_alive, inner_events, inner_overlays) = if let Ok(mut w) = sptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    Some(scroll) => {
                        // 先推进自身滚动渐进/惯性动画（改 scroll_offset），再驱动内部动画子组件。
                        let scrolled = scroll.advance_scroll_anim();
                        let (repaint, keep) = scroll.tick_animations();
                        let needs_repaint = scrolled || repaint;
                        let keep_alive = keep || needs_repaint;
                        // 渐进/惯性帧推进 `scroll_offset` 时，`set_scroll_offset` 会收起
                        // 内部浮层（Select/Dropdown/Pagination…）并冒泡 Unregister 请求；本 tick
                        // 路径此前**不消费**该请求 ⇒ 滚轮已滚、面板逻辑上也已收起，Overlay 条目
                        // 却仍留在注册表里继续绘制（实测：平滑滚动后 Dropdown 面板悬在旧屏幕位置、
                        // 与触发器脱节，且点击被它吃掉）。与点击/移动/滚轮三条转发腿同构：此处一并
                        // 取走，循环后统一应用。
                        let reqs = if needs_repaint { scroll.take_pending_overlay() } else { Vec::new() };
                        // 冒泡内部 FrameAnimation 的 @triggered 事件与滚动动画冒泡的 @scroll
                        (needs_repaint, keep_alive, scroll.take_pending_events(), reqs)
                    }
                    None => (false, false, Vec::new(), Vec::new()),
                }
            } else {
                (false, false, Vec::new(), Vec::new())
            };
            // 滚动帧里冒泡的 Overlay 请求：Register 需要先反查宿主内部件指针（供后续
            // Overlay 内点击折算），故在锁内取好后延到循环外应用。
            for req in inner_overlays {
                match req {
                    crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                        let target = entry.source_id;
                        let inner = sptr
                            .lock()
                            .ok()
                            .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                                .and_then(|s| s.find_widget_by_id(target)));
                        tick_inner_regs.push((target, inner, entry));
                    }
                    crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(target) => {
                        tick_inner_unregs.push(target);
                    }
                }
            }
            if !inner_events.is_empty() {
                events.extend(inner_events);
            }
            if keep_alive {
                has_anim = true;
            }
            if needs_repaint {
                has_anim = true;
                self.dirty_widgets.insert(sid);
                // 滚动动画推进后，内嵌 Html/Video 叠加层需跟随平移（与滚轮/拖拽路径一致）
                if let Ok(w) = sptr.lock()
                    && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        Self::update_html_overlay_for_scroll(scroll);
                        Self::update_video_overlay_for_scroll(scroll);
                    }
            }
        }

        for (lid, lptr) in list_entries {
            let advanced = if let Ok(mut w) = lptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    Some(list) => list.advance_scroll_anim(),
                    None => false,
                }
            } else {
                false
            };
            if advanced {
                has_anim = true;
                self.dirty_widgets.insert(lid);
            }
        }

        // 驱动顶层 Splitter 面板内动画子件并回收其冒泡事件（FrameAnimation
        // @triggered 等）——面板子件不在主注册表，需宿主 tick_animations 下钻推进。
        // tick_animations 把「有在跑动画需继续驱动」(keep_alive) 与「本帧确有像素变化」(needs_repaint)
        // 分开返回：仅 needs_repaint 时才标脏宿主 Splitter 全屏；keep_alive 只置 has_anim 让 LoadingTick
        // 保活轮询。否则编辑器面板内的常驻心跳帧（running 的 FrameAnimation）会每帧空标脏 → 每帧全屏
        // present（≈32ms/帧）钉死 UI 线程（设计器「打开工程后卡死、项目树点不开」即此）。
        for (spid, sptr) in splitter_entries {
            let (needs_repaint, keep_alive, inner_events) = if let Ok(mut w) = sptr.lock() {
                match w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    Some(splitter) => {
                        let (repaint, keep) = splitter.tick_animations();
                        (repaint, keep, splitter.take_pending_events())
                    }
                    None => (false, false, Vec::new()),
                }
            } else {
                (false, false, Vec::new())
            };
            if !inner_events.is_empty() {
                events.extend(inner_events);
            }
            if keep_alive {
                has_anim = true;
            }
            if needs_repaint {
                // 面板内动画子件真实变化：登记其布局盒为宿主局部脏区，避免一个自转的
                // Loading/Sprite 把一个 2880×1659 画布钉成每帧全屏重绘。
                self.dirty_widgets.insert(spid);
                let regions = if let Ok(w) = sptr.lock() {
                    w.as_any()
                        .downcast_ref::<crate::component::widget::splitter::Splitter>()
                        .map(|splitter| splitter.take_anim_dirty_rects())
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                if regions.is_empty() {
                    self.needs_full_render = true;
                } else {
                    for r in regions {
                        self.record_dirty_region(spid, r);
                    }
                }
            }
        }

        // 顶层 TabControl 页内 ScrollView 的滚动动画推进（统计页滚轮逐帧落位的驱动腿）。
        for (tid, tptr) in tab_entries {
            let advanced = if let Ok(w) = tptr.lock() {
                w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    .map(|tab| tab.tick_animations()).unwrap_or(false)
            } else {
                false
            };
            if advanced {
                // 页内 SV 不在主表脏区体系，偏移推进后须标脏宿主 Tab 才能重绘其区域
                has_anim = true;
                self.dirty_widgets.insert(tid);
            }
        }

        for (aid, aptr) in scroll_adv_entries {
            let advanced = if let Ok(mut w) = aptr.lock() {
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    grid.advance_scroll_anim()
                } else if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.advance_scroll_anim()
                } else if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    table.advance_scroll_anim()
                } else if let Some(ta) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    ta.advance_scroll_anim()
                } else if let Some(re) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    re.advance_scroll_anim()
                } else {
                    false
                }
            } else {
                false
            };
            if advanced {
                has_anim = true;
                self.dirty_widgets.insert(aid);
            }
        }

        // 驱动在途状态过渡 / 隐式动画补间——按 `now_ms` 推进进度、缓动插值写回宿主属性。
        // 与 `PropertyAnimation` 共用同一 `EasingCurve` + 时间轴口径，但目标是「宿主某属性写值」而非可视件。
        // 首帧锚定 `start_ms`；`progress>=1` 即完成并从 `active_tweens` 移除。写回走 `set_attr` 直写 + 固化
        // `attr_value_memo` + 标脏，**不走** `set_widget_attr`（避开隐式拦截二次起补）。目标件已消失 ⇒ 丢弃该补间。
        if !self.active_tweens.is_empty() {
            let mut idx = 0usize;
            while idx < self.active_tweens.len() {
                let pending_start = self.active_tweens[idx].start_ms;
                let start = if pending_start == 0 {
                    self.active_tweens[idx].start_ms = now_ms;
                    now_ms
                } else {
                    pending_start
                };
                let dur = self.active_tweens[idx].duration_ms;
                let easing = self.active_tweens[idx].easing;
                let from = self.active_tweens[idx].from;
                let to = self.active_tweens[idx].to;
                let tid = self.active_tweens[idx].target;
                let tattr = self.active_tweens[idx].attr.clone();
                let raw = if dur == 0 {
                    1.0
                } else {
                    (now_ms.saturating_sub(start) as f32) / (dur as f32)
                };
                let raw = raw.clamp(0.0, 1.0);
                let cur = from.lerp(&to, easing.apply(raw));
                let finished = raw >= 1.0;
                let val_str = cur.to_attr_string();
                if self.widgets.contains_key(&tid) {
                    // 补间写回的 `opacity` 同样不是任何控件的字段 ⇒ 主表腿必须自己落全局表，
                    // 否则 V2 状态过渡 / V4 隐式动画 / PropertyAnimation 里所有淡入淡出都只动了
                    // 插值器、像素恒停在起值。内层件腿不用在这里特判——下面的穿透出口顶部有同一拦截。
                    // 整帧而非标脏：理由同 `set_inner_attr_penetrating`（增量帧擦不掉上一帧的不透明像素）。
                    if tattr == "opacity" {
                        if let Some(alpha) = huiyu_gui_ui::tree::locate::alpha_from_text(&val_str) {
                            set_widget_alpha_own(tid, alpha);
                        }
                        self.attr_value_memo.entry(tid).or_default().insert(tattr.to_string(), val_str);
                        self.dirty_widgets.insert(tid);
                        self.needs_full_render = true;
                        has_anim = true;
                        if finished {
                            self.active_tweens.remove(idx);
                        } else {
                            idx += 1;
                        }
                        continue;
                    }
                    if let Some(wptr) = self.widgets.get(&tid) {
                        if let Ok(mut w) = wptr.lock() {
                            w.set_attr(&tattr, &val_str);
                        }
                        self.attr_value_memo.entry(tid).or_default().insert(tattr.to_string(), val_str);
                        self.dirty_widgets.insert(tid);
                        has_anim = true;
                    }
                    if finished {
                        self.active_tweens.remove(idx);
                    } else {
                        idx += 1;
                    }
                } else if self.set_inner_attr_penetrating(tid, &tattr, &val_str) {
                    // 主表 miss **不等于**目标件消失——它很可能是宿主内部件（ScrollView 内容 /
                    // Tab 页 / Splitter 面板 / Dialog·Drawer·FloatLayout 内容 / Badge 子件）。构建期
                    // `collect_states_walk` 是全树递归，这些内部件早已拿到 `visual_states` /
                    // `state_transitions` / `implicit_anims` 声明，补间也确实被起了；但本处旧实现只查
                    // 主表，一发现 miss 就整条丢弃 ⇒ 内部件的 V2 过渡 / V4 隐式动画静默无效果
                    // （桌面腿实测：`active_tweens` 在第一帧 tick 后即空、件上像素停在起值）。
                    // 现改为走穿透出口继续推进：命中即固化 memo + 保住补间，由穿透臂内部按宿主类型
                    // 选正确刷新方式（Overlay 重注册 / 整帧 / 标脏）。
                    // ⚠ 刻意不走 `set_widget_attr`：它开头的 V4 隐式拦截会让「补间写回」再起一条补间
                    // ⇒ 补间自增殖（每帧新增一条）。
                    self.attr_value_memo.entry(tid).or_default().insert(tattr.to_string(), val_str);
                    has_anim = true;
                    if finished {
                        self.active_tweens.remove(idx);
                    } else {
                        idx += 1;
                    }
                } else {
                    // 穿透也未命中：目标件确已随子树重建消失 ⇒ 丢弃补间，不前进 idx
                    // （remove 后后继元素自然前移）。
                    self.active_tweens.remove(idx);
                }
            }
        }

        // 应用本帧滚动冒泡的 Overlay 请求：注销会让 overlay_removed 置位，
        // 上层据此整帧重绘，把留在屏幕上的旧面板像素一并擦掉。
        for (reg_id, inner, entry) in tick_inner_regs {
            if let Some(inner) = inner {
                self.overlay_inner_sources.insert(reg_id, inner);
            }
            self.register_overlay(entry);
        }
        for unreg_id in tick_inner_unregs {
            self.overlay_inner_sources.remove(&unreg_id);
            self.unregister_overlay(unreg_id);
        }

        (has_anim, events)
    }

    /// Overlay 是否刚发生变化（新增/移除），需要全量渲染
    pub fn overlay_just_changed(&self) -> bool {
        self.overlay_changed
    }

    /// Overlay 是否刚被移除（需要全量渲染来恢复被遮挡的内容）
    pub fn overlay_just_removed(&self) -> bool {
        self.overlay_removed
    }

    /// 渲染所有 Overlay 条目（在所有普通组件渲染完成后调用）
    pub fn render_overlays(&self, render: &mut dyn Render) {
        for entry in &self.overlay_entries {
            // Overlay（Dialog / Drawer / FloatLayout / Select 下拉 / Menu…）在整树递归
            // **之外**单独成帧，故它不再天然落在宿主件的 alpha 作用域里 ⇒ 这里按 `source_id`
            // 现算生效值补上作用域，让「宿主淡 ⇒ 浮层整块一起淡、且与主帧不漂移」。
            // 无声明时取到 255 = 恒等 ⇒ 存量页面逐位照旧。
            let alpha = self.widget_alpha_effective(entry.source_id);
            render.push_alpha(alpha);
            (entry.render_fn)(render);
            render.pop_alpha();
        }
        // 拖拽插入指示线 + 幽灵影像：仅在拖拽 Active 时绘制。
        if self.drag.is_active() {
            // 插入线：行级落点插入位绘一条主色细带（纵向列表/表格=高 2 横线，横向标签条=宽 2 竖线）。
            if let Some((lx, ly, lw, lh)) = self.drag_insert_rect
                && lw > 0.0 && lh > 0.0 {
                    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
                    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
                    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
                    use huiyu_gui_ui::style::color::Color;
                    use huiyu_gui_ui::style::color_style::ColorStyle;
                    let theme = crate::theme::get_theme();
                    let c = Color::rgba(theme.primary_color.red, theme.primary_color.green, theme.primary_color.blue, 235);
                    let rect = Rectangle::new(lx as i32, ly as i32, lw.max(1.0) as i32, lh.max(1.0) as i32);
                    let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c)));
                    render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
                }
            if let Some(ghost) = &self.drag_ghost {
                ghost.render(render, self.window_width, self.window_height);
            }
        }
        // 通用焦点环：在所有普通组件与 Overlay 之后统一绘制，故恒压在最上层
        //（含浮层内件），不被后续面板遮挡。
        self.render_focus_ring(render);
    }

    /// 检测 Overlay 层是否被点击
    ///
    /// 从后往前遍历（后注册的在最上层），返回命中的 source_id
    pub fn overlay_hit_test(&self, x: f32, y: f32) -> Option<u64> {
        // 从后往前遍历，后注册的在上层
        for entry in self.overlay_entries.iter().rev() {
            let (bx, by, bw, bh) = entry.bounds;
            if x >= bx && x <= bx + bw && y >= by && y <= by + bh
                && (entry.click_fn)(x, y) {
                    return Some(entry.source_id);
                }
        }
        None
    }

    /// 获取所有 Overlay 条目的边界区域列表（用于脏渲染时判断重叠）
    pub fn get_overlay_bounds(&self) -> Vec<(f32, f32, f32, f32)> {
        self.overlay_entries.iter().map(|e| e.bounds).collect()
    }

    /// **C2′**：保存浮层背景的唯一口径。五处 `app.rs` 调用点全部走这里，避免
    /// 「一处局部、一处整幅」的口径漂移（M101 同族教训：两处脏渲染路径必须同口径）。
    ///
    /// - 有通知时回退整幅：通知没有统一的 bounds API，局部快照会在通知区域留下残影；
    /// - 无浮层时回退整幅（调用点本应在 `has_overlay()` 分支内，这里是防御）；
    /// - 其余把 overlay 区域交给后端做局部快照，后端不支持时自动回退整幅。
    pub fn save_background_smart(&self, render: &mut dyn Render) {
        if self.has_notifications() || !self.has_overlay() {
            render.save_background();
            return;
        }
        render.save_background_regions(&self.get_overlay_bounds());
    }

    pub fn has_expanded_select(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(widget) = widget_ptr.lock()
                && let Some(select) = widget.as_any().downcast_ref::<crate::component::widget::select::Select>()
                    && select.is_expanded {
                        return true;
                    }
        }
        false
    }

    pub fn mark_select_collapsed(&mut self) {
        self.select_just_collapsed = true;
    }

    pub fn was_select_just_collapsed(&self) -> bool {
        self.select_just_collapsed
    }

    /// 标记需要重注册 overlay 的 widget（Select filterable 模式下 filter_text 变化时调用）
    pub fn mark_overlay_reregister(&mut self, widget_id: u64) {
        self.pending_overlay_reregister.insert(widget_id);
    }

    /// 取出并清空需要重注册 overlay 的 widget ID 集合
    pub fn take_overlay_reregister(&mut self) -> HashSet<u64> {
        std::mem::take(&mut self.pending_overlay_reregister)
    }

    /// 设置 Select 的过滤后选项索引（供 View 层通过 filter-method 回调后调用）
    pub fn set_filtered_options(&mut self, widget_id: u64, indices: Vec<usize>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    select.set_filtered_options(indices);
                    self.dirty_widgets.insert(widget_id);
                    // 如果当前展开，需要重注册 overlay
                    if select.is_expanded {
                        self.pending_overlay_reregister.insert(widget_id);
                    }
                    return true;
                }
        false
    }

    /// 处理 pending overlay 重注册（在 render 之前调用）
    pub fn process_overlay_reregister(&mut self) {
        let reregister_ids = std::mem::take(&mut self.pending_overlay_reregister);
        for id in reregister_ids {
            self.unregister_overlay(id);
            // 先收集需要创建 overlay 的信息，避免借用冲突。
            // 源组件可能不在顶层 widgets（片段/ScrollView 内的 Select 只在展开时经
            // `overlay_inner_sources` 登记一份指针），两处都要查，否则搜索框打字后
            // 下拉列表仍是旧的过滤结果。
            let source = self
                .widgets
                .get(&id)
                .cloned()
                .or_else(|| self.overlay_inner_sources.get(&id).cloned());
            let overlay_to_register = {
                if let Some(widget_ptr) = source {
                    if let Ok(mut w) = widget_ptr.lock() {
                        if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                            if select.is_expanded {
                                // 视口传给组件：下拉贴底时上翻，避免整块面板掉出客户区
                                Some(select.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                            // Dialog：内容子组件状态（打字/光标/勾选）变化 → 以新快照重注册 Overlay 全量重画面板
                            if dialog.is_visible {
                                Some(dialog.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                            // Drawer：同 Dialog，内容子组件状态变化 → 以新快照重注册 Overlay 全量重画面板
                            if drawer.is_visible {
                                Some(drawer.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                            // FloatLayout：同 Dialog，内容子组件状态变化 → 以新快照重注册 Overlay 全量重画面板
                            if fl.is_visible {
                                Some(fl.create_overlay_entry(id, self.window_width, self.window_height))
                            } else {
                                None
                            }
                        } else if let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                            // TreeSelect：搜索文本变化会增删面板可见行 ⇒ 面板高度变了，
                            // 必须以新 bounds 重注册 Overlay，否则面板沿用旧尺寸裁掉新行/留白。
                            if ts.is_expanded {
                                Some(ts.create_overlay_entry(id))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(overlay) = overlay_to_register {
                self.register_overlay(overlay);
            } else if !self.widgets.contains_key(&id) {
                // 内部件已收起（或不再需要 Overlay）：清掉源映射，
                // 避免后续点击/悬停按旧 id 命中已失效的指针
                self.overlay_inner_sources.remove(&id);
            }
        }
    }

    /// C3 通用钩子开关：恒开（原 `HYGUI_WIDGET_ROW_DIRTY` 环境变量通道已固化删除）。
    fn c3_row_dirty_hook_enabled() -> bool {
        true
    }

    /// 单个脏 widget 的统一渲染：[`Self::render_dirty_widgets`] 与
    /// [`Self::render_dirty_widgets_only`] **必须**共用本函数——透明度、增量标记、
    /// ScrollView 视口注入与 C3 行区间裁剪四件事只要一条腿漏做，就会出现
    /// 「走哪条脏路径画面不同」（M101 C3 的同口径要求）。
    fn render_dirty_widget_one(&self, id: u64, widget: &mut dyn Widget, render: &mut dyn Render) {
        // P1-4：单节点 patch 置隐藏的件在增量帧同样跳过（像素由全帧清底覆盖）。
        if self.is_widget_hidden(id) {
            return;
        }
        // 滚动条"外挂"窗口最右边缘：渲染前把视口宽度告知 ScrollView
        if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
            scroll.viewport_width = self.window_width;
            scroll.viewport_height = self.window_height;
        }
        // 增量帧必须吃同一份 `opacity`，否则「整树帧半透明、脏帧不透明」的
        // 漂移会在鼠标划过后被肉眼看见。本路径手里只有 id、没有组件树 ⇒
        // 系数取自全局唯一真源 + 父链现算（值与上一次整树渲染逐位相等）。
        let alpha = self.widget_alpha_effective(id);
        render.push_alpha(alpha);
        // 单件 hover 背景切换的局部清底：先以父底色铺净控件盒（含 2px 抗锯齿外缘），
        // 再自绘控件，避免半透明背景/字形边缘在旧帧上逐次叠印。
        if let Some((parent_bg, (cx, cy, cw, ch))) = self.local_clear_regions.borrow_mut().remove(&id) {
            use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
            use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
            use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
            let pad = 2.0f32;
            let rect = Rectangle::new(
                (cx - pad).floor() as i32,
                (cy - pad).floor() as i32,
                (cw + pad * 2.0).ceil() as i32,
                (ch + pad * 2.0).ceil() as i32,
            );
            let attr = DrawAttr::new().fill_attr(
                FillAttr::new().color_style(
                    huiyu_gui_ui::style::color_style::ColorStyle::Color(parent_bg.resolve()),
                ),
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, attr)));
        }
        widget.set_render_incremental(true);
        // C3 通用钩子：控件自述行区间 → 整帧夹进区间并集（兜底裁剪，防控件画出去）
        // 并登记局部脏区（后端支持脏矩形时呈现走局部提交）。控件返回 None 时整控件重画，
        // 行为与引入钩子前逐位一致。
        let mut hint = if Self::c3_row_dirty_hook_enabled() {
            widget.dirty_region_hint().filter(|r| !r.is_empty())
        } else {
            None
        };
        // 宿主内件（Splitter 面板 / Tab 页）变化时由注册表登记的局部重绘区，
        // 与控件自身 C3 提示合并：两处都可能需要同一帧刷新（如条悬停 + 页内文本变）。
        if let Some(extra) = self.take_dirty_region_hint(id) {
            if let Some(h) = hint.as_mut() {
                h.extend(extra);
            } else {
                hint = Some(extra);
            }
        }
        if let Some(rects) = hint {
            // 并集作为兜底裁剪窗（多矩形时取包围盒；后端还会与既有 clip 栈求交）。
            let mut u = rects[0];
            for &(x, y, w, h) in &rects[1..] {
                let x2 = u.0 + u.2;
                let y2 = u.1 + u.3;
                u = (u.0.min(x), u.1.min(y), x2.max(x + w) - u.0.min(x), y2.max(y + h) - u.1.min(y));
            }
            render.push_clip_f32(u.0, u.1, u.2, u.3);
            for &(x, y, w, h) in &rects {
                render.add_damage_hint(x, y, w, h);
            }
            widget.render(render);
            render.pop_clip();
        } else {
            widget.render(render);
        }
        render.pop_alpha();
    }

    /// 脏件渲染的**确定次序**：按 widget id 升序（id 在建树时按声明顺序低位递增分配，
    /// 升序即 z-order）。`dirty_widgets` 是 `HashSet`，直接遍历次序随机；当脏件彼此重叠
    /// （如全窗视频 Surface 与其上的协作光标 UI）时，随机次序会让覆盖关系逐帧翻转、
    /// 光标被视频抹掉。两条脏渲染路径统一走此排序，与整树递归的声明次序一致。
    fn sorted_dirty_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.dirty_widgets.iter().copied().collect();
        ids.sort_unstable();
        ids
    }

    pub fn render_dirty_widgets(&self, render: &mut dyn Render) {
        // 渲染脏 widgets（不渲染 overlay，由调用方负责）；按 z-order 确定性排序。
        for id in self.sorted_dirty_ids() {
            if let Some(widget_ptr) = self.widgets.get(&id)
                && let Ok(mut widget) = widget_ptr.lock() {
                    self.render_dirty_widget_one(id, &mut **widget, render);
                }
        }
    }

    /// 只渲染脏 widgets，不渲染 overlay 层
    pub fn render_dirty_widgets_only(&self, render: &mut dyn Render) {
        for id in self.sorted_dirty_ids() {
            if let Some(widget_ptr) = self.widgets.get(&id)
                && let Ok(mut widget) = widget_ptr.lock() {
                    self.render_dirty_widget_one(id, &mut **widget, render);
                }
        }
    }

    // ===== 整页末尾统一合成主树徽标标记（框架根治徽标溢出被常驻层/rail 覆盖）=====

    /// 清空主树徽标收集表：由 `WidgetFactory::render_tree_for_view_sync` 在每次整树渲染入口调用，
    /// 随后主递归 [`push_badge_mark`](Self::push_badge_mark) 重新收集本视图主树的 Badge。
    /// 常驻层(rail)经同一入口渲染，清的是 rail 自己的表，二者互不串扰。
    pub fn reset_badge_marks(&self) {
        self.badge_mark_widget_ids.borrow_mut().clear();
    }

    /// 登记一个主树徽标 id（主递归命中 Badge 时调用；整树渲染入口已先 [`reset_badge_marks`](Self::reset_badge_marks)）。
    pub fn push_badge_mark(&self, id: u64) {
        self.badge_mark_widget_ids.borrow_mut().push(id);
    }

    /// 整页末尾统一合成徽标标记：重放主树徽标的**标记**（数字/圆点），令其压在内容与常驻层(rail)之上。
    ///
    /// 只画标记（[`Badge::render_mark`](crate::component::widget::badge::Badge::render_mark)），
    /// 不重画背景与包裹内容。调用点须落在**基础层末尾**——rail 无裁剪整带重绘之后、
    /// flush_shapes/save_background/render_overlays 之前——这样被 rail 盖掉的徽标溢出会重新压回上层，
    /// 且背景快照也含标记。收集表只含主树徽标，故 ScrollView/Splitter/Tab/Dialog 自渲染子树内的
    /// 徽标不受影响（其标记仍按视口裁剪由各自宿主内联绘制）。已销毁徽标经 [`Self::get`] 落空自动跳过。
    pub fn render_badge_marks(&self, render: &mut dyn Render) {
        for id in self.badge_mark_widget_ids.borrow().iter() {
            if let Some(widget_ptr) = self.widgets.get(id)
                && let Ok(w) = widget_ptr.lock()
                    && let Some(badge) = w.as_any().downcast_ref::<crate::component::widget::badge::Badge>() {
                        badge.render_mark(render);
                    }
        }
    }

    pub fn has_focused_input(&self) -> bool {
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        return true;
                    }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        return true;
                    }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        return true;
                    }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && tab.has_focused_input() {
                        return true;
                    }
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>()
                    && pg.is_jumper_focused() {
                        return true;
                    }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.has_focused_input() {
                        return true;
                    }
                // S1：Splitter 聚焦子件（内部持有的 Input/TextArea）
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && splitter.has_focused_input() {
                        return true;
                    }
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>()
                    && dialog.is_visible && dialog.has_focused_input() {
                        return true;
                    }
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>()
                    && drawer.is_visible && drawer.has_focused_input() {
                        return true;
                    }
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.is_visible && fl.has_focused_input() {
                        return true;
                    }
            }
        }
        false
    }

    /// 重扫聚焦输入，写入 `Application::ime_mode` 软键盘类型信号（0=无 1=单行 2=多行 3=数字 4=密码）。
    /// 由 core 在处理 MousePressedEvent 后调用（点击是焦点唯一入口），Android backend 主线程
    /// 轮询该信号跃迁以弹/收软键盘。与 has_focused_input 同源遍历；各容器自报 ime_mode
    ///（未聚焦返回 0，不中断扫描；首个非 0 即赢家——全局单一聚焦输入不变式）。
    pub fn update_ime_mode(&self) {
        let mut mode: u8 = 0;
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
                    && input.is_focused {
                        mode = if input.is_password { 4 } else if input.is_number { 3 } else { 1 };
                        break;
                    }
                if let Some(textarea) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused { mode = 2; break; }
                if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused { mode = 2; break; }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    let m = tab.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(pg) = w.as_any().downcast_ref::<crate::component::widget::pagination::Pagination>()
                    && pg.is_jumper_focused() { mode = 3; break; }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let m = scroll.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                // S1：Splitter 聚焦子件的软键盘类型
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    let m = splitter.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    let m = dialog.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    let m = drawer.ime_mode();
                    if m != 0 { mode = m; break; }
                }
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    let m = fl.ime_mode();
                    if m != 0 { mode = m; break; }
                }
            }
        }
        let app = huiyu_gui_core::common::global_api::get_instance();
        let prev = app.ime_mode.swap(mode, std::sync::atomic::Ordering::Relaxed);
        // Android 专属唤醒：本函数跑在 huiyu-ui-loop 线程，跃迁处理在 winit 主线程的
        // UserEvent::ImePoll 事件臂。每次点击聚焦输入（mode>0）都要投递，而非仅跃迁时：
        // 用户用返回键/下拉手势收起键盘面板时焦点未丢、信号不跃迁，再点输入框若无本次
        // 投递则无人重弹（真机复现：收起后再点时而不出）。mode==0 不发（无焦点无需弹）。
        #[cfg(target_os = "android")]
        if prev != mode || mode > 0 {
            if prev != mode {
                // 取证面包屑：弹/收每一次跃迁都留痕，与壳 HuiyuIme.show/hide 日志对账断链位置。
                tracing::debug!("ime_mode 跃迁 {prev} -> {mode}");
            }
            if let Some(proxy) = app.event_loop_proxy.as_ref() {
                let _ = proxy.send_event(huiyu_gui_core::app::app::UserEvent::ImePoll);
            }
        }
        #[cfg(not(target_os = "android"))]
        let _ = prev;
    }

    /// 帧同步驱动光标闪烁（由 tick_loading_widgets 调用）
    /// 返回 true 表示有光标可见性变化需要重绘
    pub fn tick_cursor_blink(&mut self) -> bool {
        let mut changed = false;
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    if tab.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    // S1：Splitter 子件由自身 render 绘制，光标闪烁标脏重绘即可
                    if splitter.tick_cursor() {
                        changed = true;
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if dialog.is_visible && dialog.tick_cursor() {
                        changed = true;
                        // 光标闪烁态存于共享子组件，仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
                } else if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    if drawer.is_visible && drawer.tick_cursor() {
                        changed = true;
                        // 同 Dialog：光标闪烁仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
                } else if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.is_visible && fl.tick_cursor() {
                        changed = true;
                        // 同 Dialog：光标闪烁仅需重绘 Overlay 层（不重注册，避免条目抖动）
                        self.overlay_dirty = true;
                    }
            }
        }
        changed
    }

    /// 清除所有基础层组件的焦点和 hover 状态
    /// 在 overlay/Select 等拦截点击时调用，确保 Input/TextArea/Select 等组件正确失焦
    /// `exclude_id` 指定不需要清除焦点的组件 ID（通常是被点击的 Select）
    fn clear_base_layer_focus_and_hover(&mut self, events: &mut Vec<Event>, exclude_id: Option<u64>) {
        self.clear_base_layer_focus_and_hover_at(events, exclude_id, None);
    }

    /// 同 [`Self::clear_base_layer_focus_and_hover`]，额外携带本次按下坐标 `press_pos`。
    /// 供 `FloatLayout` 内容输入判断「点的是编辑条自身还是外部」：点自身不派发 `@blur`，
    /// 点外部则清焦点并上抛 `@blur/@change`，让内联编辑点击别处即失焦保存。
    fn clear_base_layer_focus_and_hover_at(
        &mut self,
        events: &mut Vec<Event>,
        exclude_id: Option<u64>,
        press_pos: Option<(f32, f32)>,
    ) {
        // 点在已聚焦的输入框自身时不做失焦（宿主作用域换表后，浮层内容输入会暂时成为主表件）
        let mut keep_focus: Option<u64> = None;
        for (id, widget) in &self.widgets {
            if exclude_id == Some(*id) {
                continue;
            }
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    let (ix, iy) = input.get_position();
                    let (iw, ih) = input.get_size();
                    let press_on_self = press_pos.is_some_and(|(x, y)| {
                        x >= ix && x <= ix + iw && y >= iy && y <= iy + ih
                    });
                    if press_on_self && input.is_focused {
                        keep_focus = Some(*id);
                    }
                    // 记录进入时的焦点/悬停态：只有发生跃变的件才需要重画（下方据此决定是否标脏）。
                    let state_changed = !press_on_self && (input.is_focused || input.is_hovered);
                    if !press_on_self && input.is_focused {
                        // InputNumber：失焦先把输入解析/钳制/按精度归一化，再据规范化后的文本判断是否变化
                        // 归一化前先上屏 IME 合成串，令 changed/cur 与 set_focused 内部收尾同口径，
                        // 保证随失焦派发的 @change value 含合成串（而非上屏前的空串）。
                        if input.finalize_ime_preedit(true) {
                            self.needs_full_render = true;
                        }
                        if input.is_number {
                            input.normalize_number();
                        }
                        // 失焦提交：内容相对聚焦时发生变化则额外派发 @change（Element 语义）
                        let changed = input.text != input.text_on_focus;
                        let cur = input.text.clone();
                        input.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if !press_on_self && input.is_hovered {
                        input.is_hovered = false;
                    }
                    // 仅在焦点/悬停跃变时标脏：既未聚焦也未悬停的 Input 外观与上一帧一致，无需重画。
                    // 此前无条件标脏会把全窗所有输入件在一次点击里全部刷一遍，撑大 damage 矩形、
                    // 触发多余 present（真机上表现为点输入框把整条顶栏/底部条连同其下方区域一起重绘）。
                    // 新点击聚焦的件由 handle_mouse_click_inner 单独标脏；本函数只负责擦除「刚失焦/刚离开悬停」件的旧边框。
                    if state_changed {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let (tx, ty) = textarea.get_position();
                    let (tw, th) = textarea.get_size();
                    let press_on_self = press_pos.is_some_and(|(x, y)| {
                        x >= tx && x <= tx + tw && y >= ty && y <= ty + th
                    });
                    if press_on_self && textarea.is_focused {
                        keep_focus = Some(*id);
                    }
                    // 记录进入时的焦点/悬停态，仅在跃变时标脏（理由同 Input，避免无谓扩大 damage 矩形）。
                    let state_changed = !press_on_self && (textarea.is_focused || textarea.is_hovered);
                    if !press_on_self && textarea.is_focused {
                        // 失焦提交：内容相对聚焦时发生变化则额外派发 @change（Element 语义）
                        // 先上屏合成串，令 cur 反映上屏后的全文。
                        if textarea.finalize_ime_preedit(true) {
                            self.needs_full_render = true;
                        }
                        let changed = textarea.text != textarea.text_on_focus;
                        let cur = textarea.text.clone();
                        textarea.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if !press_on_self && textarea.is_hovered {
                        textarea.is_hovered = false;
                    }
                    if state_changed {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    // 记录进入时的交互态（焦点/悬停/工具栏热态），仅在跃变时标脏（理由同 Input）。
                    let state_changed = rich.is_focused || rich.is_hovered || rich.toolbar_hot.is_some();
                    if rich.is_focused {
                        // 先上屏合成串，令 cur 反映上屏后的全文。
                        if rich.finalize_ime_preedit(true) {
                            self.needs_full_render = true;
                        }
                        let changed = rich.text != rich.text_on_focus;
                        let cur = rich.plain_text();
                        rich.close_menu();
                        rich.table_focus = None;
                        rich.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(cur));
                        }
                    }
                    if rich.is_hovered {
                        rich.is_hovered = false;
                    }
                    rich.toolbar_hot = None;
                    if state_changed {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Code：可编辑时失焦清除光标/焦点态（编辑回写走 @input，失焦不再补发 @change）
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && code.is_focused {
                        code.set_focused(false);
                        events.push(Event::new(EventType::Blur, *id));
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    // 记录进入时的焦点/悬停态，仅在跃变时标脏（理由同 Input）。
                    let state_changed = select.is_focused || select.is_hovered;
                    if select.is_focused {
                        select.is_focused = false;
                    }
                    if select.is_hovered {
                        select.is_hovered = false;
                    }
                    if state_changed {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && button.is_hovered {
                        button.is_hovered = false;
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_hovered {
                        use crate::operation::hoverable::Hoverable;
                        slider.handle_mouse_move(-1.0, -1.0);
                        self.dirty_widgets.insert(*id);
                    }
                // Pagination：跳转框聚焦/悬停高亮随失焦清除（卡片不自持背景，需全量重绘擦除光标）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.clear_interaction() {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    use crate::operation::hoverable::Hoverable;
                    if tab.is_hovered() {
                        tab.handle_mouse_move(-1.0, -1.0);
                        self.dirty_widgets.insert(*id);
                    }
                    // 清除 Tab 内部 Input/TextArea 的焦点
                    if tab.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                // Splitter：面板内 Input/TextArea 的焦点由其自持，点别处同样需失焦
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.clear_input_focus() {
                        self.dirty_widgets.insert(*id);
                    }
                // FloatLayout：内容子件不进主表，点浮层外部时清内部输入焦点并上抛 @blur/@change
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.blur_input_focus_on_outside_press(events, press_pos) {
                        self.dirty_widgets.insert(*id);
                    }
                // Badge: 清除内部子组件（Button/Label）的 hover 状态
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && badge.clear_content_interaction() {
                        self.dirty_widgets.insert(*id);
                    }
            }
        }
        // 中心焦点指针归位：清焦点后，被排除件(exclude_id)或本次点击自身的输入件仍持焦，否则无焦点。
        // 与各件自身 is_focused 取并集，令 Tab 遍历起点/焦点环/浮层归还统一以此为准。
        self.focused_id = keep_focus.or(exclude_id);
    }

    ///  覆盖层拦截的失焦副作用：按下命中**拦截型常驻覆盖层**时内容层收不到按下
    /// （命中优先独占派发，不走双发），但内容中聚焦的输入/展开态仍需照常清除——对齐
    /// 「不相交双发」模式下内容层收到按下时的 blur 行为。上抛 Blur/Change 事件（与
    /// [`handle_mouse_click`](Self::handle_mouse_click) 同形），由调用方走既有校验/回调链。
    pub fn blur_focus_for_overlay_press(&mut self) -> Vec<Event> {
        self.blur_focus_for_overlay_press_at(0.0, 0.0)
    }

    /// 同 [`Self::blur_focus_for_overlay_press`]，携带按下坐标以区分浮层内/外点击。
    pub fn blur_focus_for_overlay_press_at(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = Vec::new();
        self.clear_base_layer_focus_and_hover_at(&mut events, None, Some((x, y)));
        events
    }

    /// 右键（上下文菜单）派发：命中 bounds 包含点击点的所有 widget，派发 `ContextMenu` 事件
    /// （value="x,y" 窗口坐标；`@contextmenu` handler 名经 EventType::from_str 通用注册）。
    /// 不进左键交互链：不清焦点/hover、不收起已展开面板，保持当前 UI 状态。
    /// 右键落在非 Tooltip Overlay（下拉/弹框面板）bounds 内时吞掉，不穿透到底层组件。
    ///  右键派发门面：命中浮层内容子件时改为在其作用域内跑通用链（单趟互斥）。
    /// 抽屉里写 `@contextmenu` 的 Table/Tree/Label 由此获得与基础层完全同款的命中派发。
    pub fn handle_context_menu(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = if let Some(h) = self.scope_host_at(x, y, true)
            && self.begin_host_scope(h) {
                let inner = self.handle_context_menu_inner(x, y);
                self.end_host_scope();
                inner
            } else {
                self.handle_context_menu_inner(x, y)
            };
        for ev in &mut events {
            ev.pointer_pos = Some((x, y));
        }
        events
    }

    fn handle_context_menu_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        let in_overlay = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡不拦截（与左键点击穿透语义一致）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // 拖拽幽灵层透明：它只是影像，右键本应落在其下方的真实组件上。
            if is_drag_ghost_overlay(entry.source_id) {
                return false;
            }
            // 拖放指示层（插入线/ghost 候选框）同样只画不拦。
            if is_drop_indicator_overlay(entry.source_id) {
                return false;
            }
            // P2-8 辅助线层同样只画不拦。
            if is_guide_lines_overlay(entry.source_id) {
                return false;
            }
            // 作用域内宿主自身条目透明（否则抽屉面板的全窗 bounds 会吞掉子件的右键）
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });
        if in_overlay {
            return Vec::new();
        }

        let mut events = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                    let mut ev = Event::new(EventType::ContextMenu, *id)
                        .with_value(format!("{:.0},{:.0}", x, y));
                    // Tab 条带右键：把命中页签索引一并交给 @contextmenu（如页签关闭菜单），
                    // 右键空白处则不带 item_index，由业务侧自行兜底。
                    if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                        && let Some(idx) = tab.strip_index_at(x, y) {
                            ev = ev.with_item_index(idx);
                        }
                    events.push(ev);
                }
                // Splitter 面板内的子件不进主注册表：与双击同口径按命中内部子件补发
                // @contextmenu，并附带 Tab 条带页签索引或 Tree 节点 key。
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && let Some((cid, cptr)) = splitter.hit_content_child_widget(x, y)
                    && let Ok(cw) = cptr.lock() {
                        let mut ev = Event::new(EventType::ContextMenu, cid)
                            .with_value(format!("{:.0},{:.0}", x, y));
                        if let Some(tab) = cw.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                            && let Some(idx) = tab.strip_index_at(x, y) {
                                ev = ev.with_item_index(idx);
                            }
                        if let Some(tree) = cw.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                            && let Some((key, node_data)) = tree.node_data_at_point(x, y) {
                                ev = ev.with_target_node(key, node_data);
                            }
                        events.push(ev);
                    }
                // ScrollView/TabControl 内部内容组件穿透命中（含 Label 等非交互组件，
                // template_id 即 @contextmenu 注册的组件 id）
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for tid in scroll.collect_context_menu_targets(x, y) {
                        events.push(Event::new(EventType::ContextMenu, tid)
                            .with_value(format!("{:.0},{:.0}", x, y)));
                    }
                }
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    for tid in tab.collect_context_menu_targets(x, y) {
                        events.push(Event::new(EventType::ContextMenu, tid)
                            .with_value(format!("{:.0},{:.0}", x, y)));
                    }
                }
            }
        }
        events
    }

    ///  按下派发门面：命中浮层宿主的**内容子件**时，改为把该宿主的内容子件临时主表化，
    /// 再跑那条件了 35+ 组件的通用链（单趟互斥——抽屉里的子件被点，就不该再让基础层抢这一下）。
    ///
    /// 不命中的情况（面板留白 / 标题栏 / ✕ / 遮罩）逐字沿用旧链：宿主自身的 chrome 关闭语义零回归。
    /// 基础层的失焦副作用在本门面里、**换表前**清（与旧链入口处那次 `clear_base_layer_focus_and_hover`
    /// 等价；一旦换表，该次清理只能够到子件、基础层就漏 @blur/@change 了）。
    pub fn handle_mouse_click(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        self.last_pointer_pos = Some((x, y));
        // M32 手势：按下链喂入识别器（仅命中 gesture-enabled 组件时，空表零开销）。
        let mut events = self.feed_gesture_down(x, y);
        // 孤儿浮层自愈：上一轮在抽屉/对话框里展开的下拉，若宿主已由 `visible: {{...}}` 绑定
        // 直接置不可见（不经 show/hide 入口、也不注销 Overlay），此刻会永久挂在 Overlay 层吃掉点击。
        self.gc_orphan_host_overlays();
        let host = self.scope_host_at(x, y, true);
        let scoped = match host {
            Some(h) => {
                self.clear_base_layer_focus_and_hover_at(&mut events, None, Some((x, y)));
                self.begin_host_scope(h)
            }
            None => false,
        };
        // 登记本次按下的宿主：抬起/拖拽必须回到同一作用域（不能靠抬起坐标重新判定）
        self.last_press_host = if scoped { host } else { None };
        events.extend(self.handle_mouse_click_inner(x, y, render));
        if scoped {
            self.end_host_scope();
        }
        // 统一为本次鼠标派生的事件补上指针坐标，回调内可直接锚定弹出菜单（advice §14）。
        for ev in &mut events {
            ev.pointer_pos = Some((x, y));
        }
        events
    }

    fn handle_mouse_click_inner(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        let mut events = Vec::new();

        // 模态协调（入口、**先于**下方 `clear_base_layer_focus_and_hover` 清焦点）：
        // 上一事件回调刚开的浮层此时已置可见，需先捕获 opener（= 开前焦点）再被清焦点覆盖。
        self.sync_modal_frames();

        /// Overlay 操作（延迟执行，避免借用冲突）
        enum OverlayAction {
            Register(OverlayEntry),
            Unregister(u64),
        }

        // 点击时先清除所有组件的焦点和 hover 状态
        // 后续的点击处理会为被点击的组件重新设置焦点
        self.clear_base_layer_focus_and_hover_at(&mut events, None, Some((x, y)));

        // 每次按下先复位所有 List 的待提交点击（独立 + ScrollView 内嵌套），随后本轮命中的
        // List 会在各自按下处理里重新记录 pending。抬起后的 MouseClickEvent 只在本轮 pending
        // 上提交——保证上一次手势（拖动滚动未产生点击）残留的 pending 不会被后续无关轻点误提交。
        self.reset_all_list_pending();

        // 1. 最高优先级：全局通知处理
        // 检查点击是否在通知区域内
        if let Some(notification_id) = self.notification_close_hit_test(x, y) {
            self.remove_notification(notification_id);
            return events;
        }
        // 检查点击是否在通知区域内（非关闭按钮），阻止传播到基础层
        if self.notification_hit_test(x, y) {
            return events;
        }

        // 1. 优先检测 Overlay 层是否被点击（弹框/下拉等覆盖层优先接收事件）
        let overlay_hit = self.overlay_hit_test(x, y);
        // 作用域内：宿主自身的 Overlay 条目对命中判定透明，否则本处恒返回宿主 id →
        // 走 Overlay 分支 → 在下方 `return events` 早退，子件的通用链永远进不去。
        let overlay_hit = match overlay_hit {
            Some(sid) if self.is_scope_host(sid) => None,
            other => other,
        };

        // 检查点击是否在 overlay bounds 内（即使 click_fn 未命中，也不应传播到基础层）
        let click_in_overlay_bounds = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡对点击穿透：bounds 内不拦截（否则悬停后点击气泡覆盖的
            // 下方组件会被吞掉）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // 装饰型 Overlay 同 Tooltip 一样对点击穿透（它没有可交互区域，见模块级
            // `is_decorative_overlay_bounds`；正常情况下其零面积 bounds 也命中不了本判定）
            if is_decorative_overlay_bounds(entry.bounds) {
                return false;
            }
            // 拖拽幽灵层对点击穿透：它只是被拖项的影像，落点组件必须收到这次抬起。
            if is_drag_ghost_overlay(entry.source_id) {
                return false;
            }
            // 拖放指示层（插入线/ghost 候选框）对点击穿透：装饰图形不吞落点组件的点击。
            if is_drop_indicator_overlay(entry.source_id) {
                return false;
            }
            // P2-8 辅助线层对点击穿透。
            if is_guide_lines_overlay(entry.source_id) {
                return false;
            }
            // 作用域内宿主自身条目对 bounds 拦截也透明：Drawer 的 bounds 恒为全窗，
            // 不跳过则 `click_in_overlay_bounds` 必真 → 在下方硬门处无条件早退。
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });

        // 无论是否命中 overlay，都检查是否有需要关闭的 Popup 文本面板（close_on_click_outside）
        let mut popups_to_close: Vec<u64> = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(popup) = w.as_any().downcast_ref::<crate::component::widget::popup::Popup>()
                    && popup.is_visible && popup.close_on_click_outside {
                        let inside = x >= popup.x && x <= popup.x + popup.width
                            && y >= popup.y && y <= popup.y + popup.height;
                        if !inside {
                            popups_to_close.push(*id);
                        }
                    }
        }
        for id in &popups_to_close {
            if let Some(widget) = self.widgets.get(id)
                && let Ok(mut w) = widget.lock()
                    && let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                        popup.hide();
                    }
            self.unregister_overlay(*id);
            self.dirty_widgets.insert(*id);
            // Popup 因点击外部而关闭 → 派发 @close
            events.push(Event::new(EventType::Close, *id));
        }
        if !popups_to_close.is_empty() {
            self.overlay_changed = true;
        }

        // 上下文菜单（ContextMenu）：点击落在所有已展开面板之外 → 关闭整条菜单链并派发 @close。
        // 命中判定用 menu_contains_point 覆盖级联展开的全部子面板并集。
        let mut menus_to_close: Vec<u64> = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(menu) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>()
                    && menu.is_visible && menu.close_on_click_outside
                        && !menu.menu_contains_point(x, y, self.window_width, self.window_height) {
                        menus_to_close.push(*id);
                    }
        }
        for id in &menus_to_close {
            if let Some(widget) = self.widgets.get(id)
                && let Ok(mut w) = widget.lock()
                    && let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                        menu.hide();
                    }
            self.unregister_overlay(*id);
            self.dirty_widgets.insert(*id);
            events.push(Event::new(EventType::Close, *id));
        }
        if !menus_to_close.is_empty() {
            self.overlay_changed = true;
            self.needs_full_render = true;
        }

        if let Some(hit_source_id) = overlay_hit {
            let mut overlay_action: Option<OverlayAction> = None;
            // Overlay 层被点击，交给对应的源组件处理
            if let Some(widget) = self.resolve_overlay_source(hit_source_id)
                && let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        let was_expanded = select.is_expanded;
                        let old_index = select.selected_index;
                        // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                        let so = select.scroll_offset;
                        use crate::operation::clickable::Clickable;
                        select.handle_mouse_click(x, y + so);
                        // 内部件的 id 不在 `widgets` 里，直接塞 dirty_widgets 画不出来（多选切选项
                        // 后主体标签会不刷新），交由辅助方法反查宿主容器代标脏
                        self.mark_select_host_dirty(hit_source_id, &widget);

                        if was_expanded && !select.is_expanded {
                            // Select 收起，注销 Overlay
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            self.select_just_collapsed = true;
                            // 片段/ScrollView 内的 Select 不在顶层 widgets：注销源映射，并请求整帧重绘
                            // ——收起的增量帧只重画顶层脏件，够不到内部件主体，
                            // 否则主体会停在搜索框/旧选中项上（与 DatePicker 收起路径同口径）
                            if !self.widgets.contains_key(&hit_source_id) {
                                self.overlay_inner_sources.remove(&hit_source_id);
                                self.needs_full_render = true;
                            }
                            if select.selected_index != old_index {
                                events.push(Event::new(EventType::Change, hit_source_id).with_value(select.get_selected_value().unwrap_or("")));
                            }
                        }
                        // 多选：选项切换后下拉保持展开，派发 @change 并以新快照重注册 Overlay 刷新高亮
                        if let Some(cv) = select.take_pending_change() {
                            events.push(Event::new(EventType::Change, hit_source_id).with_value(cv));
                            if select.is_expanded {
                                overlay_action = Some(OverlayAction::Register(select.create_overlay_entry(hit_source_id, self.window_width, self.window_height)));
                            }
                        }
                        // Select 仍在展开状态时无需重新注册 overlay
                        // hovered_index 通过 Arc<AtomicI32> 共享，渲染时动态读取
                    }
                    // Dropdown：菜单面板展开时，面板/触发器上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 Dropdown 需加回滚动偏移）
                    if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        let was_expanded = dd.is_expanded;
                        let so = dd.scroll_offset;
                        self.sync_dropdown_viewport(dd);
                        use crate::operation::clickable::Clickable;
                        let consumed = dd.handle_mouse_click(x, y + so);
                        self.dirty_widgets.insert(hit_source_id);

                        if was_expanded && !dd.is_expanded {
                            // Dropdown 收起，注销 Overlay。顶层件走「移除→恢复背景」半增量分支
                            // （本帧已标脏，触发器文本/箭头随脏重画更新，与 Select 收起同口径）；
                            // 内部件不在脏区体系，仍须全量刷新擦除残留面板。
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            if !self.widgets.contains_key(&hit_source_id) {
                                self.overlay_inner_sources.remove(&hit_source_id);
                                self.needs_full_render = true;
                            }
                        }
                        // 派发 @command（菜单项命中时由 handle_mouse_click 写入 pending_command）
                        if let Some(cmd) = dd.take_pending_command() {
                            events.push(Event::new(EventType::Command, hit_source_id).with_value(cmd));
                        }
                        // 派发 @visible-change
                        if let Some(vis) = dd.take_pending_visible_change() {
                            events.push(Event::new(EventType::VisibleChange, hit_source_id)
                                .with_value(if vis { "true" } else { "false" }));
                        }
                        // Dropdown 仍在展开状态：重注册 Overlay 刷新面板（hover 高亮等视觉态变化）
                        if dd.is_expanded {
                            let overlay = dd.create_overlay_entry(hit_source_id);
                            overlay_action = Some(OverlayAction::Register(overlay));
                        }
                        // split 模式主按钮点击：handle_mouse_click 返回 false（不消费），
                        // 此处补派 @click 事件（基础层 Clickable 路径不会到达，需 Overlay 层代发）
                        if !consumed {
                            events.push(Event::new(EventType::Click, hit_source_id));
                        }
                    }
                    // DatePicker：日历面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 DatePicker 需加回滚动偏移）
                    if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                        let so = datepicker.scroll_offset;
                        let action = datepicker.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 DatePicker 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // (render_dirty_widgets_only) 无法重绘其输入框，需全量重绘以刷新选中日期文本
                                self.needs_full_render = true;
                                if let Some(date_str) = datepicker.get_selected_date() {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(date_str));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                                // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                                // 点 × 清除：面板本就是收起态（展开时不给清除入口），无需动 Overlay；
                                // 但内部 DatePicker 不在顶层 widgets，增量渲染刷不掉输入框里的旧日期，
                                // 需全量重绘；@change 必须无条件派发空值（不能沿用 Close 的有值才发）。
                                self.needs_full_render = true;
                                events.push(Event::new(EventType::Change, hit_source_id).with_value(""));
                            }
                            crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                        }
                    }
                    // ColorPicker：调色面板展开时，面板/色块上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 ColorPicker 需加回滚动偏移）
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let so = cp.scroll_offset;
                        let action = cp.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 ColorPicker 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // 无法重绘其色块，需全量重绘以擦除残留面板
                                self.needs_full_render = true;
                                if let Some(hex) = hex {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(hex));
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                } else {
                                    // 拖拽取色/格式切换：共享视觉态已变化，仅需重绘 Overlay 层
                                    self.overlay_dirty = true;
                                }
                            }
                            crate::component::widget::color_picker::CpClickAction::Ignored => {}
                        }
                    }
                    // Cascader：级联面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 Cascader 需加回滚动偏移）
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        let so = ca.scroll_offset;
                        let action = ca.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 内部 Cascader 不在顶层 widgets 中，overlay 移除后的增量渲染
                                // 无法重绘其输入框，需全量重绘以擦除残留面板
                                self.needs_full_render = true;
                                if let Some(path) = path {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(path));
                                }
                            }
                            crate::component::widget::cascader::CascaderClickAction::Keep => {
                                // 列选中/展开变化：共享视觉态已更新，仅需重绘 Overlay 层
                                self.overlay_dirty = true;
                            }
                            crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                        }
                    }
                    // TreeSelect：下拉树面板展开时，面板/输入框上的点击都经 Overlay 命中回到这里。
                    // 屏幕坐标换算为内容坐标（内部 TreeSelect 需加回滚动偏移）
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        let so = ts.scroll_offset;
                        let action = ts.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                                if let Some(e) = entry {
                                    overlay_action = Some(OverlayAction::Register(e));
                                }
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                self.overlay_inner_sources.remove(&hit_source_id);
                                self.needs_full_render = true;
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                                // 勾选/展开变化：共享视觉态已更新，仅需重绘 Overlay 层；
                                // Some(csv)=勾选变化即时派发 @change，None=仅视觉变化
                                if let Some(cv) = csv {
                                    events.push(Event::new(EventType::Change, hit_source_id).with_value(cv));
                                }
                                self.overlay_dirty = true;
                            }
                            crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                        }
                    }
                    // Pagination：每页条数下拉展开时，面板内的点击都经 Overlay 命中回到这里
                    // （选中某条数→切换 page_size + 收起并派发 @sizechange）。面板几何已在屏幕坐标，
                    // 直接用命中点 x,y（内部件滚动偏移已烘进 create_overlay_entry 的定锚，无需再加 so）。
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                        let before = pg.snapshot();
                        pg.handle_overlay_click(x, y);
                        self.dirty_widgets.insert(hit_source_id);
                        overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                        // 内部件不在顶层 widgets：注销源映射并全量重绘以刷新分页条
                        if !self.widgets.contains_key(&hit_source_id) {
                            self.overlay_inner_sources.remove(&hit_source_id);
                        }
                        self.needs_full_render = true;
                        let after = pg.snapshot();
                        if after.page_size != before.page_size {
                            events.push(Event::new(EventType::SizeChange, hit_source_id).with_value(after.page_size as f64));
                        }
                        if after.current != before.current {
                            events.push(Event::new(EventType::Change, hit_source_id).with_value(after.current as f64));
                        }
                    }
                    // MenuBar：下拉展开时，面板/菜单栏上的点击都经 Overlay 命中回到这里
                    // （选中子项、切换到另一顶级菜单、再次点击同项收起）。
                    // 屏幕坐标换算为内容坐标（内部 MenuBar 需加回滚动偏移）
                    if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        let so = menu_bar.scroll_offset;
                        let action = menu_bar.handle_click(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            crate::component::widget::menu_bar::MenuBarClickAction::Expand(entry) => {
                                overlay_action = Some(OverlayAction::Register(entry));
                            }
                            crate::component::widget::menu_bar::MenuBarClickAction::Collapse(handler) => {
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                                self.overlay_inner_sources.remove(&hit_source_id);
                                // 顶层 MenuBar：收起走「移除→恢复背景」半增量分支（上面已标脏，
                                // 菜单栏高亮随脏重画更新）；内部 MenuBar 不在顶层 widgets 中，
                                // 脏区体系触不到其菜单栏，仍须全量刷新擦除残留下拉面板。
                                if !self.widgets.contains_key(&hit_source_id) {
                                    self.needs_full_render = true;
                                }
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, hit_source_id).with_value(h));
                                }
                            }
                            crate::component::widget::menu_bar::MenuBarClickAction::Ignored => {}
                        }
                    }
                    // SpeedDial：FAB 本体即浮层，常驻 Overlay。触发器/子项/面板外的点击都经 Overlay
                    // 命中回到这里。收起态仍须保留仅触发器的 Overlay（绝不 Unregister 本体），故
                    // Expand/Collapse 均重注册一份反映新状态的常驻 Overlay。
                    // 屏幕坐标换算为内容坐标（内部需加回滚动偏移）
                    if let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                        let so = speed_dial.scroll_offset;
                        let action = speed_dial.handle_press(x, y + so, hit_source_id);
                        self.dirty_widgets.insert(hit_source_id);
                        match action {
                            // 按下落在触发器：进入「点击/拖动」待判定态，暂不改 Overlay，
                            // 由 handle_mouse_drag（越过阈值移动）或 handle_mouse_release（纯点击开合）再决定。
                            crate::component::widget::speed_dial::SpeedDialPressAction::StartDrag => {}
                            crate::component::widget::speed_dial::SpeedDialPressAction::Expand(entry) => {
                                // 展开（或点禁用项刷新悬停）：重注册反映展开态的常驻 Overlay
                                overlay_action = Some(OverlayAction::Register(entry));
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::CollapseWith(handler) => {
                                // 收起：is_open 已为 false，重注册退化为仅触发器态（不注销本体）
                                overlay_action = Some(OverlayAction::Register(
                                    speed_dial.create_overlay_entry(hit_source_id),
                                ));
                                self.needs_full_render = true;
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, hit_source_id).with_value(h));
                                }
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::Ignored => {}
                        }
                    }
                    // Dialog handling
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                        && dialog.is_visible {
                            let result = dialog.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(dialog.take_pending_events());
                            if result.is_some() {
                                // Dialog closed
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                // Create event for the dialog result
                                let result_str = match dialog.result {
                                    crate::component::widget::dialog::DialogResult::Confirm => "confirm",
                                    crate::component::widget::dialog::DialogResult::Cancel => "cancel",
                                    crate::component::widget::dialog::DialogResult::Close => "close",
                                    _ => "close",
                                };
                                events.push(Event::new(EventType::Click, hit_source_id).with_value(result_str.to_string()));
                                // 额外派发语义化事件 @confirm / @cancel / @close
                                // Close 的 value 带关闭来源（"x"/"mask"…，见 Dialog::close_event_value）；
                                // Confirm/Cancel 不带串 value（串值可能被「handler 名兜底」误当函数名）。
                                let close_evt = match dialog.result {
                                    crate::component::widget::dialog::DialogResult::Confirm => EventType::Confirm,
                                    crate::component::widget::dialog::DialogResult::Cancel => EventType::Cancel,
                                    _ => EventType::Close,
                                };
                                if dialog.result == crate::component::widget::dialog::DialogResult::Close {
                                    events.push(Event::new(close_evt, hit_source_id).with_value(dialog.close_event_value()));
                                } else {
                                    events.push(Event::new(close_evt, hit_source_id));
                                }
                            } else if dialog.is_dragging || dialog.is_visible {
                                // Still visible, update overlay (position may have changed due to dragging,
                                // or a content child's visual state changed and needs a full panel redraw)
                                let overlay = dialog.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    // Drawer handling
                    if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>()
                        && drawer.is_visible {
                            let result = drawer.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(drawer.take_pending_events());
                            if result.is_some() {
                                // Drawer closed：注销 Overlay 并派发 @click(value="close") + 语义化 @close
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                events.push(Event::new(EventType::Click, hit_source_id).with_value("close".to_string()));
                                events.push(Event::new(EventType::Close, hit_source_id));
                            } else if drawer.is_visible {
                                // 仍显示：抽屉几何与标题永不变，子件像素由 render_fn 现读现画
                                // 只需重绘 Overlay 层，不重注册（旧实现每次 chrome 点击都换一份条目）。
                                self.overlay_dirty = true;
                            }
                        }
                    // FloatLayout handling（非模态悬浮窗：点面板外不关闭，显隐只由 API/绑定驱动）
                    if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                        && fl.is_visible {
                            // 命中面板（含收起球）→ 分发子件事件并置拖拽/缩放/收起态
                            let _hit = fl.handle_mouse_click(x, y, render);
                            // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                            events.extend(fl.take_pending_events());
                            if fl.is_visible {
                                // 仍显示：位置/尺寸/收起态或子件视觉状态可能变化 → 重注册 Overlay 全量重画
                                let overlay = fl.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    // Popup 文本面板处理
                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>()
                        && popup.is_visible {
                            let clicked_inside = popup.handle_mouse_click(x, y);
                            if !popup.is_visible {
                                // Popup closed（handle_mouse_click 内因点击外部而关闭）
                                overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            } else if clicked_inside {
                                // 点击落在 Popup 内部 → 语义「确定」：派发 @confirm，面板保持显示
                                events.push(Event::new(EventType::Confirm, hit_source_id));
                                let overlay = popup.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            } else {
                                // 点击在外部但不自动关闭（close_on_click_outside=false）：仅刷新 Overlay
                                let overlay = popup.create_overlay_entry(hit_source_id, self.window_width, self.window_height);
                                overlay_action = Some(OverlayAction::Register(overlay));
                            }
                        }
                    // 上下文菜单（ContextMenu）处理：叶子命中 → 派发 @select（value=标签、item_index=根层序号）并关闭整个菜单；
                    // 分支/分割线/面板留白 → 保持展开（级联子菜单继续可见）；面板外 → 关闭（不派发）。
                    if let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>()
                        && menu.is_visible {
                            use crate::component::widget::context_menu::MenuClickAction;
                            match menu.menu_click(x, y, self.window_width, self.window_height) {
                                MenuClickAction::Select { label, index, command } => {
                                    let mut ev = Event::new(EventType::Select, hit_source_id)
                                        .with_value(label).with_item_index(index as usize);
                                    // 逐项 @select（烘进 command）走 child_handler 直投，
                                    // 优先于菜单级 @select 路由；无逐项声明则不设，回落菜单级。
                                    if let Some(c) = command {
                                        ev = ev.with_child_handler(c);
                                    }
                                    events.push(ev);
                                    menu.hide();
                                    overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                    // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                                }
                                MenuClickAction::Branch => {
                                    // 命中分支/分割线/留白：保持菜单展开，无需变更 Overlay
                                }
                                MenuClickAction::Close => {
                                    menu.hide();
                                    overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                                    // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                                }
                            }
                        }
                    // FileDialog：模态文件对话框，点击 Overlay 即关闭（取消）
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>()
                        && dlg.is_visible {
                            dlg.set_result_cancel();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Close, hit_source_id));
                        }
                    // MessageBox：模态消息框，点击 Overlay 即关闭（确认）
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>()
                        && dlg.is_visible {
                            dlg.set_result(crate::component::widget::message_dialog::MessageBoxResult::Ok);
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Confirm, hit_source_id));
                        }
                    // ProgressDialog：模态进度框，点击 Overlay 即取消关闭
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>()
                        && dlg.is_visible {
                            dlg.cancel();
                            dlg.hide();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Cancel, hit_source_id));
                        }
                    // AnimalDialog：模态动物选择框，点击 Overlay 即关闭
                    if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>()
                        && dlg.is_visible {
                            dlg.hide();
                            overlay_action = Some(OverlayAction::Unregister(hit_source_id));
                            // 注销 Overlay 置 overlay_removed → 半增量分支恢复背景擦残留，无需强制全量
                            events.push(Event::new(EventType::Close, hit_source_id));
                        }
                }
            // 延迟执行 Overlay 操作
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => {
                    self.unregister_overlay(id);
                    // 宿主关闭即连带注销其子件展开的下拉（内层件已随面板失去意义）
                    self.purge_host_child_overlays(id);
                }
                None => {}
            }
            return events;
        }

        // 2. 检查是否有展开的 Select（含内部），点击非 Overlay 区域时收起
        let expanded_select = self.find_expanded_select();

        if let Some((select_id, widget)) = expanded_select {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    let was_expanded = select.is_expanded;
                    let old_index = select.selected_index;
                    // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                    let so = select.scroll_offset;
                    use crate::operation::clickable::Clickable;
                    select.handle_mouse_click(x, y + so);
                    // 内部件的 id 不在 `widgets` 里，直接塞 dirty_widgets 画不出来，
                    // 交由辅助方法反查宿主容器代标脏
                    self.mark_select_host_dirty(select_id, &widget);

                    if was_expanded && !select.is_expanded {
                        overlay_action = Some(OverlayAction::Unregister(select_id));
                        self.select_just_collapsed = true;
                        // 片段/ScrollView 内的 Select 不在顶层 widgets：注销源映射，并请求整帧重绘
                        // ——收起的增量帧只重画顶层脏件，够不到内部件主体，
                        // 否则主体会停在搜索框/旧选中项上（与 DatePicker 收起路径同口径）
                        if !self.widgets.contains_key(&select_id) {
                            self.overlay_inner_sources.remove(&select_id);
                            self.needs_full_render = true;
                        }
                        if select.selected_index != old_index {
                            events.push(Event::new(EventType::Change, select_id).with_value(select.get_selected_value().unwrap_or("")));
                        }
                    }
                    // 多选：选项切换（此路径通常不发生，防御性处理）
                    if let Some(cv) = select.take_pending_change() {
                        events.push(Event::new(EventType::Change, select_id).with_value(cv));
                        if select.is_expanded {
                            overlay_action = Some(OverlayAction::Register(select.create_overlay_entry(select_id, self.window_width, self.window_height)));
                        }
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            // Select 的点击操作已处理完毕
            return events;
        }

        // 2.4 检查是否有展开的 Dropdown（含内部），点击非 Overlay 区域时收起菜单面板
        let expanded_dd = self.find_expanded_dropdown();
        if let Some((dd_id, widget)) = expanded_dd {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                    let was_expanded = dd.is_expanded;
                    let so = dd.scroll_offset;
                    self.sync_dropdown_viewport(dd);
                    use crate::operation::clickable::Clickable;
                    dd.handle_mouse_click(x, y + so);
                    self.dirty_widgets.insert(dd_id);

                    if was_expanded && !dd.is_expanded {
                        overlay_action = Some(OverlayAction::Unregister(dd_id));
                        if !self.widgets.contains_key(&dd_id) {
                            self.overlay_inner_sources.remove(&dd_id);
                        }
                        self.needs_full_render = true;
                    }
                    // 派发 @command
                    if let Some(cmd) = dd.take_pending_command() {
                        events.push(Event::new(EventType::Command, dd_id).with_value(cmd));
                    }
                    // 派发 @visible-change
                    if let Some(vis) = dd.take_pending_visible_change() {
                        events.push(Event::new(EventType::VisibleChange, dd_id)
                            .with_value(if vis { "true" } else { "false" }));
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.5 检查是否有展开的 DatePicker（含内部），点击非 Overlay 区域时收起日历面板
        let expanded_dp = self.find_expanded_date_picker();
        if let Some((dp_id, widget)) = expanded_dp {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    // 屏幕坐标换算为内容坐标（内部 DatePicker 需加回滚动偏移）
                    let so = datepicker.scroll_offset;
                    let action = datepicker.handle_click(x, y + so, dp_id);
                    self.dirty_widgets.insert(dp_id);
                    match action {
                        crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                            overlay_action = Some(OverlayAction::Unregister(dp_id));
                            // 注销内部源组件映射（与 Select 收起路径一致）
                            self.overlay_inner_sources.remove(&dp_id);
                            // 内部 DatePicker 需全量重绘以刷新输入框（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(date_str) = datepicker.get_selected_date() {
                                events.push(Event::new(EventType::Change, dp_id).with_value(date_str));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                            // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                            // 点 × 清除：不动 Overlay（面板本就收起），全量重绘输入框并派发空值 @change
                            self.needs_full_render = true;
                            events.push(Event::new(EventType::Change, dp_id).with_value(""));
                        }
                        crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.55 检查是否有展开的 ColorPicker（含内部），点击非 Overlay 区域时收起调色面板
        let open_cp = self.find_open_color_picker();
        if let Some((cp_id, widget)) = open_cp {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    // 屏幕坐标换算为内容坐标（内部 ColorPicker 需加回滚动偏移）
                    let so = cp.scroll_offset;
                    let action = cp.handle_click(x, y + so, cp_id);
                    self.dirty_widgets.insert(cp_id);
                    match action {
                        crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                            overlay_action = Some(OverlayAction::Unregister(cp_id));
                            // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                            self.overlay_inner_sources.remove(&cp_id);
                            // 内部 ColorPicker 需全量重绘以刷新色块（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(hex) = hex {
                                events.push(Event::new(EventType::Change, cp_id).with_value(hex));
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            } else {
                                self.overlay_dirty = true;
                            }
                        }
                        crate::component::widget::color_picker::CpClickAction::Ignored => {}
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.56 检查是否有展开的 Cascader（含内部），点击非 Overlay 区域时收起级联面板
        let open_ca = self.find_open_cascader();
        if let Some((ca_id, widget)) = open_ca {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    // 屏幕坐标换算为内容坐标（内部 Cascader 需加回滚动偏移）
                    let so = ca.scroll_offset;
                    let action = ca.handle_click(x, y + so, ca_id);
                    self.dirty_widgets.insert(ca_id);
                    match action {
                        crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                            overlay_action = Some(OverlayAction::Unregister(ca_id));
                            // 注销内部源组件映射（与 Select/DatePicker 收起路径一致）
                            self.overlay_inner_sources.remove(&ca_id);
                            // 内部 Cascader 需全量重绘以刷新输入框（见 Overlay 命中路径同处说明）
                            self.needs_full_render = true;
                            if let Some(path) = path {
                                events.push(Event::new(EventType::Change, ca_id).with_value(path));
                            }
                        }
                        crate::component::widget::cascader::CascaderClickAction::Keep => {
                            self.overlay_dirty = true;
                        }
                        crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.68 检查是否有展开的 TreeSelect（含内部），点击非 Overlay 区域时收起下拉树面板
        let open_ts = self.find_open_tree_select();
        if let Some((ts_id, widget)) = open_ts {
            let mut overlay_action: Option<OverlayAction> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    // 屏幕坐标换算为内容坐标（内部 TreeSelect 需加回滚动偏移）
                    let so = ts.scroll_offset;
                    let action = ts.handle_click(x, y + so, ts_id);
                    self.dirty_widgets.insert(ts_id);
                    match action {
                        crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                            if let Some(e) = entry {
                                overlay_action = Some(OverlayAction::Register(e));
                            }
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                            overlay_action = Some(OverlayAction::Unregister(ts_id));
                            self.overlay_inner_sources.remove(&ts_id);
                            self.needs_full_render = true;
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                            if let Some(cv) = csv {
                                events.push(Event::new(EventType::Change, ts_id).with_value(cv));
                            }
                            self.overlay_dirty = true;
                        }
                        crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                    }
                }
            match overlay_action {
                Some(OverlayAction::Register(entry)) => self.register_overlay(entry),
                Some(OverlayAction::Unregister(id)) => self.unregister_overlay(id),
                None => {}
            }
            return events;
        }

        // 2.69 检查是否有展开的 Pagination 每页条数下拉（含内部），点击面板外时收起
        let expanded_pg = self.find_expanded_pagination();
        if let Some((pg_id, widget)) = expanded_pg {
            if let Ok(mut w) = widget.lock()
                && let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                    pg.collapse_size_dropdown();
                    self.unregister_overlay(pg_id);
                    if !self.widgets.contains_key(&pg_id) {
                        self.overlay_inner_sources.remove(&pg_id);
                    }
                    self.dirty_widgets.insert(pg_id);
                    self.needs_full_render = true;
                }
            return events;
        }

        // 2.7 检查是否有展开的 MenuBar（含内部），点击非 Overlay 区域时收起下拉面板
        let expanded_mb = self.find_expanded_menu_bar();
        if let Some((mb_id, widget)) = expanded_mb {
            if let Ok(mut w) = widget.lock()
                && let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    // 点击落在面板/菜单栏之外 → 收起下拉
                    menu_bar.close_menu();
                    self.dirty_widgets.insert(mb_id);
                    self.unregister_overlay(mb_id);
                    self.overlay_inner_sources.remove(&mb_id);
                    self.needs_full_render = true;
                }
            return events;
        }

        // 2.8 检查是否有展开的 SpeedDial（含内部），点击非 Overlay 区域时收起子菜单
        let expanded_sd = self.find_expanded_speed_dial();
        if let Some((sd_id, widget)) = expanded_sd {
            if let Ok(mut w) = widget.lock()
                && let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    // 点击落在子菜单/触发器之外 → 收起子菜单（非模态，点外收起）。
                    // FAB 本体即常驻浮层，close() 后重注册为仅触发器态，绝不注销本体。
                    speed_dial.close();
                    self.dirty_widgets.insert(sd_id);
                    let entry = speed_dial.create_overlay_entry(sd_id);
                    self.register_overlay(entry);
                    self.needs_full_render = true;
                }
            return events;
        }

        // 点击在 overlay bounds 内但 click_fn 未命中，不传播到基础层
        if click_in_overlay_bounds {
            return events;
        }

        // 2.6 Mask 遮罩层：命中可见遮罩时拦截点击（不传播到其下方组件），
        //     派发 @click；若设置了 close-on-click，则隐藏遮罩并派发 @close。
        {
            let mut hit_mask: Option<u64> = None;
            for (id, widget) in &self.widgets {
                if let Ok(w) = widget.lock()
                    && let Some(mask) = w.as_any().downcast_ref::<crate::component::widget::mask::Mask>()
                        && mask.visible
                            && x >= mask.x && x <= mask.x + mask.width
                            && y >= mask.y && y <= mask.y + mask.height {
                            hit_mask = Some(*id);
                            break;
                        }
            }
            if let Some(mid) = hit_mask
                && let Some(widget) = self.widgets.get(&mid) {
                    let mut dismissed = false;
                    if let Ok(mut w) = widget.lock()
                        && let Some(mask) = w.as_any_mut().downcast_mut::<crate::component::widget::mask::Mask>()
                            && mask.close_on_click {
                                mask.visible = false;
                                dismissed = true;
                            }
                    self.dirty_widgets.insert(mid);
                    self.needs_full_render = true;
                    events.push(Event::new(EventType::Click, mid));
                    if dismissed {
                        events.push(Event::new(EventType::Close, mid));
                    }
                    return events;
                }
        }

        // 3. 普通组件点击处理
        let mut overlay_actions: Vec<OverlayAction> = Vec::new();
        // ScrollView 内部 Select 冒泡的 Overlay 请求（循环内只收集，循环后统一应用，
        // 因为循环持有 self.widgets 的不可变借用，不能在其中调用 self.register_overlay）
        let mut scroll_inner_regs: Vec<(u64, Option<WidgetPtr>, OverlayEntry)> = Vec::new();
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // 失焦前置提交：任意按下都先提交仍在编辑中的表格单元格（无论点击落在何处），
        // 并发出 @change。顶层 Table 直接提交；嵌套在 ScrollView/TabControl 内的表格
        // 经容器冒泡提交。原 Table 分支仅在点击落进表格内时提交，导致点击别处不提交——此处补齐。
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing() {
                        table.commit_edit();
                        if let Some((row, field, value)) = table.take_last_committed() {
                            events.push(Event::new(EventType::Change, *id)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, row, field, value) in scroll.commit_inner_table_edits(x, y) {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    for (tid, row, field, value) in tab.commit_inner_table_edits(x, y) {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                }
            }
        }
        // 常驻导航互斥选组待处理项：(组名, 被点按钮 id)。基座循环内持有当前 widget 锁，
        // 跨件写 is_active 会死锁，故只记录、循环后统一应用。
        let mut pending_active_radio: Option<(String, u64)> = None;
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let clicked = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                if clicked {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_disabled {
                            // disabled 时不响应点击
                        } else if let Some(dir) = input.step_button_dir(x, y) {
                            // InputNumber：命中步进按钮则增减并冒泡 @input/@change（不抢占文本焦点）
                            let before = input.text.clone();
                            input.apply_step(dir);
                            self.dirty_widgets.insert(*id);
                            if input.text != before {
                                let v = input.text.clone();
                                events.push(Event::new(EventType::Input, *id).with_value(v.clone()));
                                events.push(Event::new(EventType::Change, *id).with_value(v));
                            }
                        } else if input.is_clear_button_clicked(x, y) {
                            input.clear_text();
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Clear, *id));
                        } else if input.is_password_toggle_clicked(x, y) {
                            input.toggle_password_visible();
                            self.dirty_widgets.insert(*id);
                        } else {
                            let was_focused = input.is_focused;
                            input.set_focused(true);
                            // 残余：与 TextArea/RichEditor 同法——已声明为可拖拽源且按下落在
                            // 已有非空选区内时让位给 DnD 总线（保留选区供拖动搬运），
                            // 不启动原生「按下拖动扩展选区」，也不动光标。
                            let dnd_take = self.draggable_ids.contains(id) && input.press_starts_text_drag(x, y);
                            if !dnd_take {
                                input.set_cursor_from_click(x, render);
                                input.start_drag_selection(render);
                                input.clear_selection();
                            }
                            self.dirty_widgets.insert(*id);

                            if !was_focused {
                                events.push(Event::new(EventType::Focus, *id));
                            }
                            // Input 主体每次鼠标按下都派发 @click；@focus 仍只负责“首次获焦”。
                            // 二者语义分离后，已聚焦输入框也能在再次点击时打开候选面板（如登录页历史账号）。
                            // 步进、清除、密码显隐等专用子区域走上方分支，不重复派发主体 @click。
                            events.push(Event::new(EventType::Click, *id));
                        }
                    } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        let was_focused = textarea.is_focused;
                        textarea.set_focused(true);
                        if textarea.resize_grip_hit(x, y) {
                            textarea.begin_resize(x, y);
                            self.dragging_widget_id = Some(*id);
                        } else if textarea.scrollbar_thumb_hit(x, y, render) {
                            textarea.begin_scrollbar_drag(y, render);
                            self.dragging_widget_id = Some(*id);
                        } else {
                            // 本 TextArea 已声明为可拖拽源且按下落在已有非空选区内时，让位给 DnD
                            // 总线（保留选区供拖动搬运），不启动原生「按下拖动扩展选区」，否则两套拖动互相打架。
                            let dnd_take = self.draggable_ids.contains(id) && textarea.press_starts_text_drag(x, y);
                            if !dnd_take {
                                textarea.start_drag_selection(x, y, render);
                                self.dragging_widget_id = Some(*id);
                            }
                        }
                        self.dirty_widgets.insert(*id);
                        if !was_focused {
                            events.push(Event::new(EventType::Focus, *id));
                        }
                    } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                        // 颜色选择面板优先：命中色块→应用并关闭；面板内空白→吞掉；面板外→关闭后继续常规处理
                        let mut consumed = false;
                        // 下拉菜单优先：命中项→应用并关闭；菜单内空白→吞掉；工具栏按钮→留给 toggle_menu；其余→关闭后继续常规处理
                        if rich.menu_open() {
                            if let Some(choice) = rich.menu_item_at(x, y) {
                                rich.apply_menu_choice(choice);
                                consumed = true;
                            } else if rich.menu_contains(x, y) {
                                consumed = true;
                            } else if rich.toolbar_hit(x, y).is_none() {
                                rich.close_menu();
                            }
                            self.dirty_widgets.insert(*id);
                        }
                        if !consumed && rich.picker_open() {
                            if let Some(cell) = rich.picker_swatch_at(x, y) {
                                rich.apply_picker_color(cell);
                                consumed = true;
                            } else if rich.picker_contains(x, y) {
                                consumed = true;
                            } else {
                                rich.close_color_picker();
                            }
                            self.dirty_widgets.insert(*id);
                        }
                        if !consumed {
                            // 工具栏命中优先：图片按钮派发 @image（值=pub_name，交 View 打开原生选择器），其余就地应用样式
                            if let Some(idx) = rich.toolbar_hit(x, y) {
                                if idx == crate::component::widget::rich_text::TB_IMAGE {
                                    events.push(Event::new(EventType::Image, *id).with_value(rich.pub_name.clone()));
                                } else {
                                    rich.apply_toolbar(idx);
                                }
                                self.dirty_widgets.insert(*id);
                            } else if let Some((ta, bound)) = rich.table_col_border_at(x, y, render) {
                                // §84 列宽拖拽：先于单元格命中，按住竖线 ±4px 起拖。
                                rich.begin_col_drag(ta, bound);
                                self.dragging_widget_id = Some(*id);
                                self.dirty_widgets.insert(*id);
                            } else if let Some((anchor, r, c)) = rich.table_cell_at(x, y, render) {
                                // 命中表格单元格：进入单元格编辑态，清除文档选区
                                let was_focused = rich.is_focused;
                                rich.set_focused(true);
                                rich.table_focus = Some((anchor, r, c));
                                rich.clear_selection();
                                self.dirty_widgets.insert(*id);
                                if !was_focused {
                                    events.push(Event::new(EventType::Focus, *id));
                                }
                            } else {
                                rich.table_focus = None;
                                let was_focused = rich.is_focused;
                                rich.set_focused(true);
                                if rich.scrollbar_thumb_hit(x, y, render) {
                                    rich.begin_scrollbar_drag(y, render);
                                    self.dragging_widget_id = Some(*id);
                                } else {
                                    // 已声明为可拖拽源且按下落在已有非空选区内时让位给 DnD 总线
                                    // （保留选区供拖动搬运），不启动原生「按下拖动扩展选区」，与 TextArea 同法。
                                    let dnd_take = self.draggable_ids.contains(id) && rich.press_starts_text_drag(x, y);
                                    if !dnd_take {
                                        rich.start_drag_selection(x, y, render);
                                        self.dragging_widget_id = Some(*id);
                                    }
                                }
                                self.dirty_widgets.insert(*id);
                                if !was_focused {
                                    events.push(Event::new(EventType::Focus, *id));
                                }
                            }
                        }
                    } else if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        // Code：非只读时点击聚焦并定位光标；只读则仅滚动、不抢占编辑焦点。
                        // 滚动条滑块优先：不论只读态都起拖滑块（后续移动经拖拽链续传）。
                        if code.scrollbar_thumb_hit(x, y) {
                            code.begin_scrollbar_drag(y);
                            self.dragging_widget_id = Some(*id);
                            self.dirty_widgets.insert(*id);
                        } else if let Some(line1) = code.toggle_breakpoint_at_cached(x, y) {
                            // 行号槽点击：切换断点并派发 @breakpoint（不移动光标、不抢占编辑焦点）。
                            events.push(Event::new(EventType::BreakpointToggle, *id)
                                .with_value(line1.to_string()));
                            self.dirty_widgets.insert(*id);
                        } else {
                            let was_focused = code.is_focused;
                            if !code.readonly {
                                code.set_focused(true);
                                // 残余：与 TextArea/Input/RichEditor 同法——已声明为可拖拽源且按下
                                // 落在已有非空选区内时让位给 DnD 总线（保留选区供拖动搬运），
                                // 不启动原生「按下拖动扩展选区」，也不动光标。
                                let dnd_take = self.draggable_ids.contains(id) && code.press_starts_text_drag(x, y);
                                if !dnd_take {
                                    code.start_drag_selection(x, y, render);
                                    self.dragging_widget_id = Some(*id);
                                    // 点击定位后回报光标落点，供状态栏实时刷新行列。
                                    events.push(Event::new(EventType::CursorChange, *id)
                                        .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                                }
                            }
                            self.dirty_widgets.insert(*id);
                            if !was_focused && !code.readonly {
                                events.push(Event::new(EventType::Focus, *id));
                            }
                        }
                    } else if w.as_clickable().is_some() {
                        if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                            btn.is_pressed = true;
                            // 点击锁定（clicked）：翻转选中态，再次点击取消；仅当按钮配置了
                            // clicked 样式时视觉上有变化（未配置则渲染回退，等同于无副作用）。
                            btn.toggle_clicked();
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                            // 常驻导航互斥选组：命中带 `active-group` 的按钮时，记录待处理的
                            // 组名与被点 id；循环内持有当前 widget 锁，不能跨件写入，改在循环后统一应用。
                            if let Some(g) = btn.active_group.clone() {
                                pending_active_radio = Some((g, *id));
                            }
                        }
                        // Upload（顶层）：点击上传区域自包含调起原生图片选择器并载入缩略图，标脏重绘。
                        if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>() {
                            use crate::operation::clickable::Clickable;
                            if upload.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                            }
                        }
                        if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>()
                            && link.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Click, *id));
                            }
                        if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                            use crate::operation::clickable::Clickable;
                            slider.handle_mouse_click(x, y);
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Change, *id).with_value(slider.event_value()));
                        }
                        if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                            use crate::operation::clickable::Clickable;
                            // S3：按下仅起始拖拽、不再发 @change（改由拖拽发 @input、抬起发 @change）。
                            // S1：未命中分隔条 → 下钻面板子件分发交互。
                            splitter.viewport_width = self.window_width;
                            splitter.viewport_height = self.window_height;
                            let bar_hit = splitter.handle_mouse_click(x, y);
                            if bar_hit {
                                self.dirty_widgets.insert(*id);
                                self.dragging_widget_id = Some(*id);
                                // 按下仅使该条进入拖动高亮：登记条带为局部脏区，避免整帧重绘。
                                if let Some(bar) = splitter.dragging_bar.or(splitter.hovered_bar) {
                                    Self::push_dirty_region(&self.dirty_region_hints, *id, splitter.bar_hit_region(bar));
                                }
                            } else if splitter.hit_content_child(x, y, render) {
                                self.dirty_widgets.insert(*id);
                                // 点击只改命中子件的聚焦/光标/按下态：登记子件盒为局部脏区，
                                // 不再把单次点击放大成整帧 clear + 全屏 swizzle。
                                if let Some((_, child)) = splitter.hit_content_child_widget(x, y)
                                    && let Ok(cw) = child.lock() {
                                        let (cx, cy) = cw.get_position();
                                        let (cww, cwh) = cw.get_size();
                                        Self::push_dirty_region(&self.dirty_region_hints, *id, (cx, cy, cww, cwh));
                                    }
                                // 下钻子件（如只读运行日志 TextArea）起拖后登记本容器为拖拽目标，
                                // 后续移动才能经快速路径 handle_content_drag 续选。
                                if splitter.has_active_content_drag() {
                                    self.dragging_widget_id = Some(*id);
                                }
                            }
                            // ③：条上折叠按钮的几何变化需即时 `@change`（不拖拽、无抬起定值）；
                            // Splitter 不自持 component.id，故由知道 id 的本注册表以顶层 id 发出
                            //（嵌套/页内的折叠已由父宿主转成带子件 id 的 pending_events）。
                            if let Some(frac) = splitter.take_collapse_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(frac));
                            }
                            events.extend(splitter.take_pending_events());
                            // advice #44：回收面板内 Select 冒泡的 Overlay 请求（与 ScrollView/Tab 同款延迟应用），
                            // 并登记 overlay_inner_sources 以便后续 Overlay 点击/键盘能解析到真实 Select 指针
                            for req in splitter.take_pending_overlay() {
                                match req {
                                    crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                        let sid = entry.source_id;
                                        let inner = splitter.find_widget_by_id(sid);
                                        scroll_inner_regs.push((sid, inner, entry));
                                    }
                                    crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                        scroll_inner_unregs.push(sid);
                                    }
                                }
                            }
                        }
                        if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                            if let Some((cy, cm, cd)) = calendar.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                let date_str = format!("{}-{}-{}", cy, cm, cd);
                                events.push(Event::new(EventType::Change, *id).with_value(date_str));
                            } else {
                                self.dirty_widgets.insert(*id);
                            }
                            // 点头部 × 清除：handle_click 返回 None（不是选中），需另走 pending 通道
                            // 冒泡一次空值 @change，否则界面清空了而绑定/业务侧毫无察觉
                            if let Some(cv) = calendar.take_pending_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(cv));
                            }
                        }
                        if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>()
                            && carousel.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Change, *id).with_value(carousel.current_index as f64));
                            }
                        // Pagination（顶层）：卡片/跳转框均自绘命中，状态 diff 后派发
                        // @change（页码）/@sizechange（每页条数）；命中区变化需全量重绘擦除旧高亮。
                        // 每页条数为下拉模式时，点击触发按钮切换展开：展开→注册 Overlay，收起→注销。
                        if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>() {
                            use crate::operation::clickable::Clickable;
                            let before = pg.snapshot();
                            let was_expanded = pg.size_expanded;
                            if pg.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                                if pg.size_dropdown {
                                    if pg.size_expanded && !was_expanded {
                                        // 以窗口尺寸为视口定锚：面板贴底时自动上翻，不再整块掉出客户区
                                        overlay_actions.push(OverlayAction::Register(pg.create_overlay_entry(*id, self.window_width, self.window_height)));
                                    } else if !pg.size_expanded && was_expanded {
                                        overlay_actions.push(OverlayAction::Unregister(*id));
                                    }
                                }
                                let after = pg.snapshot();
                                if after.page_size != before.page_size {
                                    events.push(Event::new(EventType::SizeChange, *id).with_value(after.page_size as f64));
                                }
                                if after.current != before.current {
                                    events.push(Event::new(EventType::Change, *id).with_value(after.current as f64));
                                }
                            }
                        }
                        // DatePicker：点击输入框弹出/收起日历面板（Overlay），
                        // 选中日期后收起并派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                            let action = datepicker.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::date_picker::DatePickerClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Close(_) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    if let Some(date_str) = datepicker.get_selected_date() {
                                        events.push(Event::new(EventType::Change, *id).with_value(date_str));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::KeepExpanded(entry) => {
                                    // 切换浏览月份：以新快照重注册 Overlay，使面板刷新到新月
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Clear => {
                                    // 点 × 清除：顶层 DatePicker 输入框本身在脏集合里会被增量重绘，
                                    // 无需全量；@change 无条件派发空值
                                    events.push(Event::new(EventType::Change, *id).with_value(""));
                                }
                                crate::component::widget::date_picker::DatePickerClickAction::Ignored => {}
                            }
                        }
                        // ColorPicker：点击色块弹出/收起调色面板（Overlay），
                        // 收起时若有变化则派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                            let action = cp.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::color_picker::CpClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Close(hex) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                    if let Some(hex) = hex {
                                        events.push(Event::new(EventType::Change, *id).with_value(hex));
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Keep(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    } else {
                                        self.overlay_dirty = true;
                                    }
                                }
                                crate::component::widget::color_picker::CpClickAction::Ignored => {}
                            }
                        }
                        // Cascader：点击输入框弹出/收起级联面板（Overlay），
                        // 选中叶子时派发 @change（面板内交互在 Overlay 命中路径处理）
                        if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                            let action = ca.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::cascader::CascaderClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::cascader::CascaderClickAction::Close(path) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                    if let Some(path) = path {
                                        events.push(Event::new(EventType::Change, *id).with_value(path));
                                    }
                                }
                                crate::component::widget::cascader::CascaderClickAction::Keep => {
                                    self.overlay_dirty = true;
                                }
                                crate::component::widget::cascader::CascaderClickAction::Ignored => {}
                            }
                        }
                        // TreeSelect：点击输入框弹出/收起下拉树面板（Overlay），
                        // 面板内交互在 Overlay 命中路径处理
                        if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                            let action = ts.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::tree_select::TreeSelectClickAction::Open(entry) => {
                                    if let Some(e) = entry {
                                        overlay_actions.push(OverlayAction::Register(e));
                                    }
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Close => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    self.needs_full_render = true;
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Change(csv) => {
                                    if let Some(cv) = csv {
                                        events.push(Event::new(EventType::Change, *id).with_value(cv));
                                    }
                                    self.overlay_dirty = true;
                                }
                                crate::component::widget::tree_select::TreeSelectClickAction::Ignored => {}
                            }
                        }
                        // MenuBar（顶层，非 ScrollView 内）：首次点击顶级菜单 → 展开下拉 Overlay 并注册。
                        // 之后面板内选中/切换走 Overlay 命中路径（见上），点击外部收起走 2.7 分支。
                        if let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                            let action = menu_bar.handle_click(x, y, *id);
                            self.dirty_widgets.insert(*id);
                            match action {
                                crate::component::widget::menu_bar::MenuBarClickAction::Expand(entry) => {
                                    overlay_actions.push(OverlayAction::Register(entry));
                                }
                                crate::component::widget::menu_bar::MenuBarClickAction::Collapse(handler) => {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    // 顶层件：收起走「移除→恢复背景」半增量分支（本帧已标脏，
                                    // 菜单栏高亮/箭头随脏重画更新，无需整树重建）
                                    if let Some(h) = handler {
                                        events.push(Event::new(EventType::Click, *id).with_value(h));
                                    }
                                }
                                crate::component::widget::menu_bar::MenuBarClickAction::Ignored => {}
                            }
                        }
                        // SpeedDial：FAB 本体即常驻浮层，点击一律经 Overlay 命中路径处理（见上），
                        // 基础层不再消费 SpeedDial 点击。
                        if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>()
                            && let Some(idx) = collapse.handle_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                // @click：点击面板标题的语义回调（携带被点击面板索引），DSL 侧以 @click="handler" 注册
                                events.push(Event::new(EventType::Click, *id).with_value(idx as f64));
                                // @change：展开/收起状态发生变化
                                events.push(Event::new(EventType::Change, *id).with_value(idx as f64));
                            }
                        if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>()
                            && !checkbox.is_disabled {
                                let old_checked = checkbox.checked;
                                checkbox.toggle();
                                let new_checked = checkbox.checked;
                                self.dirty_widgets.insert(*id);
                                if old_checked != new_checked {
                                    events.push(Event::new(EventType::Change, *id).with_value(new_checked));
                                }
                            }
                        if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                            let old_checked = switch.checked;
                            switch.toggle();
                            let new_checked = switch.checked;
                            self.dirty_widgets.insert(*id);
                            if old_checked != new_checked {
                                // 外部标签绘于胶囊 bounds 之外，增量重绘只刷新 Switch 自身区域、
                                // 无法清除上一状态留在两侧的旧标签像素（残影）。带标签时切换强制
                                // 一次全量渲染（clear + 父背景 + 重绘），杜绝旧标签残留。
                                if switch.has_external_label() {
                                    self.needs_full_render = true;
                                }
                                events.push(Event::new(EventType::Change, *id).with_value(new_checked));
                            }
                        }
                        if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                            use crate::operation::clickable::Clickable;
                            let was_expanded = select.is_expanded;
                            let old_index = select.selected_index;
                            select.handle_mouse_click(x, y);
                            self.dirty_widgets.insert(*id);
                            if was_expanded && !select.is_expanded {
                                // Select 收起，注销 Overlay
                                overlay_actions.push(OverlayAction::Unregister(*id));
                                self.select_just_collapsed = true;
                                if select.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(select.get_selected_value().unwrap_or("")));
                                }
                            } else if !was_expanded && select.is_expanded {
                                // Select 展开，注册 Overlay（传视口：贴底时自动上翻）
                                let overlay = select.create_overlay_entry(*id, self.window_width, self.window_height);
                                overlay_actions.push(OverlayAction::Register(overlay));
                            }
                            // 多选：选项切换后保持展开，派发 @change 并重注册 Overlay 刷新高亮
                            if let Some(cv) = select.take_pending_change() {
                                events.push(Event::new(EventType::Change, *id).with_value(cv));
                                if select.is_expanded {
                                    let overlay = select.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        }
                        // Dropdown：点击触发器展开/收起菜单面板
                        if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                            use crate::operation::clickable::Clickable;
                            let was_expanded = dd.is_expanded;
                            self.sync_dropdown_viewport(dd);
                            let consumed = dd.handle_mouse_click(x, y);
                            // split 主按钮（收起态）点击需补派 @click。`handle_mouse_click`
                            // 在主按钮区刻意返回 false（不消费、本意靠冒泡派发），但本臂只看返回值
                            // 决定展开/收起与冒泡事件 ⇒ 不补派即静默无回调（口径同 Overlay 展开态臂
                            // 的 `if !consumed { push(Click) }`；展开态已由 Overlay 臂代发，故限收起态）。
                            let split_main_clicked = !consumed && !was_expanded && dd.split_main_hit(x, y);
                            self.dirty_widgets.insert(*id);
                            if was_expanded && !dd.is_expanded {
                                // Dropdown 收起，注销 Overlay。顶层件走「移除→恢复背景」
                                // 半增量分支（与 Select 收起同口径）：面板区域由快照恢复、
                                // 触发器箭头/高亮由本帧脏重画更新，无需整树重建。
                                overlay_actions.push(OverlayAction::Unregister(*id));
                            } else if !was_expanded && dd.is_expanded {
                                // Dropdown 展开，注册 Overlay
                                let overlay = dd.create_overlay_entry(*id);
                                overlay_actions.push(OverlayAction::Register(overlay));
                            }
                            // 派发 @command
                            if let Some(cmd) = dd.take_pending_command() {
                                events.push(Event::new(EventType::Command, *id).with_value(cmd));
                            }
                            // 派发 @visible-change
                            if let Some(vis) = dd.take_pending_visible_change() {
                                events.push(Event::new(EventType::VisibleChange, *id)
                                    .with_value(if vis { "true" } else { "false" }));
                            }
                            // 补派 split 主按钮的 @click（判据已在上面算好，与 Dropdown 内部
                            // 分支同源；无 value，与 Overlay 臂代发的 Click 形状一致）
                            if split_main_clicked {
                                events.push(Event::new(EventType::Click, *id));
                            }
                        }
                        if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                            let old_index = radio.selected_index;
                            use crate::operation::clickable::Clickable;
                            if radio.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                if radio.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(radio.get_selected_value().unwrap_or("")));
                                }
                            }
                        }
                        if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                            // 按下仅记录命中项为待提交（不即时选中/派发）；选中 + @click 延迟到
                            // 抬起后的 MouseClickEvent 经 commit_pending_list_clicks 提交——触屏
                            // 「按下拖动滚动」不产生 MouseClickEvent，故滚动不再误触条目点击。
                            list.handle_mouse_pressed(x, y);
                        }
                        // GridView 与 List 同一条「按下记账、抬起提交」的泵，
                        // 差别只在命中把二维坐标折成单元号（见 `GridView::cell_index_at`）。
                        if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                            grid.handle_mouse_pressed(x, y);
                        }
                        if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                            if let Some(click_info) = tree.handle_mouse_pressed(x, y) {
                                let data_str = click_info.key.clone();
                                let cloned_any = tree.get_selected_cloned_any();
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_item(click_info.row_index, data_str.clone());
                                if let Some(any) = cloned_any {
                                    event = event.with_item_any(any);
                                }
                                events.push(event);

                                if let Some(ref handler) = click_info.child_handler {
                                    let cloned_any2 = tree.get_selected_cloned_any();
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_item(click_info.row_index, data_str)
                                        .with_value(handler.clone())
                                        .with_child_handler(handler.clone());
                                    if let Some(any) = cloned_any2 {
                                        child_event = child_event.with_item_any(any);
                                    }
                                    events.push(child_event);
                                }
                            }
                            // Tree 展开/收起会改变可见行数，需要全量渲染避免覆盖兄弟节点
                            self.dirty_widgets.insert(*id);
                            self.needs_full_render = true;
                        }
                        if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                            // 点击时如果正在编辑，先提交编辑
                            if table.is_editing() {
                                table.commit_edit();
                            }
                            if let Some(click_info) = table.handle_mouse_pressed(x, y) {
                                let data_str = click_info.key.clone();
                                let cloned_any = table.get_selected_cloned_any();
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_item(click_info.row_index, data_str.clone());
                                if let Some(any) = cloned_any {
                                    event = event.with_item_any(any);
                                }
                                events.push(event);

                                if let Some(ref handler) = click_info.child_handler {
                                    let cloned_any2 = table.get_selected_cloned_any();
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_item(click_info.row_index, data_str)
                                        .with_value(handler.clone())
                                        .with_child_handler(handler.clone());
                                    if let Some(any) = cloned_any2 {
                                        child_event = child_event.with_item_any(any);
                                    }
                                    events.push(child_event);
                                }
                            }
                            // 单元格编辑提交后收集变更发出 @change
                            if let Some((row, field, value)) = table.take_last_committed() {
                                events.push(Event::new(EventType::Change, *id)
                                    .with_item(row, format!("{}={}", field, value))
                                    .with_value(value));
                            }
                            self.dirty_widgets.insert(*id);
                            // 按在自身滚动条上 / 按在可划选的纯文本格上：登记拖拽目标，
                            // 后续移动走快速路径喂给 handle_mouse_drag / handle_text_drag
                            // （不登记则每帧走慢速路径、且拖拽态无人保持）
                            if table.is_scrollbar_dragging() || table.is_text_pressing() {
                                self.dragging_widget_id = Some(*id);
                            }
                        }
                        // Tab handling
                        if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                            use crate::component::widget::tab::TabStripAction;
                            let old_index = tab.selected_index;
                            match tab.handle_mouse_pressed(x, y) {
                                TabStripAction::Selected(_) => {
                                    if tab.selected_index != old_index {
                                        self.dirty_widgets.insert(*id);
                                        // Tab 切换页面需要全量渲染，清除前一页的残留内容
                                        self.needs_full_render = true;
                                        let title = tab.get_selected_title().unwrap_or_default();
                                        events.push(Event::new(EventType::Change, *id)
                                            .with_item(tab.selected_index, title));
                                    }
                                }
                                // 点击 × 删除标签：已内置移除，派发 @close（携被删索引与原标题）
                                TabStripAction::Closed(idx, title) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    events.push(Event::new(EventType::Close, *id).with_item(idx, title));
                                }
                                // 点击 + 新增标签：已内置追加并选中，派发 @add
                                TabStripAction::Added(idx, title) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    events.push(Event::new(EventType::Add, *id).with_item(idx, title));
                                }
                                // 按下标签条溢出滚动条：登记拖拽目标，后续移动经 handle_mouse_drag 快速路径驱动
                                // （分屏分隔条拖拽同走此臂——is_strip_dragging() 已并列分隔条态）
                                TabStripAction::StripThumb => {
                                    self.dirty_widgets.insert(*id);
                                    self.dragging_widget_id = Some(*id);
                                }
                                // 点击标签条溢出滚动箭头：标签条已按步进滚动，仅需重绘该组件（无业务语义事件）
                                TabStripAction::Scrolled => {
                                    self.dirty_widgets.insert(*id);
                                }
                                // 点击副栏迷你标签条主体——仅切副栏当前页（无业务语义事件）
                                TabStripAction::SplitSelected(_) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                }
                                // 副栏 × 合回主栏——子树重排需整屏重绘；主栏选中页随之落到合回项，变了则派发 @change
                                TabStripAction::SplitMerged(_split_index, new_main) => {
                                    self.dirty_widgets.insert(*id);
                                    self.needs_full_render = true;
                                    if tab.selected_index != old_index {
                                        let title = tab.get_selected_title().unwrap_or_default();
                                        events.push(Event::new(EventType::Change, *id)
                                            .with_item(new_main, title));
                                    }
                                }
                                TabStripAction::Ignored => {
                                    // advice §24：leading / trailing 插槽内的 @click 子件先于内容区命中，
                                    // 与页签按钮同处标签条、不占内容区坐标系。
                                    if let Some(handler) = tab.slot_click_handler_at(x, y) {
                                        self.dirty_widgets.insert(*id);
                                        events.push(Event::new(EventType::Click, *id)
                                            .with_value(handler));
                                    } else if !self.is_scope_host(*id) {
                                    // 本 Tab 已进入宿主作用域时，页内子件已由通用链（含 Select/DatePicker 臂与
                                    // active-group 单选）处理完毕；再走 handle_content_click 会把同一次点击双发（@click 两次、
                                    // 弹层臂重复注册）。此处直接跳过内容转发，标签条命中不受影响（strip 点击不进入作用域）。
                                    // 点击内容区：先试本 Tab 的分栏路由（主/副栏各自命中与滚动折算），
                                    // 未命中处理器则仍把点击交内容组件自理（与历史行为一致）
                                    tab.viewport_width = self.window_width;
                                    tab.viewport_height = self.window_height;
                                    if let Some(handler_name) = tab.handle_content_click(x, y) {
                                        self.dirty_widgets.insert(*id);
                                        if !handler_name.is_empty() {
                                            // 有 @click handler，生成 Click 事件
                                            let event = Event::new(EventType::Click, *id)
                                                .with_value(handler_name);
                                            events.push(event);
                                        }
                                    }
                                    }
                                    // 页内 Code 按下起拖选——登记本 Tab 为拖拽目标，
                                    // 后续移动经快速路径转发页内拖选（与 Table 内滚条拖拽同法）。
                                    if tab.is_inner_code_dragging() {
                                        self.dragging_widget_id = Some(*id);
                                    }
                                    // 回收页内子件按下时冒泡的语义事件（Splitter 条上折叠按钮 @change 等）
                                    events.extend(tab.take_pending_events());
                                    // advice #44：回收页内 Select 冒泡的 Overlay 请求（与 ScrollView 同款延迟应用）
                                    for req in tab.take_pending_overlay() {
                                        match req {
                                            crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                                let sid = entry.source_id;
                                                let inner = tab.find_widget_by_id(sid);
                                                scroll_inner_regs.push((sid, inner, entry));
                                            }
                                            crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                                scroll_inner_unregs.push(sid);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // ScrollView handling: 转发点击到内容组件
                        // 滚动条"外挂"窗口最右边缘，命中范围扩展到滚动条带
                        if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                            scroll.viewport_width = self.window_width;
                            scroll.viewport_height = self.window_height;
                            if scroll.is_inside(x, y) || scroll.is_in_scrollbar_zone(x, y) {
                                if let Some(handler_name) = scroll.handle_content_click(x, y, &self.draggable_ids, render) {
                                    self.dirty_widgets.insert(*id);
                                    if !handler_name.is_empty() {
                                        let event = Event::new(EventType::Click, *id)
                                            .with_value(handler_name);
                                        events.push(event);
                                    }
                                }
                                // 收集内部 Slider 按下冒泡的 @change 等语义事件
                                events.extend(scroll.take_pending_events());
                                // 本 ScrollView 自身竖/横滑块按下 / 内部 Table 按下了自带滚动条 /
                                // 内部 Scene3D 进入 orbit 拖拽态 / 内部 Splitter（含嵌套层）按下了分隔条：
                                // 登记本 ScrollView 为拖拽目标，后续移动经快速路径驱动自身滑块或转发给内部组件。
                                // 漏登记自身 is_thumb_dragging(_x) 会导致「点击轨道能跳、按住滑块拖不动」。
                                if scroll.is_thumb_dragging || scroll.is_thumb_dragging_x
                                    || scroll.is_inner_scrollbar_dragging() || scroll.is_inner_orbit_dragging() || scroll.is_inner_swipe_dragging()
                                    || scroll.is_inner_splitter_dragging() {
                                    self.dragging_widget_id = Some(*id);
                                }
                                // 收集 ScrollView 内部 Select 冒泡的 Overlay 请求到循环外的容器
                                // （循环持有 self.widgets 借用，不能在此调用 self.register_overlay）
                                for req in scroll.take_pending_overlay() {
                                    match req {
                                        crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                            let sid = entry.source_id;
                                            let inner = scroll.find_widget_by_id(sid);
                                            scroll_inner_regs.push((sid, inner, entry));
                                        }
                                        crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                            scroll_inner_unregs.push(sid);
                                        }
                                    }
                                }
                            }
                        }
                        // Dialog handling
                        // 作用域内跳过本臂：本臂只转 chrome，子件已被同一轮通用链直接消费。
                        if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                            && dialog.is_visible && self.host_scope.is_none() {
                                let result = dialog.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(dialog.take_pending_events());
                                if result.is_some() {
                                    // Dialog closed
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    let result_str = match dialog.result {
                                        crate::component::widget::dialog::DialogResult::Confirm => "confirm",
                                        crate::component::widget::dialog::DialogResult::Cancel => "cancel",
                                        crate::component::widget::dialog::DialogResult::Close => "close",
                                        _ => "close",
                                    };
                                    events.push(Event::new(EventType::Click, *id).with_value(result_str.to_string()));
                                    // 额外派发语义化事件 @confirm / @cancel / @close
                                    // Close 的 value 带关闭来源（同上）。
                                    let close_evt = match dialog.result {
                                        crate::component::widget::dialog::DialogResult::Confirm => EventType::Confirm,
                                        crate::component::widget::dialog::DialogResult::Cancel => EventType::Cancel,
                                        _ => EventType::Close,
                                    };
                                    if dialog.result == crate::component::widget::dialog::DialogResult::Close {
                                        events.push(Event::new(close_evt, *id).with_value(dialog.close_event_value()));
                                    } else {
                                        events.push(Event::new(close_evt, *id));
                                    }
                                } else if dialog.is_dragging || dialog.is_visible {
                                    let overlay = dialog.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        // Drawer handling
                        // 作用域内跳过本臂（同 Dialog）：不跳过的话 `handle_mouse_click` 里的
                        // `hit_content_child` 会把刚被子件消费掉的点击再吞一次，遮罩点击还可能误关抽屉。
                        if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>()
                            && drawer.is_visible && self.host_scope.is_none() {
                                let result = drawer.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(drawer.take_pending_events());
                                if result.is_some() {
                                    // Drawer closed：注销 Overlay 并派发 @click(value="close") + 语义化 @close
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                    events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                                    events.push(Event::new(EventType::Close, *id));
                                } else if drawer.is_visible {
                                    // 同 Overlay 臂：只需重绘，不重注册条目
                                    self.overlay_dirty = true;
                                }
                            }
                        // FloatLayout handling（非模态悬浮窗，按下直穿此路径，点面板外不关闭）
                        if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                            && fl.is_visible {
                                let _hit = fl.handle_mouse_click(x, y, render);
                                // 内容子组件交互冒泡的语义事件（@click/@change/@input）取出派发
                                events.extend(fl.take_pending_events());
                                if fl.is_visible {
                                    let overlay = fl.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        // Popup handling
                        if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>()
                            && popup.is_visible {
                                popup.handle_mouse_click(x, y);
                                if !popup.is_visible {
                                    overlay_actions.push(OverlayAction::Unregister(*id));
                                } else {
                                    let overlay = popup.create_overlay_entry(*id, self.window_width, self.window_height);
                                    overlay_actions.push(OverlayAction::Register(overlay));
                                }
                            }
                        // Badge handling: 转发点击到内部子组件（如包裹的 Button），
                        // 事件以子组件的 component.id 派发，callback_handlers 中按该 id 注册过 @click
                        if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                            && let Some(child_id) = badge.handle_content_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                events.push(Event::new(EventType::Click, child_id));
                            }
                        // Preview 工具栏翻页：命中底部工具栏 ‹ › 区域则上/下一页，成功标脏 + 派发 @change（值=当前页）；
                        // 首次加载后由首个交互冲刷一次 best-effort @load（对齐 Video）。
                        if let Some(preview) = w.as_any_mut().downcast_mut::<crate::component::widget::preview::Preview>() {
                            let changed = preview.click_page(x, y);
                            if changed {
                                self.dirty_widgets.insert(*id);
                            }
                            let page = preview.page;
                            if preview.take_pending_load() {
                                events.push(Event::new(EventType::HtmlLoad, *id).with_value(page.to_string()));
                            }
                            if changed {
                                events.push(Event::new(EventType::Change, *id).with_value(page.to_string()));
                            }
                        }
                        // 同一入口的第二处收口：自定义组件若顺手实现了 `Clickable`
                        //（`as_clickable().is_some()`），它会落进本臂而**够不到**下面的通用兜底臂，
                        // 于是「实现了操作 trait 反而丢掉 @click 派发」。故此处无条件试探通用钩子：
                        // 内置可点击组件都未覆写 `on_mouse_press`（默认 false）→ 本试探零副作用；
                        // 入围门已由 `as_clickable()` 建立，无需再叠 `is_interactive()`。
                        if w.on_mouse_press(x, y) {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                        }
                    } else if w.is_interactive() {
                        // 通用按下兜底臂：上面各臂全部按内置具体类型 downcast，应用侧自定义
                        // 组件一条都不匹配 → 它在 `.ui` 里写的 `@click` 原先永无派发机会。
                        // 此处以「能力位 + 通用钩子」收口：组件自述已消费（返回 true）即标脏并按本 id
                        // 派发 Click（与 Button 同语义：按下即派发）。内置组件未覆写 on_mouse_press
                        //（默认 false）→ 不进任何可见变化，零回归。
                        if w.on_mouse_press(x, y) {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                        }
                    } else if let Some(handler) = self.find_click_handler_in_source(*id) {
                        // 通用 `@click` 收口：浮层宿主（Dialog/Drawer/FloatLayout）的内容子件被
                        // 临时主表化后走本链，不再走宿主的 hit_content_child；声明了 `@click` 的
                        // Layout/Label/Image 等非内置可点击件 is_interactive()=false，若此处不补
                        // 派发，业务回调会静默丢失（新建连接对话框 SQLite 行点击失效即此因）。
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::Click, *id).with_value(handler));
                    }
                }
            }
        }
        // 常驻导航互斥选组：把本轮命中的 `active-group` 单选落定（清同组其它 is_active、置被点者）。
        if let Some((group, clicked_id)) = pending_active_radio {
            self.apply_active_radio(&group, clicked_id);
        }
        // 延迟执行 Overlay 操作
        for action in overlay_actions {
            match action {
                OverlayAction::Register(entry) => self.register_overlay(entry),
                OverlayAction::Unregister(id) => self.unregister_overlay(id),
            }
        }
        // 应用 ScrollView 内部 Select 冒泡的 Overlay 注册/注销请求
        for (sid, inner, entry) in scroll_inner_regs {
            if let Some(inner) = inner {
                self.overlay_inner_sources.insert(sid, inner);
            }
            self.register_overlay(entry);
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }

        // 命中条目时进入拖拽状态机。handle_mouse_press 内部判定行命中/已展开收起，
        // 并在开始拖拽时将状态置为 Dragging——此时登记为拖拽目标，后续移动经 handle_mouse_drag、
        // 抬起经 handle_mouse_release 驱动状态机（跟手 + 松手回弹/吸附）。
        if self.dragging_widget_id.is_none() {
            for (id, widget) in &self.widgets {
                if let Ok(mut w) = widget.lock()
                    && let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>() {
                        let inside = x >= swipe.x && x <= swipe.x + swipe.width
                            && y >= swipe.y && y <= swipe.y + swipe.height;
                        if inside {
                            if swipe.handle_mouse_press(x, y) {
                                self.dirty_widgets.insert(*id);
                            }
                            if matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }) {
                                self.dragging_widget_id = Some(*id);
                            }
                            break;
                        }
                    }
            }
        }

        // 宿主 ScrollView 自身滚动条带优先于覆盖在内容区上的透明 MouseArea：
        // 设计器画布用 MouseArea 做取点/框选，与 preview_slot 的滚动条矩形重叠；
        // 若 MouseArea 先抢占，滚动条点击/拖拽（尤其底部横向滚动条）就会失效。
        let scrollbar_takes_pointer = self.widgets.iter().any(|(_, widget)| {
            widget.lock().ok().is_some_and(|w| {
                w.as_any()
                    .downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    .is_some_and(|sv| sv.hit_scrollbar(x, y))
            })
        });

        // MouseArea（仿 QML MouseArea）通用鼠标交互：**优先于 Canvas** 判定按下。MouseArea 是
        // 专职拦截鼠标的透明交互覆盖层，与底层 Canvas 叠于同一矩形时应由它先捕获（正是 QML 把
        // MouseArea 叠加在内容之上做手势热区的用法）。命中区域矩形即派发 @mousedown（值为区域
        // 局部坐标 "x,y"），并登记为拖拽目标，随后移动经 handle_mouse_drag 转 @mousedrag、抬起经
        // handle_mouse_release 转 @mouseup + @click。区域自身保持近似无状态（仅记录按下态）。
        if self.dragging_widget_id.is_none() && !scrollbar_takes_pointer {
            for (id, widget) in &self.widgets {
                let hit = if let Ok(mut w) = widget.lock() {
                    w.as_any_mut()
                        .downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                        .and_then(|a| a.try_press(x, y))
                } else {
                    None
                };
                if let Some((lx, ly)) = hit {
                    self.dragging_widget_id = Some(*id);
                    events.push(Event::new(EventType::MouseDown, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    break;
                }
            }
        }

        // Canvas 通用鼠标交互：仅当上面的 MouseArea 未抢占按下（dragging_widget_id 仍为空）时，
        // 命中画布矩形才派发 @mousedown（值为画布局部坐标 "x,y"）并登记为拖拽目标。二者重叠时优先
        // MouseArea（见上），纯 Canvas 页面（无 MouseArea）行为不变。框选/平行尺等交互语义完全由
        // 应用层回调据此坐标自行实现，Canvas 组件本身保持无状态。
        if self.dragging_widget_id.is_none() {
            for (id, widget) in &self.widgets {
                let hit = if let Ok(w) = widget.lock() {
                    w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                        .filter(|c| x >= c.x && x <= c.x + c.width && y >= c.y && y <= c.y + c.height)
                        .map(|c| (x - c.x, y - c.y))
                } else {
                    None
                };
                if let Some((lx, ly)) = hit {
                    self.dragging_widget_id = Some(*id);
                    events.push(Event::new(EventType::MouseDown, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    break;
                }
            }
        }

        // D2：顶层 Scene3D 轨道拖拽旋转——未被 MouseArea/Canvas 抢占按下时尝试命中。
        // begin_orbit_drag 内部先校验 orbit 开启与视口矩形，未开启零副作用；登记拖拽
        // 目标后，移动经 handle_mouse_drag 快速路径喂 orbit_drag 增量，抬起结束并清除目标。
        #[cfg(feature = "3d")]
        if self.dragging_widget_id.is_none() {
            for (id, widget) in self.widgets.iter() {
                let hit = if let Ok(mut w) = widget.lock() {
                    w.as_any_mut()
                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                        .map(|s3d| s3d.begin_orbit_drag(x, y))
                        .unwrap_or(false)
                } else {
                    false
                };
                if hit {
                    self.dragging_widget_id = Some(*id);
                    break;
                }
            }
        }

        // D3：orbit 关闭态记录拾取按下坐标（抬起时射线拾取命中实体名派发 @click）。
        // orbit 开启时按下已被 begin_orbit_drag 登记为拖拽，不走拾取路径（避免扰动轨道相机）。
        #[cfg(feature = "3d")]
        if self.dragging_widget_id.is_none() {
            for (_id, widget) in self.widgets.iter() {
                if let Ok(mut w) = widget.lock() {
                    if let Some(s3d) = w.as_any_mut()
                        .downcast_mut::<crate::component::widget::scene3d::Scene3D>()
                    {
                        if !s3d.orbit_enabled {
                            s3d.note_pick_press(x, y);
                        }
                    }
                }
            }
        }

        // A2 拖拽总线：命中可拖拽源（A3 声明 draggable 才会命中）→登记待拖候选。
        // 实际 DragStart 越过阈值后经 handle_mouse_drag 发出；无源时 hit_draggable 返回 None，零影响。
        // 传入渲染器：起拖时回读被拖项的真实像素当跟随缩略图（只读、不碰帧管线）。
        self.drag_begin_at_with_render(x, y, &*render);

        // 鼠标命中可聚焦件 → 中心焦点指针跟随该件，使随后 Tab 从此件续遍历；
        // 落在非可聚焦件/空白处 → 归 None（开头清焦点已置 None，此处按几何命中回填）。
        // 指针来源不画焦点环（`focus-visible`）。此处 `focused_id` 已被本趟入口的
        // `clear_base_layer_focus_and_hover` 置空，故「上一帧屏幕上可能有环」只能以旗标本身判定；
        // 有则整帧重绘，否则那圈 2px 描边（画在件矩形之外）会滞留在帧缓冲里。
        let ring_was_visible = self.focus_from_keyboard;
        self.focused_id = self.focus_id_hit_in_chain(x, y);
        self.focus_from_keyboard = false;
        if ring_was_visible {
            self.needs_full_render = true;
        }

        // 模态协调（末尾）：本次点击若直接隐了浮层（mask/× 点击 → `dialog.hide()` 使 is_visible=false），
        // 此处弹帧并归还 opener 焦点（覆盖上方几何回填）。
        self.sync_modal_frames();

        // 补丁：点击聚焦了新的文本件（Input/TextArea/RichEditor/Code/Select 五处
        // `EventType::Focus` 派发点）⇒ IME 回声护栏整组复位。理由同 `set_widget_focused_state`：
        // 护栏只对「同一次焦点会话、提交批次内紧随的回声」有效，焦点迁移后残留护栏对新宿主
        // 只剩误吞风险（尤其字符回声护栏：新宿主直投的非 ASCII 首字若恰好撞上旧残余首字）。
        if events.iter().any(|e| e.event_type == EventType::Focus) {
            self.reset_ime_echo_guard();
        }

        events

    }

    /// 互斥选组单选：把组 `group` 内除 `clicked_id` 外的 Button 全部置 `is_active=false`，
    /// `clicked_id` 置 `true`，并对发生变化的 widget 标脏。由 handle_mouse_click 命中带
    /// `active-group` 的按钮后在循环外调用（避免持锁跨件写入死锁）。
    /// 顶层 + 宿主自持内层件的全量枚举（`active-group` 单选 / 命令式选组用，advice §66 建议 3）。
    ///
    /// 走 `child_widget_entries` 递归而非 `host_content_children`：后者对「页已滚动」的 Tab
    /// 交空表（那是坐标正确性保护——滚动后子件坐标是内容空间，见其注释），而单选只需要
    /// **成员集合**，与滚动/坐标无关。此前只遍历顶层 `widgets`，于是 TabPage 内联 ScrollView
    /// 里的粒度按钮点了不互斥（三颗同时亮）。
    ///
    /// 返回 `(id, ptr, 是否内层件)`：内层件不在脏区体系内，命中后须整帧重绘（口径同
    /// [`Self::with_inner_widget_mut`]）。
    fn widgets_including_host_inner(&self) -> Vec<(u64, WidgetPtr, bool)> {
        /// 宿主链深度上限（正常远不到；防他处误配父子时死循环）。
        const MAX_HOST_DEPTH: usize = 8;
        let mut out: Vec<(u64, WidgetPtr, bool)> = Vec::with_capacity(self.widgets.len());
        let mut queue: Vec<(WidgetPtr, usize)> = Vec::with_capacity(self.widgets.len());
        for (id, w) in &self.widgets {
            out.push((*id, w.clone(), false));
            queue.push((w.clone(), 0));
        }
        while let Some((ptr, depth)) = queue.pop() {
            if depth >= MAX_HOST_DEPTH {
                continue;
            }
            let kids = match ptr.lock() {
                Ok(w) => w.child_widget_entries(),
                Err(_) => continue,
            };
            for (id, child) in kids {
                out.push((id, child.clone(), true));
                queue.push((child, depth + 1));
            }
        }
        out
    }

    pub fn apply_active_radio(&mut self, group: &str, clicked_id: u64) {
        let mut dirty: Vec<u64> = Vec::new();
        let mut inner_changed = false;
        for (id, widget, is_inner) in self.widgets_including_host_inner() {
            if let Ok(mut w) = widget.lock()
                && let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.active_group.as_deref() == Some(group) {
                        let want = id == clicked_id;
                        if btn.is_active != want {
                            btn.is_active = want;
                            if is_inner {
                                inner_changed = true;
                            } else {
                                dirty.push(id);
                            }
                        }
                    }
        }
        for id in dirty {
            self.dirty_widgets.insert(id);
        }
        if inner_changed {
            self.needs_full_render = true;
        }
    }

    /// 按 `active-value` 编程式设置选组高亮：组 `group` 内 `active_value == key` 的 Button 置
    /// `is_active=true`、其余置 `false` 并标脏。供常驻导航层同步「当前内容视图」对应项高亮。
    /// 命中到 `key` 返回 true；组内无匹配 key 返回 false（不做任何修改）。
    pub fn set_active_by_key(&mut self, group: &str, key: &str) -> bool {
        let mut found = false;
        let mut dirty: Vec<u64> = Vec::new();
        let mut inner_changed = false;
        for (id, widget, is_inner) in self.widgets_including_host_inner() {
            if let Ok(mut w) = widget.lock()
                && let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.active_group.as_deref() == Some(group) {
                        let want = btn.active_value.as_deref() == Some(key);
                        if want {
                            found = true;
                        }
                        if btn.is_active != want {
                            btn.is_active = want;
                            if is_inner {
                                inner_changed = true;
                            } else {
                                dirty.push(id);
                            }
                        }
                    }
        }
        for id in dirty {
            self.dirty_widgets.insert(id);
        }
        if inner_changed {
            self.needs_full_render = true;
        }
        found
    }

    /// 只读探测：本注册表内是否存在属于 `group` 选组、且 `active_value == key` 的按钮。
    ///
    /// 供常驻层多例高亮做**成员资格守卫**——`set_active_by_key` 会把该 registry 内
    /// 所有同组按钮按「是否等于 key」整体设值，施加到一条不含该 key 的 rail 上会清空其当前高亮。
    /// 故同步前先用本函数判定「这条 rail 是否真的拥有该高亮项」，只对有者施加，使各 rail 高亮互不污染。
    pub fn has_active_key(&self, group: &str, key: &str) -> bool {
        // 覆盖宿主内层件（advice §66 建议 3）：TabPage 内联 ScrollView 里的粒度按钮若不在
        // 守卫射程内，重建回注会被 `restore_active_selections` 判成「新树没这项」而整组清零。
        self.widgets_including_host_inner().into_iter().any(|(_, widget, _)| {
            widget
                .lock()
                .ok()
                .and_then(|w| {
                    w.as_any()
                        .downcast_ref::<crate::component::widget::button::Button>()
                        .map(|btn| {
                            btn.active_group.as_deref() == Some(group)
                                && btn.active_value.as_deref() == Some(key)
                        })
                })
                .unwrap_or(false)
        })
    }

    /// 快照各互斥选组（`active-group`）当前选中项，产出 `(group, active-value)` 列表，供整树重建前回注。
    ///
    /// 存在理由：`is_active` 既不在模型侧也不在绑定表里——它是 [`Button`](crate::component::widget::button::Button)
    /// 的 `#[bind(skip)]` 字段（不参与数据绑定），初值只在工厂臂由 DSL 静态 `active: true` 烘出。而点击选组
    /// 按钮 → 业务回调改模型字段 → 属性绑定同步 → `hidden:` 等变更走 `build_widgets_for_view_sync` 整树重建
    /// ⇒ 新实例又按 DSL 初值把高亮打回第一项（表现为「内容切过去了、高亮没切」）。重建回注清单里的滚动偏移、
    /// Select 选中项都是同一类「只活在 widget 实例里」的运行期态，选组高亮此前被漏掉。
    ///
    /// 口径与 [`Self::apply_active_radio`] 严格同源（同一 `self.widgets` 遍历、同一 `active_group`/`active_value`
    /// 判据）：radio 写得着的项，快照必然抓得到。未声明 `active-value` 的 active 项不入快照——没有可按值找回的
    /// key，只能交给 DSL 初值（此类项的重建复原本就依赖 DSL，不属本函数能力范围）。
    pub fn get_all_active_selections(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        // 与 `apply_active_radio` 同口径：顶层 + 宿主内层件（advice §66）。否则重建回注只还原
        // 顶层按钮的高亮，页内 SV 里的粒度选中项一律回落 DSL 种子。
        for (_, widget, _) in self.widgets_including_host_inner() {
            if let Ok(w) = widget.lock()
                && let Some(btn) = w.as_any().downcast_ref::<crate::component::widget::button::Button>()
                    && btn.is_active
                        && let (Some(group), Some(value)) =
                            (btn.active_group.as_deref(), btn.active_value.as_deref())
                        {
                            out.push((group.to_string(), value.to_string()));
                        }
        }
        // 排序只为让「DSL 给同组误写了多条 active」这种畸形输入有确定结果（重建回注时后者覆盖前者）。
        // 正常单选态下同组至多一条，排序是空操作。
        out.sort();
        out.dedup();
        out
    }

    /// 重建后回注互斥选组高亮。
    ///
    /// **必须**带 [`Self::has_active_key`] 成员资格守卫，不能裸调 [`Self::set_active_by_key`]：后者按
    /// 「`active_value` 是否等于 key」整体设值，key 在新树里不存在时它仍会把整组全部清零（尽管返回 false）。
    /// 于是热重载一旦改了 `active-value` 文案，无守卫的回注会让高亮**整体消失**——比退回 DSL 初值更糟。
    /// 有守卫则退化为「新树没这项就不动它」，与常驻层高亮同步（`sync_persistent_active`）同一口径。
    pub fn restore_active_selections(&mut self, entries: &[(String, String)]) {
        for (group, value) in entries {
            if self.has_active_key(group, value) {
                self.set_active_by_key(group, value);
            }
        }
    }

    /// 复位所有 List / GridView（顶层独立 + ScrollView 内嵌套 + **浮层宿主内容子件**）的待提交点击。
    /// 由 handle_mouse_click 在每次按下起始处调用，保证只有本轮按下的数据组件会持有 pending。
    ///
    /// ** 起因**：旧写法只走顶层 + ScrollView 一层，Dialog / Drawer / Tab 的
    /// 内容子件由宿主自持、不进主表 ⇒ 上一轮遗留在浮层里的 pending 从不被清；一旦该件后续被别的
    /// 路径主表化（例如关框后重建、`dnd_widget` 反查命中）就可能提交一次过期点击。与抬起提交泵
    /// [`Self::commit_pending_list_clicks`] 同批补齐，判据与  集合回灌、 子件 `@click` 直查
    /// 一致：**登记全了、出口就不能只认主表**。
    ///
    /// 覆盖宿主：凡实现了 [`Widget::host_content_children`] 钩子的顶层件都吃这一趟（当前 =
    /// Dialog / Drawer / Tab；FloatLayout 未覆写该钩子，本轮不适用）。复位不产事件、也不动脏集合
    /// ——清 pending 不改像素，宿主下一帧自然重绘。
    pub fn reset_all_list_pending(&mut self) {
        // 先把浮层宿主的子件快照出来，再释放宿主锁、最后遍历子件——`host_content_children` 返回
        // 的 `WidgetPtr` 是与宿主同一份 Arc，锁子件时不会再回锁宿主 Mutex，两不干涉。
        let mut pending_host_children: Vec<Vec<(u64, WidgetPtr)>> = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.cancel_pending_press();
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // 网格与 List 共用本泵，漏清会让上一轮按下的单元在本轮抬起时误提交。
                    grid.cancel_pending_press();
                } else if let Some(sv) =
                    w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                {
                    sv.cancel_pending_list_presses();
                } else {
                    // 既非 List/GridView/ScrollView 的顶层件——若为浮层宿主，抓子件快照留待释放本锁后清。
                    let kids = w.host_content_children();
                    if !kids.is_empty() {
                        pending_host_children.push(kids);
                    }
                }
            }
        }
        for children in pending_host_children {
            for (_cid, cptr) in children {
                if let Ok(mut cw) = cptr.lock() {
                    if let Some(list) = cw.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        list.cancel_pending_press();
                    } else if let Some(grid) = cw.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                        grid.cancel_pending_press();
                    } else if let Some(inner_sv) =
                        cw.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    {
                        inner_sv.cancel_pending_list_presses();
                    }
                }
            }
        }
    }

    /// 抬起提交：对所有仍持有 pending 的 List / GridView 落定选中并生成 @click，返回收集到的事件。
    /// 由 app.rs 处理 `MouseClickEvent`（触屏仅轻点、桌面按下即发）时调用。顶层 List 用其
    /// registry id；ScrollView 内嵌套 List 经容器提交（子件 dirty 由容器内部登记）。
    ///
    /// ****：新增对浮层宿主的下钻——凡实现了 [`Widget::host_content_children`]
    /// 的顶层件（当前 = Dialog / Drawer / Tab），对其内容子件同样跑一次；FloatLayout 未覆写该钩子，
    /// 本轮不适用（若日后接入只需重写钩子，本泵自动生效）。前提与 `begin_host_scope` 一致：子件的
    /// `get_position()` 已是**窗口绝对坐标**（宿主 `position_children` 已把面板原点叠加进 base_x/base_y）。
    /// 子件里的 ScrollView 走它自己的 `commit_pending_list_clicks`，形成两层嵌套；宿主内不再嵌浮层
    /// 属未支持形态（当前 Tab / Dialog / Drawer 都不嵌浮层宿主）。
    ///
    /// 提交腿的 dirty 折算与 `end_host_scope` 同口径：子件 id 不在真实主表、加进 `dirty_widgets` 也画
    /// 不出来（无害但空转），改为置 `overlay_dirty` 触发宿主 Overlay 那层重绘。
    pub fn commit_pending_list_clicks(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        // 先把浮层宿主的子件快照出来，再释放宿主锁、最后遍历子件——`host_content_children` 返回
        // 的 `WidgetPtr` 是与宿主同一份 Arc，锁子件时不会再回锁宿主 Mutex，两不干涉。
        let mut pending_host_children: Vec<Vec<(u64, WidgetPtr)>> = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.has_pending_press() {
                        events.extend(list.build_pending_click_events(*id));
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    // 网格单元点击走同一条提交腿（@click 携源数据下标与 display_value）。
                    if grid.has_pending_press() {
                        events.extend(grid.build_pending_click_events(*id));
                        self.dirty_widgets.insert(*id);
                    }
                } else if let Some(sv) =
                    w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                {
                    let before = events.len();
                    events.extend(sv.commit_pending_list_clicks());
                    // 内层 List 的选中变化只在容器内部登记了脏子件；容器自身不标脏时 registry
                    // 不会重绘该 ScrollView，选中高亮就停在上一次点击的行（旧选中行残留），
                    // 必须把容器一并标脏，让本次点击当帧就重绘。
                    if events.len() > before {
                        self.dirty_widgets.insert(*id);
                    }
                } else {
                    // 既非 List/GridView/ScrollView 的顶层件——若为浮层宿主，抓子件快照留待释放本锁后提交。
                    let kids = w.host_content_children();
                    if !kids.is_empty() {
                        pending_host_children.push(kids);
                    }
                }
            }
        }
        for children in pending_host_children {
            let before = events.len();
            for (cid, cptr) in children {
                if let Ok(mut cw) = cptr.lock() {
                    if let Some(list) = cw.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                        if list.has_pending_press() {
                            events.extend(list.build_pending_click_events(cid));
                        }
                    } else if let Some(grid) = cw.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                        if grid.has_pending_press() {
                            events.extend(grid.build_pending_click_events(cid));
                        }
                    } else if let Some(inner_sv) =
                        cw.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    {
                        events.extend(inner_sv.commit_pending_list_clicks());
                    }
                }
            }
            if events.len() > before {
                self.overlay_dirty = true;
            }
        }
        events
    }

    ///  A2：设置某组件的内部拖拽（DnD）能力位。A3 DSL 经 `create_widget`（静态字面量）
    /// 与 `set_attr`（运行期 `{{}}`）**两处都接**调用——`draggable` 使其成为可拖拽源、
    /// `drop-target` 使其成为放置落点（遵循 ReadMe §11.3 双路径铁律）。
    pub fn set_drag_caps(&mut self, id: u64, draggable: bool, drop_target: bool) {
        self.set_draggable(id, draggable);
        // DSL 侧的 `drop-target` 缺省与显式写 `false` 在静态字面量里同为 `false`
        //（`truthy()` 对缺失属性返回 false），故这里把 `false` 理解为「未声明」：同源重排类
        // 组件（[`Widget::dnd_self_target_default`]）的自身落点位由 `set_draggable` 按组件
        // 声明登记，此处**不得回收**，否则「只写 `draggable: true` 即得拖动换序/分屏」的
        // 零 DSL 能力会被吞掉。非同源类组件仍按旧语义回收，与运行期路径保持一致。
        if drop_target || !self.is_dnd_self_target(id) {
            self.set_drop_target(id, drop_target);
        }
    }

    /// M32：登记某组件为手势识别 opt-in（`gesture-enabled` 静态字面量 + 运行期 `{{}}` 双路径）。
    /// 只有登记过的组件才把鼠标/触摸序列喂进识别器——既有 `SwipeLayout`/`Slider`/`ScrollView`
    /// 的私有手势保持不变（H6 不做大爆炸替换）。
    pub fn set_gesture_enabled(&mut self, id: u64, enabled: bool) {
        if enabled {
            self.gesture_ids.insert(id);
        } else {
            self.gesture_ids.remove(&id);
        }
    }

    /// M32：该组件是否声明了 `gesture-enabled`。
    pub fn is_gesture_enabled(&self, id: u64) -> bool {
        self.gesture_ids.contains(&id)
    }

    /// M32：取手势识别器可变引用（供喂入坐标/时间戳；识别器不持本注册表锁）。
    pub fn gesture_recognizer_mut(&mut self) -> &mut crate::event::gesture::GestureRecognizer {
        &mut self.gesture
    }

    /// M32：进程单调时钟的毫秒读数（相对一次纪元），供识别器时间判据使用。
    fn gesture_now_ms() -> u64 {
        use std::sync::OnceLock;
        static EPOCH: OnceLock<crate::common::time_compat::Instant> = OnceLock::new();
        let epoch = EPOCH.get_or_init(crate::common::time_compat::Instant::now);
        epoch.elapsed().as_millis() as u64
    }

    /// M32：命中坐标下最小的 `gesture-enabled` 组件 id（复用 DnD 的同款矩形命中）。
    fn hit_gesture(&self, x: f32, y: f32) -> Option<u64> {
        if self.gesture_ids.is_empty() {
            return None;
        }
        self.hit_smallest_in(&self.gesture_ids, x, y)
    }

    /// M32：按下链喂入手势识别器。返回本拍应派发的事件（通常为空——tap/longpress 在移动/抬起出）。
    /// 只在命中 `gesture-enabled` 组件时喂入；无 opt-in 组件时零开销返回空表。
    fn feed_gesture_down(&mut self, x: f32, y: f32) -> Vec<crate::event::event::Event> {
        let Some(id) = self.hit_gesture(x, y) else { return Vec::new() };
        let t = Self::gesture_now_ms();
        self.gesture.on_down(crate::event::gesture::TouchStamp::new(id, x, y, t), id);
        let mut events = Vec::new();
        if let Some(e) = self.gesture.on_move(crate::event::gesture::TouchStamp::new(id, x, y, t)) {
            events.push(e);
        }
        events
    }

    /// M32：移动链喂入手势识别器（单指；多指由平台触摸入口按需喂 on_second_down/on_multi_move）。
    fn feed_gesture_move(&mut self, x: f32, y: f32) -> Vec<crate::event::event::Event> {
        let id = self.gesture.active_id();
        let Some(id) = id else { return Vec::new() };
        let t = Self::gesture_now_ms();
        self.gesture
            .on_move(crate::event::gesture::TouchStamp::new(id, x, y, t))
            .into_iter()
            .collect()
    }

    /// M32：抬起链喂入手势识别器，产出 Tap/DoubleTap/LongPress/Swipe/Pan 收尾事件。
    fn feed_gesture_up(&mut self, x: f32, y: f32) -> Vec<crate::event::event::Event> {
        let Some(id) = self.gesture.active_id() else { return Vec::new() };
        let t = Self::gesture_now_ms();
        self.gesture
            .on_up(crate::event::gesture::TouchStamp::new(id, x, y, t))
            .into_iter()
            .collect()
    }

    /// 读取组件是否声明「拖起自身项即可作为自身落点」（供能力位登记复用）。
    ///
    /// 改用 [`dnd_widget`](Self::dnd_widget) 取组件——同源重排类组件（List/Tree/Tab）常躺在
    /// ScrollView/Tab 内容里（不在顶层 map），若只查顶层，其「自身默认落点」位就登不上，
    /// 只写 `draggable: true` 的零 DSL 重排在内层完全失效。
    fn is_dnd_self_target(&self, id: u64) -> bool {
        self.dnd_widget(id)
            .and_then(|(w, _)| w.lock().ok().map(|ww| ww.dnd_self_target_default()))
            .unwrap_or(false)
    }

    ///  A3：单独设置可拖拽源位（运行期 `draggable` 绑定经 `set_widget_attr` 拦截调用）。
    ///
    /// 若该组件声明了 [`Widget::dnd_self_target_default`]（List/Tree/Table/Tab 等
    /// 同源重排/分屏类），`draggable: true` 自动同时登记为自身落点——DSL 只写一条即可拖。若为 false
    /// 则同时收回落点位（保持与显式 `drop-target` 独立声明时的语义一致：只翻自身默认能力）。
    pub fn set_draggable(&mut self, id: u64, v: bool) {
        if v {
            self.draggable_ids.insert(id);
        } else {
            self.draggable_ids.remove(&id);
        }
        let self_target = self.is_dnd_self_target(id);
        if self_target {
            if v {
                self.drop_target_ids.insert(id);
            } else {
                self.drop_target_ids.remove(&id);
            }
        }
    }

    ///  A3：单独设置放置落点位（运行期 `drop-target` 绑定经 `set_widget_attr` 拦截调用）。
    pub fn set_drop_target(&mut self, id: u64, v: bool) {
        if v { self.drop_target_ids.insert(id); } else { self.drop_target_ids.remove(&id); }
    }

    /// 登记（或取消）某组件为**常驻层把手**——拖它就是为了改该层的停靠位/条带厚度。
    ///
    /// `ui_name` 空串视为「取消把手登记」（仍保留其原有 draggable 位，因为把手能力与 draggable
    /// 是两个独立声明）。登记后自动同时置可拖位：把手无需再重复写 `draggable: true`（与
    /// [`Widget::dnd_self_target_default`] 类组件「只写一条即得拖」的同源哲学）。
    pub fn set_layer_handle(&mut self, id: u64, ui_name: &str, mode: crate::ui::persistent_layer::LayerHandleMode) {
        let name = ui_name.trim();
        if name.is_empty() {
            self.layer_handles.remove(&id);
            return;
        }
        self.layer_handles.insert(id, (name.to_string(), mode));
        self.draggable_ids.insert(id);
    }

    ///  取走并清空本次拖拽排出的「改停靠位/改厚度」请求（与 `take_dnd_reorder` 同样需在
    /// 抬起收尾后、跳出锁区前由 app 读出，随后走与 resize 同源的整树重排）。
    pub fn take_dnd_layer(&mut self) -> Option<crate::ui::persistent_layer::LayerDragRequest> {
        self.dnd_layer_pending.take()
    }

    /// 命中面积最小的可拖拽源（便于命中嵌套容器内的源）。
    /// 命中面积最小的起拖件（主表 + 浮层宿主自持内容子件，advice §86 第1项）。
    fn hit_draggable(&self, x: f32, y: f32) -> Option<u64> {
        if let Some(id) = self.hit_smallest_in(&self.draggable_ids, x, y) {
            return Some(id);
        }
        self.hit_host_dnd_child(x, y, true)
    }

    /// 命中面积最小的放置落点（主表 + 浮层宿主自持内容子件）。
    fn hit_drop_target(&self, x: f32, y: f32) -> Option<u64> {
        if let Some(id) = self.hit_smallest_in(&self.drop_target_ids, x, y) {
            return Some(id);
        }
        self.hit_host_dnd_child(x, y, false)
    }

    /// 浮层内容子件的 DnD 坐标命中：遍历当前可见宿主的 `host_dnd_child_caps`，
    /// 取面积最小且包含 `(x,y)` 的件。复用 `dnd_screen_rect`（经 `dnd_inner_find` 折算坐标），
    /// 与顶层命中同口径；只纳报了对应能力位的子件。
    fn hit_host_dnd_child(&self, x: f32, y: f32, want_draggable: bool) -> Option<u64> {
        // 先把可见宿主的 caps 拷成快照并**释放宿主锁**，再逐个求屏幕矩形——
        // `dnd_screen_rect` 会再次遍历主表并对宿主/子件加锁，持锁调用会重入死锁。
        let mut caps: Vec<(u64, bool, bool)> = Vec::new();
        for (host_id, host) in &self.widgets {
            if !self.modal_host_is_visible(*host_id) {
                continue;
            }
            if let Ok(hw) = host.lock() {
                caps.extend_from_slice(hw.host_dnd_child_caps());
            }
        }
        let mut best: Option<(u64, f32)> = None;
        for (id, dr, dt) in caps {
            if !(if want_draggable { dr } else { dt }) {
                continue;
            }
            let Some((wx, wy, pw, ph)) = self.dnd_screen_rect(id) else { continue };
            if pw <= 0.0 || ph <= 0.0 || x < wx || x > wx + pw || y < wy || y > wy + ph {
                continue;
            }
            let area = pw * ph;
            if best.map(|(_, a)| area < a).unwrap_or(true) {
                best = Some((id, area));
            }
        }
        best.map(|(id, _)| id)
    }

    ///  按 id 取组件：顶层优先；取不到则逐个询问声明了内层缓存的容器（[`Widget::dnd_inner_find`]）。
    /// 返回 `(指针, 坐标折算量 (dx,dy))`——顶层恒为 `(0,0)`，内层沿用 `drag_inner_hit` 的折算约定。
    fn dnd_widget(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        if let Some(w) = self.widgets.get(&id) {
            return Some((w.clone(), (0.0, 0.0)));
        }
        for host in self.widgets.values() {
            if let Ok(hw) = host.lock()
                && let Some(found) = hw.dnd_inner_find(id) {
                    return Some(found);
                }
        }
        None
    }

    ///  组件 `id` 的**屏幕矩形** `(x, y, w, h)`：内层子件按其滚动偏移折算回屏幕。
    fn dnd_screen_rect(&self, id: u64) -> Option<(f32, f32, f32, f32)> {
        let (w, (dx, dy)) = self.dnd_widget(id)?;
        let ww = w.lock().ok()?;
        let (x, y) = ww.get_position();
        let (pw, ph) = ww.get_size();
        Some((x - dx, y - dy, pw, ph))
    }

    ///  公开门面：按 id 取组件（顶层 + 容器内层），供工厂侧模型回写/类型判定使用。
    /// 返回 `(指针, 坐标折算量)`；未命中返回 `None`。
    pub fn get_any(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        self.dnd_widget(id)
    }

    ///  解析注册落点：先看**拖拽源自身**是否独占该坐标的落点区
    /// （[`Widget::owns_drag_drop_zone`]，如 Tab 标签拖向自己内容区四缘分屏）；
    /// 命中则源胜出（不被内层 `drop-target` 子件抢走），否则走常规最小面积命中。
    ///
    /// 仅当被拖项由顶层组件**自身**持有（如 Tab 标签头）才启用独占：源为内层子件（Tab 页面里的
    /// List 行）时不介入，行级落点仍归内层，否则外层容器会吞掉内层重排。
    fn drop_target_for(&self, x: f32, y: f32) -> Option<u64> {
        let src = self.drag.source_id()?;
        let top_owned = match &self.drag_source_owner {
            Some((_, sp, _)) => self
                .widgets
                .get(&src)
                .map(|t| std::sync::Arc::ptr_eq(sp, t))
                .unwrap_or(false),
            None => true,
        };
        if !top_owned {
            return self.hit_drop_target(x, y);
        }
        let owns = self
            .widgets
            .get(&src)
            .and_then(|w| w.lock().ok().map(|ww| ww.owns_drag_drop_zone(x, y)))
            .unwrap_or(false);
        if owns {
            return Some(src);
        }
        self.hit_drop_target(x, y)
    }

    /// 命中包含 (x,y) 且面积最小的**任意**顶层组件 id（不限可拖/可放声明）：供
    /// 零 DSL 同源接管从顶层下钻到内部行级子件（如 ScrollView/Tab 页面里的 List）。
    fn hit_any_widget(&self, x: f32, y: f32) -> Option<u64> {
        let mut best: Option<(u64, f32)> = None;
        for (id, w) in &self.widgets {
            if let Ok(ww) = w.lock() {
                let (wx, wy) = ww.get_position();
                let (pw, ph) = ww.get_size();
                if pw <= 0.0 || ph <= 0.0 {
                    continue;
                }
                if x >= wx && x <= wx + pw && y >= wy && y <= wy + ph {
                    let area = pw * ph;
                    if best.map(|(_, a)| area < a).unwrap_or(true) {
                        best = Some((*id, area));
                    }
                }
            }
        }
        best.map(|(id, _)| id)
    }

    /// 在 `ids` 中命中包含 (x,y) 且面积最小的组件 id（先取矩形命中的最小者，倾向内层落点）。
    ///
    /// 矩形统一经 [`dnd_screen_rect`](Self::dnd_screen_rect) 取得——顶层组件直用其矩形，
    /// 容器内层子件（ScrollView/Tab 内容里声明 `draggable`/`drop-target` 的 List/Tree/Tab 等）
    /// 则按宿主的滚动偏移折算，故内层声明不再需宿主也声明能力位才能起拖/接落。
    /// 零尺寸（尚未布局 / 已回收）的 id 不参与命中，否则面积 0 会赢下「最小面积」判定。
    fn hit_smallest_in(&self, ids: &HashSet<u64>, x: f32, y: f32) -> Option<u64> {
        let mut best: Option<(u64, f32)> = None;
        for &id in ids {
            let Some((wx, wy, pw, ph)) = self.dnd_screen_rect(id) else { continue };
            if pw <= 0.0 || ph <= 0.0 {
                continue;
            }
            if x >= wx && x <= wx + pw && y >= wy && y <= wy + ph {
                let area = pw * ph;
                if best.map(|(_, a)| area < a).unwrap_or(true) {
                    best = Some((id, area));
                }
            }
        }
        best.map(|(id, _)| id)
    }

    /// 解析顶层组件 `top_id` 在窗口绝对坐标 (x,y) 的**行级源命中**：优先自身 `hit_drag_item`；
    /// 若为容器（`has_drag_inner`）则下钻内部命中子件，按其偏移 (dx,dy) 折算到内容空间再取行级。
    /// 返回 `(行索引, 文本, 行矩形(窗口绝对坐标), 完整数据)`。
    ///
    /// 行矩形口径同 [`resolve_drop_hint`](Self::resolve_drop_hint)：组件报告的是自身（内容）空间，
    /// 此处按宿主/子件偏移**减去**折算回屏幕——拖拽幽灵要拿它去 [`Render::peek_region`]
    /// 抠真实像素，口径错了就抠到隔壁那块画面。
    fn resolve_drag_item(
        &self,
        top_id: u64,
        x: f32,
        y: f32,
    ) -> Option<DndDragItemHit> {
        // `top_id` 可以是顶层组件，也可以是容器内层子件（后者先按宿主偏移折算）。
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some((i, t, r)) = ww.hit_drag_item(sx, sy) {
            return Some((i, t, (r.0 - ox, r.1 - oy, r.2, r.3), ww.drag_item_any(i)));
        }
        if ww.has_drag_inner()
            && let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy)
                && let Ok(iw) = inner.lock()
                    && let Some((i, t, r)) = iw.hit_drag_item(sx + dx, sy + dy) {
                        // 内层子件内容空间 → 屏幕：连同外层宿主偏移一并减去（与插入线同口径）。
                        return Some((i, t, (r.0 - dx - ox, r.1 - dy - oy, r.2, r.3), iw.drag_item_any(i)));
                    }
        None
    }

    /// 解析顶层落点 `top_id` 在 (x,y) 的**插入行索引**（自身优先，容器下钻内部子件并按偏移折算）。
    fn resolve_drop_index(&self, top_id: u64, x: f32, y: f32) -> Option<usize> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some(idx) = ww.drop_index_at(sx, sy) {
            return Some(idx);
        }
        if ww.has_drag_inner()
            && let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy)
                && let Ok(iw) = inner.lock()
                    && let Some(idx) = iw.drop_index_at(sx + dx, sy + dy) {
                        return Some(idx);
                    }
        None
    }

    /// 解析顶层落点 `top_id` 在 (x,y) 的插入位，返回 `(插入索引, 屏幕坐标插入线矩形)`。
    /// 组件报告的矩形处于其自身（内容）空间，下钻时按容器偏移 (dx,dy) 折算回屏幕（减去偏移）。
    /// 无行级插入位时返回 `None`（整块接收，不画线）。
    fn resolve_drop_hint(&self, top_id: u64, x: f32, y: f32) -> Option<(usize, (f32, f32, f32, f32))> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let ww = w.lock().ok()?;
        if let Some(idx) = ww.drop_index_at(sx, sy) {
            let rect = ww.drag_insert_rect(idx);
            // 顶层组件自身空间的矩形需减自身偏移才是屏幕坐标（内层子件需减去宿主偏移）。
            return rect.map(|r| (idx, (r.0 - ox, r.1 - oy, r.2, r.3)));
        }
        if ww.has_drag_inner()
            && let Some((_iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy)
                && let Ok(iw) = inner.lock()
                    && let Some(idx) = iw.drop_index_at(sx + dx, sy + dy) {
                        // 内容空间矩形 → 屏幕坐标：减去容器滚动偏移（连同外层宿主偏移）。
                        if let Some((rx, ry, rw, rh)) = iw.drag_insert_rect(idx) {
                            return Some((idx, (rx - dx - ox, ry - dy - oy, rw, rh)));
                        }
                        return Some((idx, (0.0, 0.0, 0.0, 0.0)));
                    }
        None
    }

    /// 对组件 `id`（或其下钻内部命中子件）执行边缘自动滚动，返回是否发生滚动（需重绘）。
    fn edge_scroll(&mut self, id: u64, x: f32, y: f32) -> bool {
        // 先取该组件自身能否滚；否则释放锁后再取内部子件（避免持锁跨件加锁）。
        let (widget, (ox, oy)) = match self.dnd_widget(id) {
            Some(found) => found,
            None => return false,
        };
        let (sx, sy) = (x + ox, y + oy);
        let inner: Option<(WidgetPtr, (f32, f32))> = match widget.lock() {
            Ok(mut ww) => {
                if ww.drag_edge_scroll(sx, sy) {
                    return true;
                }
                if ww.has_drag_inner() {
                    ww.drag_inner_hit(sx, sy).map(|(_, p, off)| (p, off))
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some((p, (dx, dy))) = inner
            && let Ok(mut iw) = p.lock()
                && iw.drag_edge_scroll(sx + dx, sy + dy) {
                    return true;
                }
        false
    }

    ///  解析**实际拥有被拖项的组件**：顶层自身 `hit_drag_item` 命中则为顶层，
    /// 否则下钻内部子件（`drag_inner_hit`）并按其偏移折算。返回 `(id, 组件指针, (dx, dy))`，
    /// `dx/dy` 为「窗口坐标 → 该组件自身空间」的折算量（顶层恒为 `(0,0)`）。
    ///
    /// 起拖源本身就可以是内层子件（`hit_draggable` 现已能直接命中它）——此时无需再
    /// 从宿主下钻，按已解析的偏移直接验证自身行级命中即可。
    fn resolve_drag_source_widget(&self, top_id: u64, x: f32, y: f32) -> Option<(u64, WidgetPtr, (f32, f32))> {
        let (w, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        {
            let ww = w.lock().ok()?;
            if ww.hit_drag_item(sx, sy).is_some() {
                return Some((top_id, w.clone(), (ox, oy)));
            }
        }
        let ww = w.lock().ok()?;
        if ww.has_drag_inner()
            && let Some((iid, inner, (dx, dy))) = ww.drag_inner_hit(sx, sy) {
                let ok = inner.lock().ok().map(|iw| iw.hit_drag_item(sx + dx, sy + dy).is_some()).unwrap_or(false);
                if ok {
                    // 内层命中子的折算量需叠加外层宿主偏移（多层嵌套时逐层累加）。
                    return Some((iid, inner, (dx + ox, dy + oy)));
                }
            }
        None
    }

    ///  解析落点上**实际处理放置的组件**：默认取顶层落点自身；若该落点为容器且其下钻
    /// 命中的内部子件是行级落点（`drop_index_at` 有值），则区分两种情形：
    /// - 拖拽源就是该内部子件（Tab 页面里的 List 行重排）→ 由内层处理；
    /// - 拖拽源是容器自身（Tab 标签头）→ 仍由顶层处理（否则分屏落点会被内层抢走）。
    ///   返回 `(id, 处理组件指针, 自身空间 x, 自身空间 y)`。
    fn resolve_dnd_handler(&self, top_id: u64, x: f32, y: f32) -> Option<(u64, WidgetPtr, f32, f32)> {
        // 落点 id 可能是内层子件（不再只限于顶层 map），先折算坐标再谈下钻。
        let (top, (ox, oy)) = self.dnd_widget(top_id)?;
        let (sx, sy) = (x + ox, y + oy);
        let inner = {
            let tw = top.lock().ok()?;
            if tw.has_drag_inner() {
                tw.drag_inner_hit(sx, sy)
                    .and_then(|(iid, ip, (dx, dy))| {
                        let claims = ip
                            .lock()
                            .ok()
                            .map(|iw| iw.drop_index_at(sx + dx, sy + dy).is_some())
                            .unwrap_or(false);
                        if claims {
                            Some((iid, ip, dx + ox, dy + oy))
                        } else {
                            None
                        }
                    })
            } else {
                None
            }
        };
        match inner {
            Some((iid, ip, dx, dy)) => {
                let use_inner = match &self.drag_source_owner {
                    Some((_, sp, _)) => !std::sync::Arc::ptr_eq(sp, &top) && std::sync::Arc::ptr_eq(sp, &ip),
                    None => true,
                };
                if use_inner {
                    Some((iid, ip, sx + dx - ox, sy + dy - oy))
                } else {
                    Some((top_id, top, sx, sy))
                }
            }
            None => Some((top_id, top, sx, sy)),
        }
    }

    ///  解析**同源预览的归属组件**：优先实际持有被拖项的组件（内层子件则不会被外层
    /// 容器误亮预览），无行级源时回退顶层源 id。返回 `(id, 指针, 坐标折算偏移)`。
    fn dnd_preview_owner(&self) -> Option<(u64, WidgetPtr, (f32, f32))> {
        let src = self.drag.source_id()?;
        if let Some((iid, sptr, off)) = &self.drag_source_owner {
            return Some((*iid, sptr.clone(), *off));
        }
        let (w, off) = self.dnd_widget(src)?;
        Some((src, w, off))
    }

    ///  起拖时抓取被拖项的真实像素。`screen_rect` 须是**窗口坐标**（与画面同一口径）；
    /// 渲染器不可得、后端无 CPU 像素图（GPU 直出）或区域取空时返回 `None`，
    /// 幽灵自动回落样式化卡片形态。
    fn drag_snapshot(render: Option<&dyn Render>, screen_rect: Option<(f32, f32, f32, f32)>) -> Option<GhostSnapshot> {
        let render = render?;
        let (x, y, w, h) = screen_rect?;
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        let (pw, ph, rgba) = render.peek_region(x, y, w, h)?;
        if pw == 0 || ph == 0 || rgba.len() < (pw as usize) * (ph as usize) * 4 {
            return None;
        }
        Some(GhostSnapshot {
            width: pw,
            height: ph,
            rgba: std::sync::Arc::new(rgba),
            scale: render.get_scale_factor().max(0.0001),
        })
    }

    ///  A2 拖拽总线·按下：命中可拖拽源则进入待拖（不消费点击，组件自身按下逻辑照常）。
    /// A3：若源为行级组件（List/Tree/Table/Tab）或含行级的容器，携带行索引/文本与完整数据快照。
    ///
    /// 无渲染器的场合（单测、离屏）走本入口，幽灵自动回落样式化卡片形态。
    pub fn drag_begin_at(&mut self, x: f32, y: f32) {
        self.drag_begin_at_snapshotting(x, y, None);
    }

    /// 同 [`drag_begin_at`](Self::drag_begin_at)，但带上当前渲染器：起拖瞬间经
    /// [`Render::peek_region`] 回读被拖项的**真实像素**当缩略图（只读、不碰帧管线）。
    pub fn drag_begin_at_with_render(&mut self, x: f32, y: f32, render: &dyn Render) {
        self.drag_begin_at_snapshotting(x, y, Some(render));
    }

    fn drag_begin_at_snapshotting(&mut self, x: f32, y: f32, render: Option<&dyn Render>) {
        if let Some(src) = self.hit_draggable(x, y) {
            // 记录实际拥有被拖项的组件与坐标折算量，供同源判定/自动接管/预览使用。
            self.drag_source_owner = self.resolve_drag_source_widget(src, x, y);
            if let Some((idx, text, (rx, ry, rw, rh), any)) = self.resolve_drag_item(src, x, y) {
                let snapshot = Self::drag_snapshot(render, Some((rx, ry, rw, rh)));
                self.drag_ghost = Some(DragGhost { w: rw, h: rh, label: text.clone(), cursor: (x, y), snapshot });
                self.drag_source_any = any;
                self.drag_source_index = Some(idx);
                self.drag.on_press_with_item(x, y, src, Some(idx), Some(text));
            } else {
                // 文本控件（TextArea/RichEditor）声明「只有命中选区才起拖」——按下未落在
                // 选区上时不进入 Pending，否则整块文本区都会随拖动起拖、与原生扩展选区冲突。
                let requires_item = self
                    .dnd_widget(src)
                    .and_then(|(w, _)| w.lock().ok().map(|ww| ww.dnd_requires_item_source()))
                    .unwrap_or(false);
                if requires_item {
                    self.drag_source_owner = None;
                    return;
                }
                //  非行级源同样给出影像：凡声明 `draggable` 的件（Image/Box/自定义组件/
                // 常驻层把手/设计器画布控件）都按「整块源矩形」抠快照，组件侧零改动、
                // 无需各自实现预览。取不到快照时退成卡片（无文本，仍可见一块跟手的矩形）。
                let rect = self.dnd_screen_rect(src);
                let snapshot = Self::drag_snapshot(render, rect);
                let (w, h) = rect.map(|(_, _, pw, ph)| (pw, ph)).unwrap_or((160.0, 24.0));
                self.drag_ghost = Some(DragGhost { w, h, label: String::new(), cursor: (x, y), snapshot });
                self.drag_source_any = None;
                self.drag_source_index = None;
                self.drag.on_press(x, y, src);
            }
            self.sync_drag_overlay();
        } else {
            self.drag_source_owner = None;
        }
    }

    /// 本帧拖拽层需要覆盖的窗口矩形：幽灵（含暗影外扩）∪ 插入指示线；无内容给零面积。
    ///
    /// 未激活（Pending，尚未越过阈值）时恒零面积——此时什么都不画，不该占着 Overlay 分支。
    fn drag_layer_bounds(&self) -> (f32, f32, f32, f32) {
        if !self.drag.is_active() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let mut acc: Option<(f32, f32, f32, f32)> = self
            .drag_ghost
            .as_ref()
            .map(|g| g.coverage(self.window_width, self.window_height))
            .filter(|(_, _, w, h)| *w > 0.0 && *h > 0.0);
        if let Some((lx, ly, lw, lh)) = self.drag_insert_rect
            && lw > 0.0 && lh > 0.0 {
                acc = Some(match acc {
                    Some((ax, ay, aw, ah)) => {
                        let x1 = ax.min(lx);
                        let y1 = ay.min(ly);
                        let x2 = (ax + aw).max(lx + lw);
                        let y2 = (ay + ah).max(ly + lh);
                        (x1, y1, x2 - x1, y2 - y1)
                    }
                    None => (lx, ly, lw, lh),
                });
            }
        acc.unwrap_or((0.0, 0.0, 0.0, 0.0))
    }

    ///  把拖拽幽灵层接进 Overlay 通路（「拖拽没有任何影像」的第四道、也是致命的一道闸）。
    ///
    /// [`render_overlays`](Self::render_overlays) 只在 `app.rs` 渲染门里 `has_overlay` 为真的
    /// 那几个分支被调用，而普通列表行拖拽通常一个浮层都没有 ⇒ 幽灵与插入线**任何情况下
    /// 都不会被画出来**（前两道闸修的只是「建不建影像」「刷不刷新」，都还够不着这个）。
    /// 这里在拖拽激活期挂一条保留 id 的 Overlay 条目，一次借到三件现成能力：
    /// - 渲染门转入 overlay 分支，`render_overlays` 每帧被调（影像与插入线都由它尾部统一绘制）；
    /// - [`save_background_smart`](Self::save_background_smart) 按本条目 bounds 快照**干净底图**，
    ///   下一帧 `restore_background` 即擦掉上一格影像——不擦就会沿光标拖出一条残影带；
    /// - 松手 [`clear_drag_overlay`](Self::clear_drag_overlay) 走既有 overlay 移除分支收尾，零特判。
    ///
    /// 该条目对四处输入判定全透明（见 [`is_drag_ghost_overlay`]），不会截走拖拽自身的鼠标事件。
    /// bounds 变化才重注册（`overlay_changed` 走「恢复 + 重快照」较重分支）；并集矩形不变时只
    /// `mark_overlay_dirty`，把跟随开销压到「一次背景回写 + 一次 overlay 重绘」。
    fn sync_drag_overlay(&mut self) {
        let bounds = self.drag_layer_bounds();
        let existing = self
            .overlay_entries
            .iter()
            .find(|e| e.source_id == DRAG_GHOST_OVERLAY_ID)
            .map(|e| e.bounds);
        if bounds.2 <= 0.0 || bounds.3 <= 0.0 {
            if existing.is_some() {
                self.unregister_overlay(DRAG_GHOST_OVERLAY_ID);
            }
            return;
        }
        if existing == Some(bounds) {
            self.mark_overlay_dirty();
            return;
        }
        self.register_overlay(OverlayEntry {
            source_id: DRAG_GHOST_OVERLAY_ID,
            // 影像由 render_overlays 尾部的 drag_ghost 统一绘制，本条目只负责开门与供 bounds。
            render_fn: Box::new(|_| {}),
            // 恒 false：幽灵绝不参与 Overlay 命中，松手必须落到真实落点组件上。
            click_fn: Box::new(|_, _| false),
            bounds,
        });
    }

    ///  摘掉拖拽幽灵层（松手 / 取消 / 拖拽源销毁）：交给 Overlay 既有的「移除 → 恢复背景」
    /// 分支擦掉最后一格影像。无条目时是 no-op（普通点击从未起拖）。
    fn clear_drag_overlay(&mut self) {
        if self
            .overlay_entries
            .iter()
            .any(|e| e.source_id == DRAG_GHOST_OVERLAY_ID)
        {
            self.unregister_overlay(DRAG_GHOST_OVERLAY_ID);
        }
    }

    // ====================  P1-6 拖放指示层 Overlay 原语 ====================

    /// 设置/更新框架内建拖放指示层（插入线或半透明 ghost 候选框）。
    ///
    /// `rect = None` 或零面积/非法坐标等价于清除。指示层走装饰型 Overlay 通路：恒绘于所有
    /// 普通组件之上，但对点击/悬停/右键/悬停短路全部透明（见 [`is_drop_indicator_overlay`]），
    /// 不吞任何事件；真实 bounds 保留给 Overlay 背景快照与旧线擦除。
    /// 拖拽松手/取消/失配收尾时框架自动 [`clear_drop_indicator`](Self::clear_drop_indicator)。
    pub fn set_drop_indicator(
        &mut self,
        rect: Option<(f32, f32, f32, f32)>,
        style: DropIndicatorStyle,
    ) {
        let Some((x, y, w, h)) = rect else {
            self.clear_drop_indicator();
            return;
        };
        if !(w > 0.0 && h > 0.0 && x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite()) {
            self.clear_drop_indicator();
            return;
        }
        let bounds = (x, y, w, h);
        if let Some(entry) = self
            .overlay_entries
            .iter()
            .find(|e| is_drop_indicator_overlay(e.source_id))
            && entry.bounds == bounds {
                // 同 bounds 只标脏重绘，避免整层重快照抖动（与拖拽幽灵层同口径）。
                self.mark_overlay_dirty();
                return;
            }
        self.register_overlay(OverlayEntry {
            source_id: DROP_INDICATOR_OVERLAY_ID,
            render_fn: Box::new(move |render| render_drop_indicator(render, bounds, style)),
            // 恒 false：指示层只画不拦，绝不参与 Overlay 命中。
            click_fn: Box::new(|_, _| false),
            bounds,
        });
    }

    /// 清除框架内建拖放指示层（无条目时 no-op）。
    pub fn clear_drop_indicator(&mut self) {
        if self
            .overlay_entries
            .iter()
            .any(|e| is_drop_indicator_overlay(e.source_id))
        {
            self.unregister_overlay(DROP_INDICATOR_OVERLAY_ID);
        }
    }

    /// 当前拖放指示层矩形（窗口坐标）；未设置返回 `None`。
    pub fn drop_indicator_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        self.overlay_entries
            .iter()
            .find(|e| is_drop_indicator_overlay(e.source_id))
            .map(|e| e.bounds)
    }

    // ====================  P2-8 辅助线 Overlay 原语 ====================

    /// 设置/更新框架内建辅助线层（拖拽吸附参考线）。
    ///
    /// - `lines`：`(方向, 坐标)` 列表，坐标与 `viewport` 同坐标系（窗口/区域坐标）；非有限值自动剔除；
    ///   空（或全被剔除）等价于 [`clear_guide_lines`](Self::clear_guide_lines)。
    /// - `viewport = None`：取整窗 `(0, 0, window_width, window_height)`。
    ///
    /// 辅助线走装饰型 Overlay 通路：恒绘于所有普通组件之上，但对点击/悬停/右键/悬停短路全部透明
    /// （见 [`is_guide_lines_overlay`]），不吞任何事件；拖拽松手/取消/失配收尾时框架自动清除。
    /// 与上次完全相同的 `(viewport, lines)` 只标脏重绘，避免整层重快照抖动。
    pub fn set_guide_lines(
        &mut self,
        lines: &[(GuideAxis, f32)],
        viewport: Option<(f32, f32, f32, f32)>,
        style: GuideLineStyle,
    ) {
        let clean: Vec<(GuideAxis, f32)> = lines
            .iter()
            .copied()
            .filter(|(_, p)| p.is_finite())
            .collect();
        if clean.is_empty() {
            self.clear_guide_lines();
            return;
        }
        let viewport = match viewport {
            Some(v) if v.2 > 0.0 && v.3 > 0.0 && v.0.is_finite() && v.1.is_finite() => v,
            _ => (0.0, 0.0, self.window_width.max(1.0), self.window_height.max(1.0)),
        };
        let state = (viewport, clean);
        if self.guide_lines_state.as_ref() == Some(&state)
            && self.overlay_entries.iter().any(|e| is_guide_lines_overlay(e.source_id))
        {
            self.mark_overlay_dirty();
            return;
        }
        self.guide_lines_state = Some(state.clone());
        let (viewport, lines) = state;
        self.register_overlay(OverlayEntry {
            source_id: GUIDE_LINES_OVERLAY_ID,
            render_fn: Box::new(move |render| render_guide_lines(render, lines.clone(), viewport, style)),
            // 恒 false：辅助线只画不拦，绝不参与 Overlay 命中。
            click_fn: Box::new(|_, _| false),
            bounds: viewport,
        });
    }

    /// 清除辅助线层（无条目时 no-op）。
    pub fn clear_guide_lines(&mut self) {
        self.guide_lines_state = None;
        if self
            .overlay_entries
            .iter()
            .any(|e| is_guide_lines_overlay(e.source_id))
        {
            self.unregister_overlay(GUIDE_LINES_OVERLAY_ID);
        }
    }

    /// 当前辅助线层的 viewport 矩形（`None` = 当前未显示辅助线）。
    pub fn guide_lines_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        self.overlay_entries
            .iter()
            .find(|e| is_guide_lines_overlay(e.source_id))
            .map(|e| e.bounds)
    }

    // ====================  P1-6 `@drop` 落点语义 ====================

    /// 计算落点语义：按源组件树（布局树）定位落点容器、路径、布局 tag、命中子下标与候选矩形。
    ///
    /// - 容器路径为源树「根 → 落点容器」的 id 串（`"a/b/c"`）；非主树件退化为 `widget_parents` 父链。
    /// - 命中子下标按容器直接子件 `dnd_screen_rect` 面积最小优先。
    /// - 候选矩形优先级：行级插入位（`resolve_drop_hint`）→ 命中子件矩形 → 容器自身矩形。
    pub fn drop_semantics_for(
        &self,
        target: u64,
        x: f32,
        y: f32,
    ) -> crate::event::event::DropSemantics {
        let mut sem = crate::event::event::DropSemantics::default();
        let hint_rect = self
            .resolve_drop_hint(target, x, y)
            .map(|(_, r)| r)
            .filter(|r| r.2 > 0.0 && r.3 > 0.0);
        if let Some(path) = find_component_path(&self.focus_source, target) {
            let last = *path.last().unwrap();
            sem.container_id = Some(last.id);
            sem.layout = Some(last.tag.clone());
            sem.container_path = Some(
                path.iter()
                    .map(|c| c.id.to_string())
                    .collect::<Vec<_>>()
                    .join("/"),
            );
            let mut best: Option<DndDropCandidate> = None;
            for (i, child) in last.children.iter().enumerate() {
                let Some(r) = self.dnd_screen_rect(child.id) else {
                    continue;
                };
                if r.2 <= 0.0 || r.3 <= 0.0 {
                    continue;
                }
                if x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3 {
                    let area = r.2 * r.3;
                    if best.map(|(_, a, _)| area < a).unwrap_or(true) {
                        best = Some((i, area, r));
                    }
                }
            }
            if let Some((i, _, r)) = best {
                sem.child_index = Some(i);
                sem.candidate_rect = Some(hint_rect.unwrap_or(r));
            } else {
                sem.candidate_rect = hint_rect.or_else(|| self.dnd_screen_rect(target));
            }
            return sem;
        }
        // 非主树件（宿主内部件等）：退化为 tag 查询 + widget_parents 父链。
        sem.container_id = Some(target);
        sem.layout = self.find_tag_in_focus_source(target);
        let mut chain: Vec<String> = Vec::new();
        let mut cur = target;
        chain.push(cur.to_string());
        let mut guard = 0;
        while let Some(&p) = self.widget_parents.get(&cur) {
            chain.push(p.to_string());
            cur = p;
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        if chain.len() > 1 {
            chain.reverse();
            sem.container_path = Some(chain.join("/"));
        }
        sem.candidate_rect = hint_rect.or_else(|| self.dnd_screen_rect(target));
        sem
    }

    ///  A2 拖拽总线·移动：喂协调器，产出本步 DnD 事件。
    /// DragStart 路由到源；DragOver 命中落点时路由到落点并携插入行索引（供高亮/插入线），未命中则不发。
    /// 同时对命中落点驱动**边缘自动滚动**。未起拖时 phase=Idle→返回空（零回归）。
    pub fn drag_move_events(&mut self, x: f32, y: f32) -> Vec<Event> {
        if self.drag.phase() == crate::event::drag::DragPhase::Idle {
            return Vec::new();
        }
        // 幽灵跟随光标（Pending 阶段不绘制，无影响）。
        if let Some(g) = self.drag_ghost.as_mut() {
            g.cursor = (x, y);
        }
        let target = self.drop_target_for(x, y);
        self.drag_last_target = target;
        // 边缘自动滚动：光标悬停可滚动落点边缘时步进，标脏供重绘。
        if let Some(t) = target {
            if self.edge_scroll(t, x, y) {
                self.dirty_widgets.insert(t);
            }
            // 刷新插入指示线（行级落点才有；无行级插入位→不画线）。
            self.drag_insert_rect = self.resolve_drop_hint(t, x, y).map(|(_, r)| r);
        } else {
            self.drag_insert_rect = None;
        }
        // 同源拖拽预览：实际持有被拖项的组件自行登记落点意图（如 Tab 分屏四缘高亮）。
        // 坐标按该组件自身空间折算（顶层为原值）；内层子件预览不会被外层容器抢去。
        if let Some((oid, optr, (dx, dy))) = self.dnd_preview_owner() {
            let changed = optr
                .lock()
                .ok()
                .map(|mut ww| ww.dnd_set_preview(x + dx, y + dy))
                .unwrap_or(false);
            if changed {
                self.dirty_widgets.insert(oid);
                self.needs_full_render = true;
            }
        }
        //  拖拽层（幽灵 + 插入线）需要每帧重画：把本帧覆盖矩形同步到保留 Overlay 条目，
        // 令渲染门转入 Overlay 分支并按新 bounds 快照干净底图（否则整帧被早退守卫吞掉、
        // 或旧位置擦不掉拖出残影带）。必须在 `drag.on_move` 之后——越过阈值才转 Active。
        let events = match self.drag.on_move(x, y) {
            Some(mut e) => {
                if e.event_type == EventType::DragOver {
                    match target {
                        Some(t) => {
                            e.widget_id = t;
                            if let Some(idx) = self.resolve_drop_index(t, x, y) {
                                e = e.with_item_index(idx);
                            }
                            vec![e]
                        }
                        None => Vec::new(),
                    }
                } else {
                    vec![e]
                }
            }
            None => Vec::new(),
        };
        self.sync_drag_overlay();
        events
    }

    ///  解析**同源自动接管的处理组件**：候选顶层 id 依次为「注册落点」与「坐标命中的任意
    /// 顶层组件」，逐个下钻取实际处理放置的组件，保留**与拖拽源同一组件**者。
    /// 后者使应用零 DSL 声明也能得到行重排（List 包在 ScrollView/Tab 页面里时，内层子件不在
    /// registry 顶层 map，常规最小面积命中找不到它）。
    /// 返回 `(顶层 id, 处理组件 id, 处理组件指针, 自身空间 x, 自身空间 y)`。
    fn resolve_takeover_handler(&self, x: f32, y: f32) -> Option<(u64, u64, WidgetPtr, f32, f32)> {
        let mut cands: Vec<u64> = Vec::new();
        if let Some(t) = self.drop_target_for(x, y) {
            cands.push(t);
        }
        if let Some(t) = self.hit_any_widget(x, y)
            && !cands.contains(&t) {
                cands.push(t);
            }
        let src = self.drag.source_id();
        for t in cands {
            if let Some((hid, handler, hx, hy)) = self.resolve_dnd_handler(t, x, y) {
                let same_source = match &self.drag_source_owner {
                    Some((_, sp, _)) => std::sync::Arc::ptr_eq(sp, &handler),
                    None => hid == t && src == Some(t),
                };
                if same_source {
                    return Some((t, hid, handler, hx, hy));
                }
            }
        }
        None
    }

    ///  清除同源预览高亮（如 Tab 分屏四缘）：投给实际持有被拖项的组件。
    /// `owner` 为`on_release` 前抓下的快照（协调器释放后会清空源 id）。
    fn clear_dnd_preview(&mut self, owner: &Option<(u64, WidgetPtr, (f32, f32))>) {
        if let Some((oid, optr, _)) = owner
            && let Ok(mut ww) = optr.lock()
                && ww.dnd_clear_preview() {
                    self.dirty_widgets.insert(*oid);
                    self.needs_full_render = true;
                }
    }

    ///  A2 拖拽总线·释放：命中落点产出 Drop（路由到落点，携插入索引与源行完整数据），
    /// 否则 DragEnd（路由到源）；未起拖为空。同时清理幽灵与数据快照。
    ///
    ///  框架自动接管：落点上**实际处理放置的组件**与拖拽源同一组件时先问该组件自身
    /// （[`Widget::dnd_auto_drop`]）——Tab 自动重排/分屏、List/Tree/Table 自动行重排，
    /// 重排结果另存于 [`WidgetRegistry::take_dnd_reorder`] 供 app 层回写 View 模型；
    /// `@drop` 回调仍照旧派发（携 `source_index`=from、`item_index`=插入位）。
    pub fn drag_release_events(&mut self, x: f32, y: f32) -> Vec<Event> {
        if self.drag.phase() == crate::event::drag::DragPhase::Idle {
            self.drag_ghost = None;
            self.drag_source_any = None;
            self.drag_insert_rect = None;
            self.drag_source_index = None;
            self.drag_source_owner = None;
            self.dnd_layer_pending = None;
            // 未起拖也要撤层：上一轮若已建幽灵层而协调器被外部复位，残留条目会锁住 Overlay 分支。
            self.clear_drag_overlay();
            // P1-6 松手/拖放结束自动清除拖放指示层；P2-8 辅助线层同清。
            self.clear_drop_indicator();
            self.clear_guide_lines();
            return Vec::new();
        }
        // 预览归属需在协调器释放（会清空源 id）前拓下。
        let preview_owner = self.dnd_preview_owner();
        // 常驻层把手：只有「确实起拖了」（越过阈值）才排出改锚/改厚度请求——未越阈值的
        // 按下是普通点击（rail 按钮照常走 @click）。请求只携释放点，不在此改全局表：窗口逻辑
        // 尺寸的权威源在视图侧，且改锚后需走与 resize 同源的整树重排（涉及 VIEW_REGISTRY/await），
        // 故只排队、落地归 app（见 take_dnd_layer）。
        self.dnd_layer_pending = if self.drag.is_active() {
            self.drag
                .source_id()
                .and_then(|s| self.layer_handles.get(&s).cloned())
                .map(|(ui_name, mode)| crate::ui::persistent_layer::LayerDragRequest { ui_name, mode, x, y })
        } else {
            None
        };
        let target = self.drop_target_for(x, y).or(self.drag_last_target);
        let src_index = self.drag.item_index().or(self.drag_source_index);
        // 同源接管落点（已保证与拖拽源同组件）：无注册落点时也算作有效释放，
        // 使零 DSL 的行重排/分屏照旧生效。
        let takeover = self.resolve_takeover_handler(x, y);
        let ev = self.drag.on_release(x, y, target.is_some() || takeover.is_some());
        self.drag_last_target = None;
        self.drag_ghost = None;
        self.drag_insert_rect = None;
        self.drag_source_index = None;
        // 撤掉拖拽层：走既有「Overlay 移除」分支，恢复干净底图把幽灵与插入线一并抹掉。
        self.clear_drag_overlay();
        // P1-6 松手/拖放结束自动清除拖放指示层；P2-8 辅助线层同清。
        self.clear_drop_indicator();
        self.clear_guide_lines();
        let any = self.drag_source_any.take();
        // 拖起若为文字选区（载荷是 String），暂存供跨控件复制判定（`any` 稍后会被 move 进事件）。
        let dropped_text = any.as_ref().and_then(|a| a.downcast_ref::<String>()).cloned();
        let takeover_handled = takeover.is_some();
        // 收尾无论结果如何均清除同源预览（如 Tab 分屏高亮）。
        self.clear_dnd_preview(&preview_owner);
        if let Some(mut e) = ev {
            // 残余：文字拖拽落地后的文本快照 `(widget id, 全文)`，在 Drop 之后补发 `@input`。
            let mut text_inputs: Vec<(u64, String)> = Vec::new();
            if e.event_type == EventType::Drop {
                if let Some(t) = target {
                    e.widget_id = t;
                    if let Some(idx) = self.resolve_drop_index(t, x, y) {
                        e = e.with_item_index(idx);
                    }
                }
                // 框架自动接管（`resolve_takeover_handler` 已保证与拖拽源同组件，
                // 跨组件拖放仍全权交应用侧回调）：问处理组件自身要否自动重排/改结构。
                if let Some((tid, hid, handler, hx, hy)) = takeover {
                    if target.is_none() {
                        // 无声明落点：事件仍挂顶层容器 id（应用未声明 @drop 则自然忽略）。
                        e.widget_id = tid;
                    }
                    let outcome = match handler.lock() {
                        Ok(mut hw) => {
                            let o = hw.dnd_auto_drop(src_index, hx, hy);
                            // 同源移动改的是控件内部文本（Restructured）：取快照以补发 @input。
                            if matches!(o, DndAuto::Restructured)
                                && let Some(snapshot) = hw.dnd_text_snapshot() {
                                    text_inputs.push((hid, snapshot));
                                }
                            o
                        }
                        Err(_) => DndAuto::Ignored,
                    };
                    if !matches!(outcome, DndAuto::Ignored) {
                        self.dirty_widgets.insert(hid);
                        self.needs_full_render = true;
                        if let DndAuto::Reordered { from, to } = outcome {
                            self.dnd_reorder_pending = Some((hid, from, to));
                        }
                        if e.source_index.is_none()
                            && let Some(i) = src_index {
                                e = e.with_source_index(i);
                            }
                    }
                }
                // 跨控件文字复制：源≠落点（未被同源接管消化）、落点声明接受文本、
                // 且拖起载荷为文本时，由框架在落点光标处就地插入（无需应用侧写 @drop 回写）。
                if !takeover_handled
                    && let (Some(t), Some(txt)) = (target, dropped_text.as_deref()) {
                        // 落点与源同样可指容器内层子件（如拖进 ScrollView 内容里的 TextArea）。
                        if let Some((w, (ox, oy))) = self.dnd_widget(t)
                            && let Ok(mut ww) = w.lock()
                                && ww.dnd_accepts_text() && ww.dnd_insert_text(txt, x + ox, y + oy) {
                                    self.dirty_widgets.insert(t);
                                    self.needs_full_render = true;
                                    if let Some(snapshot) = ww.dnd_text_snapshot() {
                                        text_inputs.push((t, snapshot));
                                    }
                                }
                    }
                // P1-6 落点语义：按最终落点组件计算容器路径/布局/子下标/候选矩形
                //（非破坏式补充字段；无落点/无法定位时保持 None）。
                let sem = self.drop_semantics_for(e.widget_id, x, y);
                e = e.with_drop_semantics(sem);
                if let Some(a) = any {
                    e = e.with_item_any(a);
                }
            }
            self.drag_source_owner = None;
            // 文字拖拽与逐键输入同一条回写链路：Drop 之后按序补发 `@input`（未声明该回调的应用自然忽略）。
            let mut out = vec![e];
            out.extend(text_inputs.into_iter().map(|(id, text)| Event::new(EventType::Input, id).with_value(text)));
            out
        } else {
            self.drag_source_owner = None;
            Vec::new()
        }
    }

    ///  取走并清空「框架已自动完成的同源重排」`(组件 id, from, to)`。
    /// app 层在本次拖拽事件派发后调用，据此把新顺序回写 View 的绑定模型。
    pub fn take_dnd_reorder(&mut self) -> Option<(u64, usize, usize)> {
        self.dnd_reorder_pending.take()
    }

    ///  A2 拖拽总线·取消（Escape / 移出窗口）：进行中转 DragEnd 收尾（路由到源），否则空。
    pub fn drag_cancel_events(&mut self) -> Vec<Event> {
        let preview_owner = self.dnd_preview_owner();
        self.drag_last_target = None;
        self.drag_ghost = None;
        self.drag_insert_rect = None;
        self.drag_source_any = None;
        self.drag_source_index = None;
        // 取消同样要撤掉拖拽层，否则幽灵会留在画面上（无后续 release 来清理）。
        self.clear_drag_overlay();
        // P1-6 拖放取消同样自动清除拖放指示层；P2-8 辅助线层同清。
        self.clear_drop_indicator();
        self.clear_guide_lines();
        // 取消（Escape / 移出窗口）不改停靠位也不改厚度。
        self.dnd_layer_pending = None;
        // 取消同样清除同源预览高亮（不重排、不改结构）。
        self.clear_dnd_preview(&preview_owner);
        self.drag_source_owner = None;
        self.drag.on_cancel().map(|e| vec![e]).unwrap_or_default()
    }

    ///  OS 文件拖放：把文件绝对路径列表投递到当前光标位置命中的放置落点（`drop-target`），
    /// 派发 `@drop`（`item_data` 为换行拼接的路径文本，`item_data_any` 为 `Vec<String>` 供 downcast）。
    /// 未命中落点则忽略（外部拖放无应用内源，不产 DragEnd）。
    pub fn handle_file_drop(&mut self, x: f32, y: f32, files: Vec<String>) -> Vec<Event> {
        let Some(target) = self.hit_drop_target(x, y) else { return Vec::new(); };
        let joined = files.join("\n");
        let mut e = Event::new(EventType::Drop, target)
            .with_value(format!("{:.1},{:.1}", x, y))
            .with_item_data(joined)
            .with_item_any(Box::new(files));
        // P1-6 落点语义（与内部同源拖放同口径）：容器路径/布局/子下标/候选矩形。
        let sem = self.drop_semantics_for(target, x, y);
        e = e.with_drop_semantics(sem);
        // 外部拖放结束同样自动清除拖放指示层与辅助线层。
        self.clear_drop_indicator();
        self.clear_guide_lines();
        self.dirty_widgets.insert(target);
        vec![e]
    }

    /// 当前拖拽源组件 id（供 Overlay 层绘制幽灵影像）。
    pub fn drag_source(&self) -> Option<u64> {
        self.drag.source_id()
    }

    /// 当前命中落点组件 id（供落点高亮/插入指示线）。
    pub fn drag_target(&self) -> Option<u64> {
        self.drag_last_target
    }

    ///  抬起派发门面：按**上一次按下**登记的宿主回到同一作用域。
    /// 不能靠抬起坐标重新判定：在抽屉里按下 Slider 后拖出面板再松手，抬起点已不在子件矩形内。
    pub fn handle_mouse_release(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        self.last_pointer_pos = Some((x, y));
        // M32 手势：抬起链喂入识别器，产出 Tap/DoubleTap/LongPress/Swipe/Pan 收尾事件。
        let mut events = self.feed_gesture_up(x, y);
        let host = self.last_press_host.take();
        let scoped = match host {
            Some(h) => self.begin_host_scope(h),
            None => false,
        };
        events.extend(self.handle_mouse_release_inner(x, y, render));
        if scoped {
            self.end_host_scope();
        }
        events
    }

    /// 最后一次已知的指针位置（窗口坐标）；从未收到鼠标事件时为 `None`。
    pub fn last_pointer_position(&self) -> Option<(f32, f32)> {
        self.last_pointer_pos
    }

    /// 按指针坐标反查命中的 Tree 节点 key 与行数据快照（advice §15）。
    /// 用 `try_lock` 避免与渲染热路径抢 widget 锁；未命中或正忙时返回 `None`。
    pub fn tree_node_at_point(&self, x: f32, y: f32) -> Option<(String, Box<dyn std::any::Any + Send + Sync>)> {
        for ptr in self.widgets.values() {
            if let Ok(w) = ptr.try_lock()
                && let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                && let Some(hit) = tree.node_data_at_point(x, y)
            {
                return Some(hit);
            }
        }
        None
    }

    /// 整树重建前抓取当前鼠标会话（`clear()` 会清掉拖拽目标与悬停区域）。
    pub fn snapshot_mouse_session(&self) -> MouseSessionSnapshot {
        MouseSessionSnapshot {
            dragging_widget_id: self.dragging_widget_id,
            mouse_area_hover: self.mouse_area_hover,
            last_pointer_pos: self.last_pointer_pos,
        }
    }

    /// 整树重建后按 id 回注鼠标会话；id 已不在新树中则静默丢弃，避免悬空 id。
    pub fn restore_mouse_session(&mut self, snap: MouseSessionSnapshot) {
        if let Some(id) = snap.dragging_widget_id
            && self.widgets.contains_key(&id)
        {
            self.dragging_widget_id = Some(id);
        }
        if let Some(id) = snap.mouse_area_hover
            && self.widgets.contains_key(&id)
        {
            self.mouse_area_hover = Some(id);
        }
        if snap.last_pointer_pos.is_some() {
            self.last_pointer_pos = snap.last_pointer_pos;
        }
    }

    /// 失配收尾：窗口失焦、视图原地切换/隐藏等导致 `mouseup` 丢失时，向仍处于按下/拖拽态的
    /// MouseArea（及 Canvas）补发一次 `@mouseup`（坐标取最后一次已知指针位置；未知时取区域
    /// 左上角局部 `0,0` 的约定坐标），并复位拖拽会话。
    ///
    /// 补发**只发 @mouseup、不补 @click**（失配不是一次有效点击）；正常抬起路径已复位
    /// `is_pressed`/`is_dragging` 并清空 `dragging_widget_id`，故不会与正常抬起双发。
    /// 同时取消仍在途的 DnD 拖拽总线状态（产出 DragEnd 收尾，避免幽灵/指示线残留）。
    pub fn finish_dangling_mouse_gesture(&mut self) -> Vec<Event> {
        let mut events: Vec<Event> = Vec::new();
        // M32 手势：失配收尾同时取消在途手势会话，避免 long_fired/moved 状态残留到下一次按下。
        self.gesture.on_cancel();
        let (px, py) = self.last_pointer_pos.unwrap_or((0.0, 0.0));
        let mut handled: Vec<u64> = Vec::new();

        // ① 优先处理登记过的拖拽目标（MouseArea / Canvas）。
        if let Some(id) = self.dragging_widget_id.take()
            && let Some(widget) = self.widgets.get(&id)
                && let Ok(mut w) = widget.lock() {
                    if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                        if area.is_pressed || area.is_dragging {
                            area.is_pressed = false;
                            area.is_dragging = false;
                            let lx = px - area.x;
                            let ly = py - area.y;
                            events.push(Event::new(EventType::MouseUp, id).with_value(format!("{:.1},{:.1}", lx, ly)));
                            handled.push(id);
                        }
                    } else if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                        let lx = px - canvas.x;
                        let ly = py - canvas.y;
                        events.push(Event::new(EventType::MouseUp, id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        handled.push(id);
                    }
                }

        // ② 兜底扫描仍处于按下/拖拽态的 MouseArea（防拖拽目标已丢失但区域态仍为按下）。
        for (id, widget) in &self.widgets {
            if handled.contains(id) {
                continue;
            }
            if let Ok(mut w) = widget.lock()
                && let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                    && (area.is_pressed || area.is_dragging) {
                        area.is_pressed = false;
                        area.is_dragging = false;
                        let lx = px - area.x;
                        let ly = py - area.y;
                        events.push(Event::new(EventType::MouseUp, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    }
        }

        // 复位按下宿主与拖拽会话；在途 DnD 总线一并取消（避免拖拽层残留）。
        self.last_press_host = None;
        self.dragging_widget_id = None;
        if self.drag.source_id().is_some() {
            events.extend(self.drag_cancel_events());
        }
        // P1-6 失配收尾同样清除拖放指示层（即使 DnD 协调器已空）；P2-8 辅助线层同清。
        self.clear_drop_indicator();
        self.clear_guide_lines();
        events
    }

    fn handle_mouse_release_inner(&mut self, x: f32, y: f32, _render: &mut dyn Render) -> Vec<Event> {
        let mut events = Vec::new();
        // A2 拖拽总线：释放收尾——若内部 DnD 进行中产出 Drop（落点）+ DragEnd（源）。
        events.extend(self.drag_release_events(x, y));
        // SpeedDial 释放收尾需在循环外重注册 Overlay（循环持有 self.widgets 借用，
        // 不能中途调用 &mut self 的 register_overlay），故先收集待注册条目。
        let mut sd_reregister: Vec<OverlayEntry> = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // Canvas 鼠标交互：抬起时若当前拖拽目标为该画布 → 派发 @mouseup（画布局部坐标）
                // 并清除拖拽目标，结束一次「按下-拖拽-抬起」序列。
                if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                    && self.dragging_widget_id == Some(*id) {
                        let lx = x - canvas.x;
                        let ly = y - canvas.y;
                        events.push(Event::new(EventType::MouseUp, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        self.dragging_widget_id = None;
                    }
                // MouseArea：抬起若为该区域拖拽目标 → 派发 @mouseup（局部坐标），
                // 并按 QML onClicked 语义在「抬起点仍在区域内」时补发 @click。复位按下态、清除目标。
                if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>()
                    && self.dragging_widget_id == Some(*id) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        let inside = area.is_inside(x, y);
                        area.is_pressed = false;
                        area.is_dragging = false;
                        events.push(Event::new(EventType::MouseUp, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        if inside {
                            events.push(Event::new(EventType::Click, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                        self.dragging_widget_id = None;
                    }
                // 抬起：若为该容器拖拽目标→驱动松手吸附/回弹，清除拖拽目标。
                if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>()
                    && self.dragging_widget_id == Some(*id) {
                        if swipe.handle_mouse_release(x, y) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = None;
                    }
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && button.is_pressed {
                        button.is_pressed = false;
                        self.dirty_widgets.insert(*id);
                    }
                // 通用抬起出口：自定义组件在此复位 `:pressed` 按下态
                //（内置组件未覆写 on_mouse_release，默认 false 即零开销跳过）。
                if w.is_interactive() && w.on_mouse_release(x, y) {
                    self.dirty_widgets.insert(*id);
                }
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_dragging {
                        use crate::operation::clickable::Clickable;
                        slider.handle_mouse_release();
                        self.dirty_widgets.insert(*id);
                    }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        use crate::operation::clickable::Clickable;
                        splitter.handle_mouse_release();
                        self.dirty_widgets.insert(*id);
                        // S3：抬起派发 @change（定值）——拖拽结束后的最终比例。
                        events.push(Event::new(EventType::Change, *id).with_value(splitter.split_ratio));
                    }
                    // S1：子件抬起复位（Button 按下态 / Input·TextArea 选区拖拽 / Slider 拖拽 /
                    // Tab 页内 Code 拖选与滚动条拖拽）+ 冒泡回收
                    if splitter.has_children() {
                        let released_rects = splitter.handle_content_mouse_release(x, y);
                        events.extend(splitter.take_pending_events());
                        // 只登记抬起时真实复位了按下/选区态的子件盒为局部脏区；
                        // 无状态变化时连脏都不标，彻底消除「has_children() 恒真 → 全幅 damage」。
                        if !released_rects.is_empty() {
                            self.dirty_widgets.insert(*id);
                            for r in released_rects {
                                Self::push_dirty_region(&self.dirty_region_hints, *id, r);
                            }
                        }
                    }
                }

                // D2：Scene3D 轨道拖拽结束——复位拖拽态并清除拖拽目标
                //（残留目标会阻挡 Canvas/MouseArea/Scene3D 的后续按下判定）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_dragging {
                        s3d.end_orbit_drag();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                // D3：orbit 关闭态拾取抬起——按下与抬起均落在视口内则射线拾取，
                // 命中实体名（未命名回退下标字符串）作为 value 派发 @click（QML onClicked 语义）。
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if let Some((px, py)) = s3d.pick_press.take() {
                        let inside = s3d.width > 0.0
                            && s3d.height > 0.0
                            && x >= s3d.x
                            && x <= s3d.x + s3d.width
                            && y >= s3d.y
                            && y <= s3d.y + s3d.height;
                        if inside {
                            if let Some(name) = s3d.pick_entity_name(px, py) {
                                events.push(Event::new(EventType::Click, *id).with_value(name));
                            }
                        }
                    }
                }

                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.is_dragging() {
                        // ColorPicker：面板滑条拖拽结束，有变化则派发 @change（hex）
                        if let Some(hex) = cp.end_drag() {
                            events.push(Event::new(EventType::Change, *id).with_value(hex));
                        }
                        self.dirty_widgets.insert(*id);
                        self.overlay_dirty = true;
                    }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_dragging
                        && let Some(selected_text) = input.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        textarea.end_resize();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if textarea.is_scrollbar_dragging {
                        textarea.is_scrollbar_dragging = false;
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if textarea.is_dragging {
                        if let Some(selected_text) = textarea.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.end_col_drag() {
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if rich.is_scrollbar_dragging {
                        rich.is_scrollbar_dragging = false;
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if rich.is_dragging {
                        if let Some(selected_text) = rich.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>()
                    && list.is_scrolling() {
                        list.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                // 网格滑块拖拽的收尾（不复位会让下一次按下仍被当成拖拽中）
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>()
                    && grid.is_scrolling() {
                        grid.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                // Code：结束滚动条拖拽 / 结束原生拖动扩展选区（非空选区派发 @select， 残余）
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    if code.end_scrollbar_drag() {
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if code.is_dragging {
                        if let Some(selected_text) = code.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        } else {
                            self.dirty_widgets.insert(*id);
                        }
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>()
                    && tree.is_scrolling() {
                        tree.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 仅在真在拖拽/划选时复位并标脏；同时清除拖拽目标，否则残留目标会阻挡
                    // Canvas/MouseArea 的按下判定（它们只在 dragging_widget_id 为空时才抢按下）
                    if table.is_scrollbar_dragging() || table.is_text_pressing() {
                        table.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.handle_mouse_release();
                }
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.handle_mouse_release();
                }
                // FloatLayout：结束拖拽/缩放并吸边；吸边/尺寸变化 → 登记 Overlay 重注册（下一帧 process_overlay_reregister 全量重画）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && (fl.is_dragging || fl.is_resizing) {
                        fl.handle_mouse_release(self.window_width, self.window_height);
                        self.pending_overlay_reregister.insert(*id);
                        self.overlay_dirty = true;
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                // SpeedDial：浮层 FAB 释放收尾。
                // - 拖拽中：结束拖拽并把 FAB 夹回窗口范围，重注册 Overlay 反映新坐标。
                // - 仅待判定（纯点击，未越过阈值）：据按下瞬间的开/合态切换菜单，重注册 Overlay 并派发子项 @click。
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    if sd.is_dragging {
                        sd.end_drag(self.window_width, self.window_height);
                        sd_reregister.push(sd.create_overlay_entry(*id));
                        self.dirty_widgets.insert(*id);
                        self.overlay_dirty = true;
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    } else if sd.drag_pending {
                        match sd.release_toggle(*id) {
                            crate::component::widget::speed_dial::SpeedDialPressAction::Expand(entry) => {
                                sd_reregister.push(entry);
                            }
                            crate::component::widget::speed_dial::SpeedDialPressAction::CollapseWith(handler) => {
                                sd_reregister.push(sd.create_overlay_entry(*id));
                                self.needs_full_render = true;
                                if let Some(h) = handler {
                                    events.push(Event::new(EventType::Click, *id).with_value(h));
                                }
                            }
                            _ => {}
                        }
                        self.dirty_widgets.insert(*id);
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                }
                // TabControl: 转发 release 到内容组件（Splitter/Slider 等）；同时复位溢出滚动条滑块/分屏分隔条拖拽
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    let was_split_drag = tab.is_split_bar_dragging();
                    // 抬起前记录页内 Code 是否拖选中（handle_mouse_release 内部会复位，
                    // 拖过则必须清除拖拽目标，否则残留阻挡 Canvas/MouseArea 的按下判定）
                    let was_code_drag = tab.is_inner_code_dragging();
                    if tab.end_strip_drag() {
                        self.dirty_widgets.insert(*id);
                        if was_split_drag {
                            self.needs_full_render = true;
                        }
                        // 按下时登记过拖拽目标，抬起必须清除，否则残留会阻挡 Canvas/MouseArea 的按下判定
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    if tab.handle_mouse_release(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // 页内 Code 拖选结束——同样清除以 Tab 为目标的拖拽登记
                    if was_code_drag && self.dragging_widget_id == Some(*id) {
                        self.dragging_widget_id = None;
                    }
                    // 回收页内 Splitter 抬起定值冒泡的 @change（与 ScrollView 同款上抛）；
                    // 同时回收页内 Code 抬起冒泡的 @select（源 id = 子件 template_id）
                    events.extend(tab.take_pending_events());
                }
                // ScrollView: 结束滑块拖拽 + 转发 release 到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    scroll.viewport_height = self.window_height;
                    if scroll.handle_mouse_release(x, y) {
                        self.dirty_widgets.insert(*id);
                        // 内部组件（Table 等）或自身滑块刚结束拖拽：同样的拖拽目标必须清除
                        if self.dragging_widget_id == Some(*id) {
                            self.dragging_widget_id = None;
                        }
                    }
                    // 回收内部 Canvas 抬起冒泡的 @mouseup
                    events.extend(scroll.take_pending_events());
                }
                // Badge: 复位内部子组件（Button）的按下态
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && badge.handle_content_mouse_release() {
                        self.dirty_widgets.insert(*id);
                    }
            }
        }
        // ScrollView 内部 ColorPicker：不在顶层 widgets，经内部源映射单独结束拖拽
        // 内层源出口借用了 `&self`（作用域内恒空），故循环只收集变更、出循环再统一写回
        let cp_drag_ends: Vec<(u64, Option<String>)> = {
            let mut out = Vec::new();
            for (id, widget) in self.inner_overlay_sources() {
                if let Ok(mut w) = widget.lock()
                    && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                        && cp.is_dragging() {
                            out.push((*id, cp.end_drag()));
                        }
            }
            out
        };
        for (id, hex) in cp_drag_ends {
            if let Some(hex) = hex {
                events.push(Event::new(EventType::Change, id).with_value(hex));
            }
            self.dirty_widgets.insert(id);
            self.overlay_dirty = true;
        }
        // SpeedDial：循环收集的 Overlay 重注册，在借用释放后统一应用。
        for entry in sd_reregister {
            self.register_overlay(entry);
        }
        events
    }

    ///  拖拽派发门面：同抬起，沿用上一次按下登记的宿主作用域（不消费，拖拽会多次进入）。
    /// 作用域内子件已在主表 ⇒ 通用拖拽快路径（按 `dragging_widget_id` 直达）天然能命中它们。
    pub fn handle_mouse_drag(&mut self, x: f32, y: f32, render: &mut dyn Render) -> (bool, Vec<Event>) {
        self.last_pointer_pos = Some((x, y));
        let scoped = match self.last_press_host {
            Some(h) => self.begin_host_scope(h),
            None => false,
        };
        let result = self.handle_mouse_drag_inner(x, y, render);
        if scoped {
            self.end_host_scope();
        }
        result
    }

    fn handle_mouse_drag_inner(&mut self, x: f32, y: f32, render: &mut dyn Render) -> (bool, Vec<Event>) {
        // ColorPicker 拖拽续传：滑条按下后保持拖拽态，移动直接喂给组件
        //（内部 ColorPicker 不在顶层 widgets，快速/慢速路径均覆盖不到）
        if let Some((cp_id, widget)) = self.find_open_color_picker() {
            let dragging = widget.lock().ok()
                .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>().map(|cp| cp.is_dragging()))
                .unwrap_or(false);
            if dragging {
                if let Ok(mut w) = widget.lock()
                    && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                return (true, Vec::new());
            }
        }
        /// Overlay 操作（延迟执行，避免借用冲突）
        enum OverlayAction {
            Register(OverlayEntry),
        }
        let mut any_dragging = false;
        let mut events: Vec<Event> = Vec::new();
        let mut overlay_actions: Vec<OverlayAction> = Vec::new();
        // ScrollView 内部因拖桢滚动收起的 Select：需同步从 overlay_inner_sources 中同步移除
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();

        // A2 拖拽总线：内部 DnD 识别（独立于组件自理拖拽）。未起拖时状态机 Idle→返回空，零回归。
        {
            let dnd = self.drag_move_events(x, y);
            if !dnd.is_empty() {
                events.extend(dnd);
            }
        }

        // 快速路径：如果有缓存的拖拽 widget ID，直接定位
        if let Some(drag_id) = self.dragging_widget_id {
            if let Some(widget) = self.widgets.get(&drag_id)
                && let Ok(mut w) = widget.lock() {
                    // D2：Scene3D 轨道拖拽旋转（拖拽态必须保持；姿态有增量变化才标脏重绘）
                    #[cfg(feature = "3d")]
                    if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                        if s3d.orbit_dragging {
                            any_dragging = true;
                            if s3d.orbit_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // 拖拽：处于 Dragging 态时跟手更新偏移，需要重绘则标脏；
                    // 保持 any_dragging=true 拖拽态直至抬起清除目标。
                    if let Some(swipe) = w.as_any_mut().downcast_mut::<crate::component::widget::swipe_layout::SwipeLayout>()
                        && matches!(swipe.state, crate::component::widget::swipe_layout::SwipeState::Dragging { .. }) {
                            any_dragging = true;
                            if swipe.handle_mouse_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    // Slider
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                        && slider.is_dragging {
                            any_dragging = true;
                            use crate::operation::hoverable::Hoverable;
                            let old_key = slider.drag_key();
                            slider.handle_mouse_move(x, y);
                            // 拖动实时派发 @input（Element 语义；区间模式任一柄变化即派发并携带双值）
                            if slider.drag_key() != old_key {
                                events.push(Event::new(EventType::Input, drag_id).with_value(slider.event_value()));
                            }
                            self.dirty_widgets.insert(drag_id);
                        }
                    // Input
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                        && input.is_dragging && !input.is_disabled {
                            any_dragging = true;
                            if input.update_drag_selection(x, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    // TextArea: 滚动条拖拽 / 拖拽选区
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                        if textarea.is_resizing {
                            any_dragging = true;
                            textarea.update_resize(x, y);
                            self.dirty_widgets.insert(drag_id);
                            self.needs_full_render = true;
                        } else if textarea.is_scrollbar_dragging {
                            any_dragging = true;
                            textarea.scroll_from_drag(y, render);
                            self.dirty_widgets.insert(drag_id);
                        } else if textarea.is_dragging {
                            any_dragging = true;
                            if textarea.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // RichEditor: 滚动条拖拽 / 拖拽选区
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.table_col_drag.is_some() {
                        any_dragging = true;
                        if rich.update_col_drag(x, render) {
                            self.dirty_widgets.insert(drag_id);
                        }
                    } else if rich.is_scrollbar_dragging {
                        any_dragging = true;
                        rich.scroll_from_drag(y, render);
                        self.dirty_widgets.insert(drag_id);
                    } else if rich.is_dragging {
                            any_dragging = true;
                            if rich.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // List
                    if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>()
                        && list.is_scrolling() {
                            any_dragging = true;
                            list.handle_mouse_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        }
                    // GridView：自身滑块 1:1 拖拽
                    if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>()
                        && grid.is_scrolling() {
                            any_dragging = true;
                            grid.handle_mouse_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        }
                    // Code: 滚动条拖拽 / 拖拽选区（滚动条与 TextArea/RichEditor 同法；
                    // 选区  残余）
                    if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                        if code.is_scrollbar_dragging {
                            any_dragging = true;
                            code.scroll_from_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        } else if code.is_dragging && !code.readonly {
                            any_dragging = true;
                            if code.update_drag_selection(x, y, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Tree
                    if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>()
                        && tree.is_scrolling() {
                            any_dragging = true;
                            tree.handle_mouse_drag(y);
                            self.dirty_widgets.insert(drag_id);
                        }
                    // Table：自身滚动条拖拽 / 单元格文本划选（按下时均已登记 dragging_widget_id）
                    if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                        if table.is_scrollbar_dragging() {
                            any_dragging = true;
                            if table.handle_mouse_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        } else if table.is_text_pressing() {
                            // （用户需求「表格文本要能鼠标划选并复制」）：选区跟手扩展
                            any_dragging = true;
                            if table.handle_text_drag(x, render) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Tab：标签条溢出滚动条滑块 / 分屏分隔条拖拽 / 页内 Code 拖选跟手（按下时均已登记 dragging_widget_id）
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        if tab.is_strip_dragging() {
                            any_dragging = true;
                            // 标签条滚动仅自身重绘即可；分隔条拖拽改变两栏矩形与内层子件布局，
                            // 需整屏重绘以清掉上一帧残像（与标签页切换同处理）。
                            let split_drag = tab.is_split_bar_dragging();
                            if tab.handle_strip_drag(x, y) {
                                self.dirty_widgets.insert(drag_id);
                                if split_drag {
                                    self.needs_full_render = true;
                                }
                            }
                        } else if tab.is_inner_code_dragging() {
                            // 页内 Code 拖动扩展选区跟手（无 render，缓存几何反算；
                            // 页内件靠 Tab 整块重绘刷新，标脏容器即可）
                            any_dragging = true;
                            if tab.handle_content_mouse_move(x, y) {
                                self.dirty_widgets.insert(drag_id);
                            }
                        }
                    }
                    // Dialog
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                        && dialog.is_dragging {
                            any_dragging = true;
                            dialog.handle_mouse_move(x, y);
                            let overlay = dialog.create_overlay_entry(drag_id, self.window_width, self.window_height);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                    // FloatLayout（非模态悬浮窗：拖拽移动 / 右下角缩放跟手，经 Overlay 重注册刷新）
                    if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                        && (fl.is_dragging || fl.is_resizing) {
                            any_dragging = true;
                            fl.handle_mouse_move(x, y);
                            let overlay = fl.create_overlay_entry(drag_id, self.window_width, self.window_height);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                    // SpeedDial：浮层 FAB 拖拽。按下触发器登记待判定态后，移动经 handle_drag 判定：
                    // 越过阈值转拖拽平移本体，位移变化即重注册 Overlay（以新坐标刷新）。
                    if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>()
                        && sd.is_gesturing() {
                            any_dragging = true;
                            let so = sd.scroll_offset;
                            if sd.handle_drag(x, y + so) {
                                let overlay = sd.create_overlay_entry(drag_id);
                                overlay_actions.push(OverlayAction::Register(overlay));
                            }
                        }
                    // Splitter
                    if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                        if splitter.is_dragging {
                            any_dragging = true;
                            use crate::operation::hoverable::Hoverable;
                            let old_ratio = splitter.split_ratio;
                            splitter.handle_mouse_move(x, y);
                            // S3：拖动实时派发 @input（比例变化才发）
                            if (splitter.split_ratio - old_ratio).abs() > 1e-4 {
                                events.push(Event::new(EventType::Input, drag_id).with_value(splitter.split_ratio));
                            }
                            self.dirty_widgets.insert(drag_id);
                        } else if splitter.has_children() {
                            // S1：未拖分隔条时，子件拖拽（Slider 滑柄 / Input·TextArea 选区）转发下钻
                            if splitter.handle_content_drag(x, y, render) {
                                any_dragging = true;
                                self.dirty_widgets.insert(drag_id);
                                events.extend(splitter.take_pending_events());
                            }
                        }
                    }
                    // ScrollView: 滑块拖拽
                    if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                        if scroll.is_thumb_dragging {
                            any_dragging = true;
                            scroll.handle_thumb_drag(y);
                            self.dirty_widgets.insert(drag_id);
                            // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                            for req in scroll.take_pending_overlay() {
                                if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                    scroll_inner_unregs.push(sid);
                                }
                            }
                            // 拖拽滚动偏移变化冒泡的 @scroll 合入事件队列
                            events.extend(scroll.take_pending_events());
                            // #14：ScrollView 内嵌 Html 跟随拖拽滚动平移
                            Self::update_html_overlay_for_scroll(&*scroll);
                            Self::update_video_overlay_for_scroll(&*scroll);
                        } else if scroll.is_thumb_dragging_x {
                            any_dragging = true;
                            scroll.handle_thumb_drag_x(x);
                            self.dirty_widgets.insert(drag_id);
                            // 采捕内部 Select 因横向滚动强制收起后冒泡的 Unregister 请求
                            for req in scroll.take_pending_overlay() {
                                if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                    scroll_inner_unregs.push(sid);
                                }
                            }
                            events.extend(scroll.take_pending_events());
                            // #14：横向滚动后更新 Html 叠加层
                            Self::update_html_overlay_for_scroll(&*scroll);
                            Self::update_video_overlay_for_scroll(&*scroll);
                        } else {
                            // 内部 Slider/Splitter 拖拽（内部组件由 ScrollView 持有，不在顶层 widgets 中）
                            let (inner_dragging, inputs) = scroll.handle_content_drag(x, y, render);
                            if inner_dragging {
                                any_dragging = true;
                                self.dirty_widgets.insert(drag_id);
                                for (tid, val) in inputs {
                                    events.push(Event::new(EventType::Input, tid).with_value(val));
                                }
                            }
                            // 回收内部 Canvas 拖拽冒泡的 @mousedrag
                            events.extend(scroll.take_pending_events());
                        }
                    }
                    // Canvas 鼠标交互：拖拽目标已登记为画布 → 派发 @mousedrag（画布局部坐标），
                    // 置 any_dragging=true 保持拖拽态，直至抬起清除目标。
                    if let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>() {
                        // 拖拽态必须保持（即使本采样点被节流丢弃），直到抬起清除目标。
                        any_dragging = true;
                        let throttle = canvas.event_throttle_ms;
                        let lx = x - canvas.x;
                        let ly = y - canvas.y;
                        // 前缘节流：throttle=0 立即派发；否则距上次派发不足间隔的采样点丢弃（首个立即派发）。
                        let dispatch = if throttle == 0 {
                            true
                        } else {
                            let now = crate::common::time_compat::Instant::now();
                            match self.canvas_event_last_at.get(&drag_id) {
                                Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                                None => true,
                            }
                        };
                        if dispatch {
                            self.canvas_event_last_at.insert(drag_id, crate::common::time_compat::Instant::now());
                            events.push(Event::new(EventType::MouseDrag, drag_id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                    }
                    // MouseArea 拖拽：拖拽目标为区域 → 派发 @mousedrag（区域局部坐标），
                    // 前缘节流（复用 canvas_event_last_at 时间戳表，按 id 区分），拖拽态恒保持至抬起。
                    if let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                        any_dragging = true;
                        area.is_dragging = true;
                        let throttle = area.event_throttle_ms;
                        let lx = x - area.x;
                        let ly = y - area.y;
                        let dispatch = if throttle == 0 {
                            true
                        } else {
                            let now = crate::common::time_compat::Instant::now();
                            match self.canvas_event_last_at.get(&drag_id) {
                                Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                                None => true,
                            }
                        };
                        if dispatch {
                            self.canvas_event_last_at.insert(drag_id, crate::common::time_compat::Instant::now());
                            events.push(Event::new(EventType::MouseDrag, drag_id).with_value(format!("{:.1},{:.1}", lx, ly)));
                        }
                    }
                }
            // 如果拖拽已结束，清除缓存
            if !any_dragging {
                self.dragging_widget_id = None;
            }
            // 延迟执行 Overlay 操作
            for action in overlay_actions {
                match action {
                    OverlayAction::Register(entry) => self.register_overlay(entry),
                }
            }
            for sid in scroll_inner_unregs {
                self.overlay_inner_sources.remove(&sid);
                self.unregister_overlay(sid);
            }
            return (any_dragging, events);
        }

        // 慢速路径：没有缓存，遍历所有 widget 查找拖拽中的组件
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                    && slider.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_key = slider.drag_key();
                        slider.handle_mouse_move(x, y);
                        // 拖动实时派发 @input（Element 语义；区间模式任一柄变化即派发并携带双值）
                        if slider.drag_key() != old_key {
                            events.push(Event::new(EventType::Input, *id).with_value(slider.event_value()));
                        }
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_dragging {
                        any_dragging = true;
                        if input.update_drag_selection(x, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_resizing {
                        any_dragging = true;
                        textarea.update_resize(x, y);
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        self.dragging_widget_id = Some(*id);
                    } else if textarea.is_scrollbar_dragging {
                        any_dragging = true;
                        textarea.scroll_from_drag(y, render);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if textarea.is_dragging {
                        any_dragging = true;
                        if textarea.update_drag_selection(x, y, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_scrollbar_dragging {
                        any_dragging = true;
                        rich.scroll_from_drag(y, render);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if rich.is_dragging {
                        any_dragging = true;
                        if rich.update_drag_selection(x, y, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>()
                    && list.is_scrolling() {
                        any_dragging = true;
                        list.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                // GridView：慢速路径同款滑块拖拽 + 补登记拖拽目标
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>()
                    && grid.is_scrolling() {
                        any_dragging = true;
                        grid.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>()
                    && tree.is_scrolling() {
                        any_dragging = true;
                        tree.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_scrollbar_dragging() {
                        any_dragging = true;
                        if table.handle_mouse_drag(x, y) {
                            self.dirty_widgets.insert(*id);
                        }
                        // 首次移动若未在按下时登记目标（如按下后窗口重建），补登记以保持拖拽连贯
                        self.dragging_widget_id = Some(*id);
                    } else if table.is_text_pressing() {
                        // 单元格文本划选跟手（慢速路径同款，并补登记拖拽目标）
                        any_dragging = true;
                        if table.handle_text_drag(x, render) {
                            self.dirty_widgets.insert(*id);
                        }
                        self.dragging_widget_id = Some(*id);
                    }
                }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                    && dialog.is_dragging {
                        any_dragging = true;
                        dialog.handle_mouse_move(x, y);
                        let overlay = dialog.create_overlay_entry(*id, self.window_width, self.window_height);
                        overlay_actions.push(OverlayAction::Register(overlay));
                        self.dragging_widget_id = Some(*id);
                    }
                // FloatLayout（非模态悬浮窗慢速路径：首次拖拽/缩放移动时补登记拖拽目标）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && (fl.is_dragging || fl.is_resizing) {
                        any_dragging = true;
                        fl.handle_mouse_move(x, y);
                        let overlay = fl.create_overlay_entry(*id, self.window_width, self.window_height);
                        overlay_actions.push(OverlayAction::Register(overlay));
                        self.dragging_widget_id = Some(*id);
                    }
                // SpeedDial（浮层 FAB 慢速路径：按下触发器后的首次移动，判定拖动并补登记拖拽目标）
                if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>()
                    && sd.is_gesturing() {
                        any_dragging = true;
                        let so = sd.scroll_offset;
                        if sd.handle_drag(x, y + so) {
                            let overlay = sd.create_overlay_entry(*id);
                            overlay_actions.push(OverlayAction::Register(overlay));
                        }
                        self.dragging_widget_id = Some(*id);
                    }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    if splitter.is_dragging {
                        any_dragging = true;
                        use crate::operation::hoverable::Hoverable;
                        let old_ratio = splitter.split_ratio;
                        splitter.handle_mouse_move(x, y);
                        // S3：拖动实时派发 @input（比例变化才发，慢速路径）
                        if (splitter.split_ratio - old_ratio).abs() > 1e-4 {
                            events.push(Event::new(EventType::Input, *id).with_value(splitter.split_ratio));
                        }
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                    } else if splitter.has_children() {
                        // S1：子件拖拽转发（慢速路径）
                        if splitter.handle_content_drag(x, y, render) {
                            any_dragging = true;
                            self.dirty_widgets.insert(*id);
                            self.dragging_widget_id = Some(*id);
                            events.extend(splitter.take_pending_events());
                        }
                    }
                }
                // ScrollView: 滑块拖拽
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    if scroll.is_thumb_dragging {
                        any_dragging = true;
                        scroll.handle_thumb_drag(y);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                        // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        // 拖拽滚动偏移变化冒泡的 @scroll 合入事件队列
                        events.extend(scroll.take_pending_events());
                        // #14：慢速路径 thumb drag 后更新 Html 叠加层
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    } else if scroll.is_thumb_dragging_x {
                        any_dragging = true;
                        scroll.handle_thumb_drag_x(x);
                        self.dirty_widgets.insert(*id);
                        self.dragging_widget_id = Some(*id);
                        // 采捕内部 Select 因横向滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        events.extend(scroll.take_pending_events());
                        // #14：横向滚动后更新 Html 叠加层（慢速路径）
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    } else {
                        // 内部 Slider/Splitter 拖拽：转发给 ScrollView，实时重绘并冒泡 @input
                        let (inner_dragging, inputs) = scroll.handle_content_drag(x, y, render);
                        if inner_dragging {
                            any_dragging = true;
                            self.dirty_widgets.insert(*id);
                            self.dragging_widget_id = Some(*id);
                            for (tid, val) in inputs {
                                events.push(Event::new(EventType::Input, tid).with_value(val));
                            }
                        }
                        // 回收内部 Canvas 拖拽冒泡的 @mousedrag
                        events.extend(scroll.take_pending_events());
                    }
                }
            }
        }
        // 延迟执行 Overlay 操作
        for action in overlay_actions {
            match action {
                OverlayAction::Register(entry) => self.register_overlay(entry),
            }
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        // Canvas hover：无任何组件处于拖拽态时（纯光标移动），命中顶层画布矩形即派发 @mousemove
        // （值为画布局部坐标 "x,y"），供应用层实现光标准星 / 实时读数等悬停交互。与 @mousedrag
        // 不同，hover 不登记拖拽目标、不置拖拽态；Canvas 组件本身保持无状态。
        if !any_dragging {
            for (id, widget) in &self.widgets {
                let hit = if let Ok(w) = widget.lock() {
                    w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                        .filter(|c| x >= c.x && x <= c.x + c.width && y >= c.y && y <= c.y + c.height)
                        .map(|c| (x - c.x, y - c.y, c.event_throttle_ms))
                } else {
                    None
                };
                if let Some((lx, ly, throttle)) = hit {
                    // hover @mousemove 前缘节流（与 @mousedrag 同策略，共用时间戳表）：throttle=0 立即派发，
                    // 否则距上次派发不足间隔的移动点丢弃。hover 无“抬起终值”事件，故限频确会丢弃中间读数。
                    let dispatch = if throttle == 0 {
                        true
                    } else {
                        let now = crate::common::time_compat::Instant::now();
                        match self.canvas_event_last_at.get(id) {
                            Some(prev) => now.duration_since(*prev).as_millis() as u64 >= throttle,
                            None => true,
                        }
                    };
                    if dispatch {
                        self.canvas_event_last_at.insert(*id, crate::common::time_compat::Instant::now());
                        events.push(Event::new(EventType::MouseMove, *id).with_value(format!("{:.1},{:.1}", lx, ly)));
                    }
                    break;
                }
            }

            // MouseArea hover（仿 QML containsMouse 状态机）：纯光标移动时，找出当前命中的
            // hover-enabled 区域，据此派发 @mouseenter/@mouseleave（进入/离开转换）与
            // @mousemove（位置变化，前缘节流）。无命中则对上一区域补发 @mouseleave。
            let mut now_hover: Option<u64> = None;
            let mut now_local: Option<(f32, f32)> = None;
            let mut now_throttle: u64 = 0;
            for (id, widget) in &self.widgets {
                if let Ok(mut w) = widget.lock()
                    && let Some(area) = w.as_any_mut().downcast_mut::<crate::component::widget::mouse_area::MouseArea>() {
                        if !area.hover_active() {
                            continue;
                        }
                        if let Some((lx, ly)) = area.try_hover(x, y) {
                            now_hover = Some(*id);
                            now_local = Some((lx, ly));
                            now_throttle = area.event_throttle_ms;
                        } else {
                            area.contains_mouse = false;
                        }
                    }
            }
            if now_hover != self.mouse_area_hover {
                if let Some(prev) = self.mouse_area_hover {
                    events.push(Event::new(EventType::MouseLeave, prev));
                }
                if let Some(cur) = now_hover {
                    events.push(Event::new(EventType::MouseEnter, cur));
                }
                self.mouse_area_hover = now_hover;
            }
            if let (Some(cur), Some((lx, ly))) = (now_hover, now_local) {
                let dispatch = if now_throttle == 0 {
                    true
                } else {
                    let now = crate::common::time_compat::Instant::now();
                    match self.canvas_event_last_at.get(&cur) {
                        Some(prev) => now.duration_since(*prev).as_millis() as u64 >= now_throttle,
                        None => true,
                    }
                };
                if dispatch {
                    self.canvas_event_last_at.insert(cur, crate::common::time_compat::Instant::now());
                    events.push(Event::new(EventType::MouseMove, cur).with_value(format!("{:.1},{:.1}", lx, ly)));
                }
            }
        }
        (any_dragging, events)
    }

    ///  悬停派发门面：**双趟**跑。
    ///
    /// 第一趟原样跑（不作用域）：它担着「有模态 Overlay 时清除基础层全部 hover」这段专用逻辑
    /// （单趟换表就跑不到基础层，旧高亮会永久留在抽屉背面的内容上）。
    /// 第二趟在作用域里跑：子件此刻才在主表，通用 hover 循环能点亮它们（含光标形状自述）。
    /// 两趟不互相重复：第一趟里子件不在主表、通用循环够不到；第二趟里宿主自身条目透明。
    pub fn handle_mouse_move(&mut self, x: f32, y: f32) -> Vec<Event> {
        self.last_pointer_pos = Some((x, y));
        // M32 手势：移动链喂入识别器（仅会话中且 opt-in 时产出，空表零开销）。
        let mut events = self.feed_gesture_move(x, y);
        events.extend(self.handle_mouse_move_inner(x, y));
        if let Some(host) = self.scope_host_at(x, y, false)
            && self.begin_host_scope(host) {
                events.extend(self.handle_mouse_move_inner(x, y));
                self.end_host_scope();
            }
        events
    }

    fn handle_mouse_move_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        // 内容宿主（Tab/ScrollView/Splitter/Dialog）的子件在移动/拖拽中冒泡的语义事件
        //（@input/@change）经返回值上交，由 app.rs 与拖拽事件同路派发。
        let mut events: Vec<Event> = Vec::new();
        // 光标意图每轮先清零，由命中循环里自述 `cursor_shape` 的组件填上；
        // 各早退分支（模态 Overlay / ColorPicker 拖拽续传）保持 None = 回落系统默认光标。
        self.cursor_shape = None;
        // ColorPicker 拖拽续传：面板滑条按下后鼠标可能移出 Overlay bounds，
        // 若仍在拖拽则直接把移动喂给组件并提前返回，绕过下方
        // mouse_in_overlay / has_blocking_overlay 等早退分支
        if let Some((cp_id, widget)) = self.find_open_color_picker() {
            let dragging = widget.lock().ok()
                .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::color_picker::ColorPicker>().map(|cp| cp.is_dragging()))
                .unwrap_or(false);
            if dragging {
                if let Ok(mut w) = widget.lock()
                    && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                return events;
            }
        }
        // 如果有模态 overlay（如 Dialog），只处理 overlay 内的鼠标移动
        let has_modal_overlay = self.overlay_entries.iter().any(|entry| {
            // 双趟的第二趟（作用域内）：宿主自身条目不算模态遮挡，否则本分支会抢在
            // 通用 hover 循环前 return，抽屉里的子件永远亮不起来。
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            // 模态 overlay 的 click_fn 对整个窗口返回 true
            (entry.click_fn)(0.0, 0.0) && (entry.click_fn)(f32::MAX, f32::MAX)
        });

        if has_modal_overlay {
            // 模态遮挡：底层 Code 悬浮说明卡必须一并收起，避免漂在弹窗上方。
            self.dismiss_code_hovers();
            // 模态 overlay 存在时，只更新 Dialog/Popup 的 hover 状态
            for (id, widget) in &self.widgets {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                        && dialog.is_visible {
                            let was_hovered = dialog.is_hovered;
                            dialog.handle_mouse_move(x, y);
                            if was_hovered != dialog.is_hovered {
                                need_dirty = true;
                            }
                        }
                    if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>()
                        && drawer.is_visible {
                            let was_hovered = drawer.is_hovered;
                            drawer.handle_mouse_move(x, y);
                            if was_hovered != drawer.is_hovered {
                                need_dirty = true;
                            }
                        }
                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>()
                        && popup.is_visible {
                            let was_hovered = popup.is_hovered;
                            popup.handle_mouse_move(x, y);
                            if was_hovered != popup.is_hovered {
                                need_dirty = true;
                            }
                        }
                    // 清除基础层组件的 hover 状态（鼠标被模态 overlay 拦截）
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                        && input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                        && textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                        && (rich.is_hovered || rich.toolbar_hot.is_some()) {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                        && slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                        && pg.clear_hover() {
                            need_dirty = true;
                        }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                        && cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>()
                        && ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                        && ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    // Dropdown 悬停复位。旧臂只在「未展开」时清 `is_hovered`，而本分支
                    // 早于基础层 `return`，展开中移出面板的 dropdown 永远收不到「已离开」⇒
                    // 高亮行黏在最后一项上。改由其自身复位（只动视觉态，不驱动 hover 防抖）。
                    if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        let (base_changed, panel_changed) = dd.sync_hover_outside_panel(x, y);
                        if base_changed {
                            need_dirty = true;
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }
            return events;
        }

        // 顶层 MenuBar「滑过即展开」：早于 mouse_in_overlay / has_blocking_overlay 分支执行，
        // 使菜单已展开时滑过相邻顶级菜单（其不在下拉面板 bounds 内）仍能切换、指针离开
        // 菜单栏与面板时收起。Modal overlay 存在时已在上方分支 return，故不会误触。
        // 循环持有 self.widgets 借用，仅收集动作，循环后统一应用 Overlay 注册/注销。
        {
            let mut mb_actions: Vec<(u64, Option<OverlayEntry>, bool)> = Vec::new();
            for (id, widget) in &self.widgets {
                if let Ok(mut w) = widget.lock()
                    && let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        menu_bar.scroll_offset = 0.0;
                        let (base_changed, panel_changed, action) = menu_bar.handle_mouse_move(x, y, *id);
                        if base_changed {
                            self.dirty_widgets.insert(*id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                        match action {
                            crate::component::widget::menu_bar::MenuBarHoverAction::Register(entry) => {
                                mb_actions.push((*id, Some(entry), false));
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::Unregister => {
                                mb_actions.push((*id, None, true));
                            }
                            crate::component::widget::menu_bar::MenuBarHoverAction::None => {}
                        }
                    }
            }
            for (id, register, unregister) in mb_actions {
                if let Some(entry) = register {
                    self.register_overlay(entry);
                }
                if unregister {
                    self.unregister_overlay(id);
                    // 顶层件：收起走「移除→恢复背景」半增量分支（与点击收起路径一致）。
                    // 显式标脏兜底——卸载帧 hover 态可能已先行复位，base_changed 未必为真。
                    self.dirty_widgets.insert(id);
                }
            }
        }

        // 检查鼠标是否在 overlay 区域内，如果是则不传播到基础层
        let mouse_in_overlay = self.overlay_entries.iter().any(|entry| {
            // Tooltip 气泡对悬停穿透：不短路鼠标移动，基础层继续正常处理 hover
            //（否则光标离开目标区后气泡永远无法注销）
            if self.is_tooltip_overlay(entry.source_id) {
                return false;
            }
            // 作用域内宿主自身条目透明（Drawer bounds 全窗，不跳过则子件拿不到 hover）
            if self.is_scope_host(entry.source_id) {
                return false;
            }
            // 拖拽幽灵层透明：它出现时拖拽正在进行，短路本次移动就等于此后
            // mousedrag 不再派发、落点高亮与插入线永远停在原地。
            if is_drag_ghost_overlay(entry.source_id) {
                return false;
            }
            // 拖放指示层透明：指示线/ghost 候选框为装饰图形，不得拦截基础层悬停/拖拽。
            if is_drop_indicator_overlay(entry.source_id) {
                return false;
            }
            // P2-8 辅助线层透明：不得拦截基础层悬停/拖拽。
            if is_guide_lines_overlay(entry.source_id) {
                return false;
            }
            let (bx, by, bw, bh) = entry.bounds;
            x >= bx && x <= bx + bw && y >= by && y <= by + bh
        });

        if mouse_in_overlay {
            // 鼠标进入浮层：收起底层 Code 悬浮说明，防止说明卡盖在浮层之上。
            self.dismiss_code_hovers();
            // 鼠标在 overlay 区域内，只处理 overlay 相关组件的 hover（含内部 Select）
            if let Some((select_id, widget)) = self.find_expanded_select()
                && let Ok(mut w) = widget.lock()
                    && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = select.is_hovered;
                        let was_hovered_index = select.get_hovered_index();
                        // 屏幕坐标换算为内容坐标（内部 Select 需加回滚动偏移）
                        let so = select.scroll_offset;
                        select.handle_mouse_move(x, y + so);
                        let is_hovered = select.is_hovered;
                        let is_hovered_index = select.get_hovered_index();
                        if was_hovered != is_hovered {
                            self.dirty_widgets.insert(select_id);
                        }
                        if was_hovered_index != is_hovered_index {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 Dropdown 面板 hover。旧实现在**所有**鼠标移动路径上都没有 Dropdown 臂
            // ⇒ 面板项恒不高亮、`trigger: "hover"` 的 150ms 防抖永远走不到（面板永不展开）、
            // `is_hovered` 恒 false。此处经 Overlay 早退分支接入，并注入视口供贴屏翻转（X1）。
            if let Some((dd_id, widget)) = self.find_expanded_dropdown()
                && let Ok(mut w) = widget.lock()
                    && let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        use crate::operation::hoverable::Hoverable;
                        self.sync_dropdown_viewport(dd);
                        let rect_before = dd.panel_rect();
                        let was_hovered = dd.is_hovered;
                        let was_index = dd.hovered_index_snapshot();
                        let was_expanded = dd.is_expanded;
                        // 屏幕坐标 -> 内容坐标（内嵌 ScrollView 的 Dropdown 需加回滚动偏移，与点击路径同口径）
                        let so = dd.scroll_offset;
                        dd.handle_mouse_move(x, y + so);
                        let rect_changed = rect_before != dd.panel_rect();
                        let collapse = was_expanded && !dd.is_expanded;
                        if was_hovered != dd.is_hovered {
                            self.dirty_widgets.insert(dd_id);
                        }
                        if was_index != dd.hovered_index_snapshot() {
                            self.overlay_dirty = true;
                        }
                        if let Some(vis) = dd.take_pending_visible_change() {
                            events.push(Event::new(EventType::VisibleChange, dd_id)
                                .with_value(if vis { "true" } else { "false" }));
                        }
                        if collapse {
                            // hover 触发模式下移出触发器与面板 150ms 后收起：注销 Overlay。
                            // 顶层件走「移除→恢复背景」半增量分支（与 Select 收起同口径），
                            // 触发器视觉态由本帧脏重画覆盖；内部件不在脏区体系，仍须全量刷新。
                            self.unregister_overlay(dd_id);
                            if self.widgets.contains_key(&dd_id) {
                                self.dirty_widgets.insert(dd_id);
                            } else {
                                self.overlay_inner_sources.remove(&dd_id);
                                self.needs_full_render = true;
                            }
                        } else if rect_changed {
                            // 视口首次生效导致翻转/夹取：按新 bounds 重注册，否则面板会露在旧拦截区之外
                            self.register_overlay(dd.create_overlay_entry(dd_id));
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 DatePicker 面板 hover（单元格/月份按钮变化只重绘 Overlay 层）
            if let Some((dp_id, widget)) = self.find_expanded_date_picker()
                && let Ok(mut w) = widget.lock()
                    && let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                        let (base_changed, panel_changed) = datepicker.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(dp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 ColorPicker：面板 hover/拖拽更新只重绘 Overlay 层
            if let Some((cp_id, widget)) = self.find_open_color_picker()
                && let Ok(mut w) = widget.lock()
                    && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                        let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(cp_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 Cascader：面板行 hover 更新只重绘 Overlay 层
            if let Some((ca_id, widget)) = self.find_open_cascader()
                && let Ok(mut w) = widget.lock()
                    && let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                        let (base_changed, panel_changed) = ca.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(ca_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 TreeSelect：面板行 hover 更新只重绘 Overlay 层
            if let Some((ts_id, widget)) = self.find_open_tree_select()
                && let Ok(mut w) = widget.lock()
                    && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        let (base_changed, panel_changed) = ts.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(ts_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 MenuBar：顶级菜单悬停 + 下拉项悬停（下拉项变化只重绘 Overlay 层）
            if let Some((mb_id, widget)) = self.find_expanded_menu_bar()
                && let Ok(mut w) = widget.lock()
                    && let Some(menu_bar) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                        let (base_changed, panel_changed, _action) = menu_bar.handle_mouse_move(x, y, mb_id);
                        if base_changed {
                            self.dirty_widgets.insert(mb_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 展开的 SpeedDial：子项悬停高亮（悬停变化只重绘 Overlay 层，不重注册）
            if let Some((sd_id, widget)) = self.find_expanded_speed_dial()
                && let Ok(mut w) = widget.lock()
                    && let Some(speed_dial) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                        let (base_changed, panel_changed) = speed_dial.handle_mouse_move(x, y);
                        if base_changed {
                            self.dirty_widgets.insert(sd_id);
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }

            // 打开的上下文菜单（ContextMenu）：菜单项悬停高亮 + 级联子菜单展开。
            // 悬停/展开路径变化时以新 bounds 重注册 Overlay（子面板可能超出原并集矩形）。
            {
                let mut menu_refresh: Vec<u64> = Vec::new();
                for (pid, widget) in &self.widgets {
                    if let Ok(w) = widget.lock()
                        && let Some(menu) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>()
                            && menu.is_visible && !menu.items.is_empty()
                                && menu.update_menu_hover(x, y, self.window_width, self.window_height) {
                                menu_refresh.push(*pid);
                            }
                }
                // 仅当确有 ContextMenu 需要刷新时才标脏并重注册，避免常驻 FAB 每次悬停
                // 移动都强制走 Overlay 整屏重合成路径造成高频抖动。
                if !menu_refresh.is_empty() {
                    for pid in menu_refresh {
                        let entry = {
                            match self.widgets.get(&pid) {
                                Some(widget) => {
                                    if let Ok(w) = widget.lock() {
                                        w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>()
                                            .map(|m| m.create_overlay_entry(pid, self.window_width, self.window_height))
                                    } else { None }
                                }
                                None => None,
                            }
                        };
                        if let Some(e) = entry {
                            self.register_overlay(e);
                        }
                    }
                    self.overlay_dirty = true;
                }
            }

            // 鼠标在 overlay 区域内，清除所有基础层组件的 hover 状态
            for (id, widget) in &self.widgets {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                        && input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                        && textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                        && (rich.is_hovered || rich.toolbar_hot.is_some()) {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                        && slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0); // 移出区域
                            need_dirty = true;
                        }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                        && pg.clear_hover() {
                            need_dirty = true;
                        }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                        && cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>()
                        && ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                        && ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    // 本分支的鼠标**在浮层 bounds 内**，展开面板的高亮行已由上方
                    // `find_expanded_dropdown` 臂按面板矩形算好，这里只补触发器悬停态复位
                    // （未展开时才动，否则会把刚算出的高亮行擦掉）。
                    if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>()
                        && dd.is_hovered && !dd.is_expanded {
                            dd.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }

            return events;
        }

        // overlay 刚移除后，跳过基础层 hover 处理，避免鼠标在原 overlay 区域触发误 hover
        if self.skip_next_base_hover {
            self.skip_next_base_hover = false;
            return events;
        }

        // 如果有非模态 overlay 存在（如 Select 展开），清除基础层组件的 hover 状态
        // 避免鼠标在非 overlay 区域移动时给基础层组件设置 hover。
        // Tooltip 气泡 Overlay 除外：它必须保持悬停穿透，否则气泡永不能注销。
        if self.has_blocking_overlay() && !has_modal_overlay {
            for (id, widget) in &self.widgets {
                let mut need_dirty = false;
                if let Ok(mut w) = widget.lock() {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                        && input.is_hovered {
                            input.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                        && textarea.is_hovered {
                            textarea.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                        && (rich.is_hovered || rich.toolbar_hot.is_some()) {
                            rich.is_hovered = false;
                            rich.toolbar_hot = None;
                            need_dirty = true;
                        }
                    if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                        && button.is_hovered {
                            button.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>()
                        && slider.is_hovered {
                            use crate::operation::hoverable::Hoverable;
                            slider.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                        && pg.clear_hover() {
                            need_dirty = true;
                        }
                    if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                        && cp.is_hovered && !cp.is_expanded {
                            cp.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>()
                        && ca.is_hovered && !ca.is_expanded {
                            ca.is_hovered = false;
                            need_dirty = true;
                        }
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                        && ts.is_hovered && !ts.is_expanded {
                            ts.is_hovered = false;
                            need_dirty = true;
                        }
                    // Dropdown 悬停复位。旧臂只在「未展开」时清 `is_hovered`，而本分支
                    // 早于基础层 `return`，展开中移出面板的 dropdown 永远收不到「已离开」⇒
                    // 高亮行黏在最后一项上。改由其自身复位（只动视觉态，不驱动 hover 防抖）。
                    if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        let (base_changed, panel_changed) = dd.sync_hover_outside_panel(x, y);
                        if base_changed {
                            need_dirty = true;
                        }
                        if panel_changed {
                            self.overlay_dirty = true;
                        }
                    }
                    if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        use crate::operation::hoverable::Hoverable;
                        if tab.is_hovered() {
                            tab.handle_mouse_move(-1.0, -1.0);
                            need_dirty = true;
                        }
                    }
                }
                if need_dirty {
                    self.dirty_widgets.insert(*id);
                }
            }
            return events;
        }

        // 仅遍历"需要处理鼠标事件"的组件（懒缓存），跳过 Image/Divider 等无鼠标逻辑的组件，
        // 将每次鼠标移动的遍历与 downcast 开销从 O(全部widget) 降到 O(可交互widget)。
        // 收集 ScrollView 内部冒泡的 Overlay 请求（Tooltip 气泡注册/注销等）延迟到循环外
        // 应用（循环持有 self.widgets 借用，不能直接调 self.register_overlay）。
        let mut scroll_inner_regs: Vec<(u64, Option<WidgetPtr>, OverlayEntry)> = Vec::new();
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // 本轮光标形状（首个表态的组件生效；同一时刻只可能有一个组件处于悬停）。
        let mut cursor: Option<crate::operation::cursor::CursorShape> = None;
        // 本轮光标命中的顶层 Tooltip id（供循环后与 base_tooltip_hover 比较做注册/注销跃变）。
        let mut now_tooltip: Option<u64> = None;
        let mouse_ids = self.mouse_handled_ids();
        for id in &mouse_ids {
            if let Some(widget) = self.widgets.get(id)
            && let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    let was_hovered = input.is_hovered;
                    let (wx, wy) = (input.x, input.y);
                    let (ww, wh) = (input.width, input.height);
                    let is_hovered = !input.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        input.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let was_hovered = textarea.is_hovered;
                    let (wx, wy) = textarea.get_position();
                    let (ww, wh) = textarea.get_size();
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    if was_hovered != is_hovered {
                        textarea.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    let was_hovered = rich.is_hovered;
                    let (wx, wy) = rich.get_position();
                    let (ww, wh) = rich.get_size();
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    let hot = if is_hovered { rich.toolbar_hit(x, y) } else { None };
                    let hot_changed = rich.toolbar_hot != hot;
                    let grid_before = rich.table_grid_hot;
                    if rich.menu_open() { rich.update_menu_hot(x, y); }
                    if was_hovered != is_hovered || hot_changed || rich.table_grid_hot != grid_before {
                        rich.is_hovered = is_hovered;
                        rich.toolbar_hot = hot;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(slider) = w.as_any_mut().downcast_mut::<crate::component::widget::slider::Slider>() {
                    let was_hovered = slider.is_hovered;
                    use crate::operation::hoverable::Hoverable;
                    slider.handle_mouse_move(x, y);
                    if was_hovered != slider.is_hovered || slider.is_dragging {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let was_hovered = splitter.is_hovered;
                    use crate::operation::hoverable::Hoverable;
                    splitter.handle_mouse_move(x, y);
                    if was_hovered != splitter.is_hovered || splitter.is_dragging {
                        self.dirty_widgets.insert(*id);
                    }
                    // 通用悬浮说明下钻面板内 Code（含嵌套 Splitter），仅换词/显隐跃变才标脏宿主。
                    if splitter.handle_content_code_hover(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // 通用单元格 Tooltip 下钻面板内 Table（含嵌套 Splitter）：
                    // 悬停行/列或截断文本浮层跃变时标脏宿主重绘。
                    if splitter.handle_content_table_hover(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // 回收嵌套层/面板内子件移动中冒泡的 @input（内层条拖拽走本路径）
                    events.extend(splitter.take_pending_events());
                }

                if let Some(calendar) = w.as_any_mut().downcast_mut::<crate::component::widget::calendar::Calendar>() {
                    let old_hovered = calendar.hovered_cell;
                    calendar.handle_mouse_move(x, y);
                    if old_hovered != calendar.hovered_cell {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(carousel) = w.as_any_mut().downcast_mut::<crate::component::widget::carousel::Carousel>() {
                    let old_hover_prev = carousel.hover_prev;
                    let old_hover_next = carousel.hover_next;
                    let old_hover_dot = carousel.hover_dot;
                    carousel.handle_mouse_move(x, y);
                    if old_hover_prev != carousel.hover_prev || old_hover_next != carousel.hover_next || old_hover_dot != carousel.hover_dot {
                        self.dirty_widgets.insert(*id);
                    }
                }

                // Pagination hover 高亮：卡片背景不透明自覆盖，增量重绘无残影风险
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.handle_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }

                if let Some(datepicker) = w.as_any_mut().downcast_mut::<crate::component::widget::date_picker::DatePicker>() {
                    let (base_changed, panel_changed) = datepicker.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // ColorPicker 色块 hover（面板内交互经 Overlay 分支/拖拽续传处理）
                if let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    let (base_changed, panel_changed) = cp.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // Cascader 输入框 hover（面板内交互经 Overlay 分支处理）
                if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    let (base_changed, panel_changed) = ca.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // TreeSelect 输入框 hover（面板内交互经 Overlay 分支处理）
                if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    let (base_changed, panel_changed) = ts.handle_mouse_move(x, y);
                    if base_changed {
                        self.dirty_widgets.insert(*id);
                    }
                    if panel_changed {
                        self.overlay_dirty = true;
                    }
                }

                // Dropdown 触发器 hover + `trigger: "hover"` 防抖展开 + 面板内 hover 索引。
                // 旧实现在鼠标移动的两条路径上都没有 Dropdown 臂 ⇒ 悬停既不展开也不高亮，
                // 文档承诺的 hover 触发一直是空承诺。展开/收起的 Overlay 增删与 Tooltip 同构：
                // 循环持有 `self.widgets` 借用，只能收集后延迟到循环外应用。
                if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                    use crate::operation::hoverable::Hoverable;
                    self.sync_dropdown_viewport(dd);
                    let was_hovered = dd.is_hovered;
                    let was_index = dd.hovered_index_snapshot();
                    let was_expanded = dd.is_expanded;
                    dd.handle_mouse_move(x, y + dd.scroll_offset);
                    if was_hovered != dd.is_hovered {
                        self.dirty_widgets.insert(*id);
                    }
                    if was_index != dd.hovered_index_snapshot() {
                        self.overlay_dirty = true;
                    }
                    if !was_expanded && dd.is_expanded {
                        let entry = dd.create_overlay_entry(*id);
                        scroll_inner_regs.push((*id, None, entry));
                    } else if was_expanded && !dd.is_expanded {
                        scroll_inner_unregs.push(*id);
                        // 顶层件：收起走「移除→恢复背景」半增量分支（与点击收起路径一致），
                        // 触发器视觉态由本帧脏重画覆盖（显式标脏兜底：收起帧 hover 可能未变）。
                        self.dirty_widgets.insert(*id);
                    }
                    if let Some(vis) = dd.take_pending_visible_change() {
                        events.push(Event::new(EventType::VisibleChange, *id)
                            .with_value(if vis { "true" } else { "false" }));
                    }
                }

                if let Some(collapse) = w.as_any_mut().downcast_mut::<crate::component::widget::collapse::Collapse>() {
                    let old_hovered = collapse.hovered_header;
                    collapse.handle_mouse_move(x, y);
                    if old_hovered != collapse.hovered_header {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let was_hovered = button.is_hovered;
                    let (wx, wy) = (button.x, button.y);
                    let (ww, wh) = (button.width, button.height);
                    let is_hovered = !button.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        button.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(link) = w.as_any_mut().downcast_mut::<crate::component::widget::link::Link>() {
                    let was_hovered = link.is_hovered;
                    link.handle_hover(x, y);
                    if was_hovered != link.is_hovered {
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    let was_hovered = label.is_hovered;
                    let (wx, wy) = (label.x, label.y);
                    let (ww, wh) = (label.width, label.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        label.is_hovered = is_hovered;
                        // 仅在 Label 有视觉 hover 效果时才触发重绘：
                        // 有背景（hover 会提亮）或配置了 hover_color/hover_bg_color。
                        // 无背景的纯文本 Label 渲染输出与 is_hovered 无关，不标脏即可避免无谓重绘。
                        if label.background_color.is_some()
                            || label.hover_color.is_some()
                            || label.hover_bg_color.is_some()
                        {
                            // 有背景 Label 的 hover 切换走【局部清底 + 增量重绘】：
                            // 增量帧先在控件盒（外扩 2px 覆盖抗锯齿/字形外缘）铺父底色，
                            // 再自绘控件，消除半透明底/旧字形的逐次叠印，无需整帧 clear。
                            // inherited_bg 为 None 表示祖先链无纯色底，实际透出窗口底色
                            // （ThemeBackground）；同样走局部清底，不再把 hover 升级为整帧。
                            let parent_bg = label.inherited_bg
                                .unwrap_or(crate::component::widget::label::BgSource::ThemeBackground);
                            self.request_local_clear(*id, parent_bg, (wx, wy, ww, wh));
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                
                if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    let was_hovered = checkbox.is_hovered;
                    let (wx, wy) = (checkbox.x, checkbox.y);
                    let (ww, wh) = (checkbox.width, checkbox.height);
                    let is_hovered = !checkbox.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        checkbox.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(switch) = w.as_any_mut().downcast_mut::<crate::component::widget::switch::Switch>() {
                    let was_hovered = switch.is_hovered;
                    let (wx, wy) = (switch.x, switch.y);
                    let (ww, wh) = (switch.width, switch.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;

                    if was_hovered != is_hovered {
                        switch.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    let was_hovered = select.is_hovered;
                    // 命中矩形必须与落笔矩形同源（显式 height 优先，未声明才按字号推导），
                    // 否则声明了 `height: 24px` 的 Select 下半截「看得见却点不中」。
                    let display_h = select.body_height();
                    let is_hovered = x >= select.x && x <= select.x + select.width
                        && y >= select.y && y <= select.y + display_h;
                    if was_hovered != is_hovered {
                        select.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    let was_hovered = radio.is_hovered();
                    let was_hovered_index = radio.hovered_index;
                    use crate::operation::hoverable::Hoverable;
                    radio.handle_mouse_move(x, y);
                    if was_hovered != radio.is_hovered() || was_hovered_index != radio.hovered_index {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let was_hovered = list.is_hovered();
                    let was_hovered_index = list.get_hovered_index();
                    use crate::operation::hoverable::Hoverable;
                    list.handle_mouse_move(x, y);
                    if was_hovered != list.is_hovered() || was_hovered_index != list.get_hovered_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // GridView：单元 hover 高亮按「悬停格变了」才标脏（同 List 的行口径）
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    let was_hovered = grid.is_hovered();
                    let was_hovered_index = grid.get_hovered_index();
                    use crate::operation::hoverable::Hoverable;
                    grid.handle_mouse_move(x, y);
                    if was_hovered != grid.is_hovered() || was_hovered_index != grid.get_hovered_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_hovered = tree.is_hovered();
                    let was_hovered_row = tree.get_hovered_row_index();
                    use crate::operation::hoverable::Hoverable;
                    tree.handle_mouse_move(x, y);
                    if was_hovered != tree.is_hovered() || was_hovered_row != tree.get_hovered_row_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 悬停格变化才标脏：行 hover 高亮与单元格悬浮提示（超长文本全量显示）依赖此项。
                    if table.handle_mouse_move_changed(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.handle_mouse_move(x, y);
                    // Tab hover 变化不标记 dirty，因为标题栏 hover 效果不值得重绘整个内容区域
                    // hover 效果会在下次 Tab 因其他原因被渲染时更新
                    // 转发鼠标移动到内容组件，只在状态变化时标记 dirty
                    if tab.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // 回收页内 Splitter 拖拽实时冒泡的 @input（Tab 内容子件不在顶层 map，
                    // 其拖拽经移动路径驱动，故事件也由此上抛）
                    events.extend(tab.take_pending_events());
                }
                // ScrollView: 转发鼠标移动到内容组件（hover + 拖拽中的 Splitter/Slider）
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    scroll.viewport_height = self.window_height;
                    if scroll.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                    // 回收内部子件移动中冒泡的语义事件（与抬起/拖拽路径同款）
                    events.extend(scroll.take_pending_events());
                    // 采捕内部 Tooltip 气泡等冒泡的 Overlay 注册/注销请求（循环后统一应用）
                    for req in scroll.take_pending_overlay() {
                        match req {
                            crate::component::widget::scrollview::InnerSelectOverlayReq::Register(entry) => {
                                let sid = entry.source_id;
                                let inner = scroll.find_widget_by_id(sid);
                                scroll_inner_regs.push((sid, inner, entry));
                            }
                            crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) => {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                    }
                }
                // Badge: 转发鼠标移动到内部子组件（Button/Label hover）
                if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>()
                    && badge.handle_content_mouse_move(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.handle_mouse_move(x, y);
                }
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.handle_mouse_move(x, y);
                }
                if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.handle_mouse_move(x, y);
                }
                // 顶层 Code 的通用悬浮说明（Splitter 面板内 Code 走上面的宿主下钻臂）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && (code.is_hover_open() || code.hover_hints_active())
                    && code.handle_hover(x, y) {
                        self.dirty_widgets.insert(*id);
                    }
                // 底层 Tooltip 命中：矩形内含光标即候选（多个重叠取最后遍历到的，与后声明者
                // 绘于上层一致）。仅登记候选，实际注册/注销延到循环后做（循环持有 widgets 借用）。
                if w.as_any().downcast_ref::<crate::component::widget::tooltip::Tooltip>().is_some() {
                    let (tx, ty) = w.get_position();
                    let (tw, th) = w.get_size();
                    if x >= tx && x <= tx + tw && y >= ty && y <= ty + th {
                        now_tooltip = Some(*id);
                    }
                }
                // 通用悬停出口：内置 downcast 臂覆盖不到的组件（B 通道自定义组件）
                // 按矩形命中结果自维护 hovered 态（`:hover` 伪类的取色前提）；返回 true = 跃变需重绘。
                // 内置组件未覆写 on_mouse_hover → no-op，零回归。
                if w.is_interactive() {
                    let (hx, hy) = w.get_position();
                    let (hw, hh) = w.get_size();
                    let hit = x >= hx && x <= hx + hw && y >= hy && y <= hy + hh;
                    if w.on_mouse_hover(hit) {
                        self.dirty_widgets.insert(*id);
                    }
                }
                // 本轮 hover 状态已由上面各分支刷新完毕，此处只读不判：
                // 组件按自身状态自述光标形状（容器会下钻子件），首个表态者即本轮意图。
                if cursor.is_none() {
                    cursor = w.cursor_shape();
                }
            }
        }
        self.cursor_shape = cursor;
        // 底层（非 ScrollView）Tooltip 气泡：进入目标区注册 Overlay、离开注销（仅在跃变时动作，
        // 避免同一片区域每次微动都重注册）。与 ScrollView 内部 Tooltip 处理同构，区别是 Tooltip
        // 为全局注册表里的顶层 widget，x/y 已是窗口坐标，无需折算滚动偏移。
        if now_tooltip != self.base_tooltip_hover {
            if let Some(old) = self.base_tooltip_hover
                && let Some(wptr) = self.widgets.get(&old) {
                    if let Ok(mut w) = wptr.lock()
                        && let Some(tip) =
                            w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                        {
                            tip.hide();
                        }
                    self.unregister_overlay(old);
                }
            if let Some(nw) = now_tooltip
                && let Some(wptr) = self.widgets.get(&nw) {
                    let entry = {
                        match wptr.lock() {
                            Ok(mut w) => w
                                .as_any_mut()
                                .downcast_mut::<crate::component::widget::tooltip::Tooltip>()
                                .map(|tip| {
                                    tip.window_width = self.window_width;
                                    tip.window_height = self.window_height;
                                    // 直接以完全不透明态显示（不做逐帧淡入，避免每帧重注册开销）。
                                    tip.fade_in_progress = 1.0;
                                    tip.is_fading = false;
                                    tip.is_visible = true;
                                    tip.create_overlay_entry(nw)
                                }),
                            Err(_) => None,
                        }
                    };
                    if let Some(e) = entry {
                        self.register_overlay(e);
                    }
                }
            self.base_tooltip_hover = now_tooltip;
        }
        // 应用 ScrollView 内部冒泡的 Overlay 注册/注销请求（Tooltip 气泡等）。
        // 循环持有 self.widgets 借用，需延迟到这里；与点击路径同构。
        for (sid, inner, entry) in scroll_inner_regs {
            if let Some(inner) = inner {
                self.overlay_inner_sources.insert(sid, inner);
            }
            self.register_overlay(entry);
        }
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        events
    }

    /// 浮层/模态遮挡时收起所有已打开的 Code 悬浮说明卡（含 Splitter 面板内 Code）。
    fn dismiss_code_hovers(&mut self) {
        let changed = self.widgets.iter().filter_map(|(id, wp)| {
            let Ok(mut w) = wp.lock() else { return None };
            let hit = if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                if code.is_hover_open() { code.close_hover(); true } else { false }
            } else if let Some(sp) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                sp.close_content_code_hover()
            } else {
                false
            };
            hit.then_some(*id)
        }).collect::<Vec<_>>();
        for id in changed {
            self.dirty_widgets.insert(id);
        }
    }

    /// 当前汇总的光标形状意图（`None` = 无组件表态）。
    ///
    /// 只读快照，供不需去重的调用方查询；事件派发路径请用 [`Self::take_cursor_change`]。
    pub fn cursor_shape(&self) -> Option<crate::operation::cursor::CursorShape> {
        self.cursor_shape
    }

    /// 按当前全部顶层件的悬停/拖拽态重算光标意图（首个表态者胜出，与 `handle_mouse_move` 同口径）。
    fn refresh_cursor_shape(&mut self) {
        let mut cursor = None;
        for widget in self.widgets.values() {
            if cursor.is_none()
                && let Ok(w) = widget.lock() {
                    cursor = w.cursor_shape();
                }
        }
        self.cursor_shape = cursor;
    }

    /// 取出本轮**新变化**的光标形状：与上次已应用值相同则返 `None`（无需调 OS）。
    ///
    /// 去重状态放在注册表而非 `Window`：`Window` 由各平台 crate 以字面量构造（六处），
    /// 加字段会波及全部后端；而每视图一个注册表，天然按窗口隔离且可变。
    /// `None` 与 `Some(Default)` 视为同一意图（都是系统默认光标）。
    pub fn take_cursor_change(&mut self) -> Option<crate::operation::cursor::CursorShape> {
        // 按下/拖拽/抬起路径不跑 `handle_mouse_move` 的逐件悬停汇总，而分隔条等组件的
        // 光标形状由「已算好的 hovered_bar / dragging_bar」推导（见 Splitter::cursor_shape）。
        // 若在光标尚未经过悬停帧时直接按下起拖，或拖拽期间指针离开原悬停位置，
        // 仅靠 move 路径的快照会漏报 col/row-resize，表现为「拖动时鼠标样式时变时不变」。
        // 每次取变化前按当前状态重算一遍，确保三条路径同口径。
        self.refresh_cursor_shape();
        let default = crate::operation::cursor::CursorShape::Default;
        let desired = self.cursor_shape.unwrap_or(default);
        let applied = self.cursor_applied.unwrap_or(default);
        if desired == applied {
            return None;
        }
        self.cursor_applied = self.cursor_shape;
        Some(desired)
    }

    ///  字符输入门面：中点落在浮层内容子件上时在其作用域内跑。
    pub fn handle_char_input(&mut self, c: char) -> Vec<Event> {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                let events = self.handle_char_input_inner(c);
                self.end_host_scope();
                return events;
            }
        self.handle_char_input_inner(c)
    }

    fn handle_char_input_inner(&mut self, c: char) -> Vec<Event> {
        // （IME 切换重复输入修复）：Commit-vs-字符回声抑制。Windows 上切换输入法 /
        // 数字选词时，提交串的 WM_CHAR 会挂到确认键的 pending keydown 上（logical_key 变成
        // 同串 `Key::Character`），经字符链再写一遍；此处按「逐字命中刚提交串的未消费部分
        // 且为非 ASCII」精确吞掉回声，任一不匹配立即清护栏、按正常打字处理。
        let mut echo_rest: Option<String> = None;
        if let Some(pending) = self.ime_commit_echo_pending.as_ref()
            && pending.starts_with(c) && !c.is_ascii() {
                echo_rest = Some(pending.chars().skip(1).collect());
            }
        if let Some(rest) = echo_rest {
            let consumed_all = rest.is_empty();
            self.ime_commit_echo_pending = if consumed_all { None } else { Some(rest) };
            tracing::debug!("IME commit echo suppressed via char event: {:?} (echo fully consumed: {})", c, consumed_all);
            return Vec::new();
        }
        // 未命中（首次字符不是回声、或剩余回声不匹配）：清护栏，按正常打字处理。
        self.ime_commit_echo_pending = None;
        let mut events = Vec::new();

        // §84 ColorPicker 数值框编辑：正在编辑时优先截获字符（压过空格激活/Select 搜索）。
        let cp_targets = self.expanded_editing_color_pickers();
        for (id, widget) in cp_targets {
            let mut typed: Option<String> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>()
                    && cp.edit_insert(c) {
                        typed = Some(cp.edit_buffer.clone());
                    }
            if let Some(text) = typed {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text));
            }
        }
        if !events.is_empty() {
            return events;
        }

        // =====  空格键盘激活：焦点件为 Button/Link/CheckBox/Switch/Radio 时合成一条 @click。
        // 这些件非文本编辑件（不在 space_activates_tag 的文本件里），下方本无字符处理分支，故不抢占打字。=====
        if c == ' '
            && let Some(fid) = self.focused_id {
                let activate = self
                    .find_tag_in_focus_source(fid)
                    .map(|t| crate::component::widget::focus_util::space_activates_tag(&t))
                    .unwrap_or(false);
                if activate && self.widget_is_clickable(fid) {
                    return vec![Event::new(EventType::Click, fid)];
                }
            }

        // 优先检查展开的 filterable Select，截获键盘输入。
        // 必须连片段/ScrollView 内部件一起扫：它们的 id 不在 `widgets` 里，只在展开时经
        // `overlay_inner_sources` 登记一份指针；只扫顶层会漏掉「Select 写在片段里」这一最
        // 常见写法，表现为搜索框打字无反应、下拉列表不刷新。
        let filter_targets = self.expanded_filterable_selects();
        // 是否存在展开的 filterable Select（决定是否需要跳过 Input/TextArea 的键盘处理）。
        // 必须在下面的遍历循环之前一次性计算：循环体持有某个 widget 的锁后再遍历并 lock
        // 同一批 widgets，会对同一个非重入 std::sync::Mutex 二次加锁 → 自死锁
        // （表现为在输入框里打字时界面卡死）。
        let has_filterable_select = !filter_targets.is_empty();
        for (id, widget) in filter_targets {
            let mut typed: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && select.is_expanded && select.is_filterable {
                        let byte_idx = select.filter_text.char_indices()
                            .nth(select.filter_cursor)
                            .map(|(i, _)| i)
                            .unwrap_or(select.filter_text.len());
                        select.filter_text.insert(byte_idx, c);
                        select.filter_cursor += 1;
                        select.update_filtered_indices();
                        typed = Some((select.filter_text.clone(), select.filter_method.is_some()));
                    }
            if let Some((text, has_filter_method)) = typed {
                // 内部件的 id 不在 `widgets`，直接塞 `dirty_widgets` 画不出来，交由辅助方法
                // 反查宿主容器代标脏
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text.clone()));
                // 如果有 filter_method，额外发出 Filter 事件
                if has_filter_method {
                    events.push(Event::new(EventType::Filter, id).with_value(text));
                }
            }
        }

        // 展开的可搜索 TreeSelect（搜索树下拉）：与上面 filterable Select 同一套截获，
        // 键入进搜索文本并按 label 过滤树行。过滤会改行数 ⇒ 面板 bounds 变化，须重注册 Overlay。
        let ts_search_targets = self.expanded_searchable_tree_selects();
        // 与 filterable Select 同口径：存在截获件时跳过下方 Input/TextArea 的键盘处理
        // （两处 gate 变量都已在遍历前一次性算好，循环体内不再加锁扫描，避免自死锁）。
        let has_searchable_ts = !ts_search_targets.is_empty();
        for (id, widget) in ts_search_targets {
            let mut typed: Option<String> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_searching() {
                        ts.insert_search_char(c);
                        typed = Some(ts.search_text.clone());
                    }
            if let Some(text) = typed {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text));
            }
        }

        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // 如果有展开的 filterable Select，跳过 Input/TextArea 的键盘处理
                if has_filterable_select || has_searchable_ts {
                    continue;
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly && !input.is_disabled {
                        input.insert_char(c);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && !textarea.is_readonly {
                        if c == '\n' || c == '\r' {
                            textarea.insert_newline();
                        } else {
                            textarea.insert_char(c);
                        }
                        self.dirty_widgets.insert(*id);
                        let value = textarea.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                // Code：聚焦且非只读时接收可打印字符（换行经 handle_key_event 的 Enter 路径）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && code.is_focused && !code.readonly {
                        code.insert_char(c);
                        self.dirty_widgets.insert(*id);
                        let value = code.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                        // 字符插入后光标右移，随全文之外再回报落点，供状态栏实时刷新行列。
                        events.push(Event::new(EventType::CursorChange, *id)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        // handle_char_input 内部处理 link 输入态与只读
                        rich.handle_char_input(c);
                        self.dirty_widgets.insert(*id);
                        let value = rich.plain_text();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                // TabControl: 转发字符输入到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        // 获取内容组件的值作为事件值
                        events.push(Event::new(EventType::Input, *id));
                        // 回收页内 Code 等以子件 id 冒泡的 @input（DSL 声明在子件上的 handler）
                        events.extend(tab.take_pending_events());
                    }
                // Pagination: 跳转输入框聚焦时接收数字字符（组件内部限长 5 位、仅数字）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.on_char(c) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                    }
                // ScrollView: 转发字符输入到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        // 收集内部 Input 冒泡的 @input（携带实时文本，供片段内搜索框逐字过滤）
                        events.extend(scroll.take_pending_events());
                    }
                // Splitter: S1 转发字符输入到聚焦的内容子组件（Input/TextArea）
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.handle_char_input(c) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                // Dialog / Drawer: 内容子件的打字在  作用域内已走通用链（子件已临时主表化），
                // 旧的「按类型 downcast 转发」臂因而作废——留着只会让同一次按键被派发两遍。
                // FloatLayout: 转发字符输入到聚焦的内容子组件（Input/TextArea），并刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.is_visible && fl.handle_char_input(c) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                // Table: 编辑模式下的字符输入
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing()
                        && table.handle_edit_char(c) {
                            self.dirty_widgets.insert(*id);
                        }
            }
        }
        events
    }

    ///  按键派发门面：焦点在浮层内容子件上时在其作用域内跑通用按键链
    /// （Backspace/←→/Home/End/Ctrl+A・C・V・Z、下拉展开时的上下与输入过滤、Tab 遍历全部可用）。
    pub fn handle_key_event(&mut self, key: &str, mods: crate::event::KeyMods) -> Vec<Event> {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                let events = self.handle_key_event_inner(key, mods);
                self.end_host_scope();
                return events;
            }
        self.handle_key_event_inner(key, mods)
    }

    fn handle_key_event_inner(&mut self, key: &str, mods: crate::event::KeyMods) -> Vec<Event> {
        let mut events = Vec::new();

        // =====  模态焦点域协调：按键入口先按各浮层当前 is_visible 对齐模态栈 =====
        // （对 Overlay churn 稳定；使本次 Tab 遍历封闭于栈顶作用域、并捕捉上一事件造成的开/关以归还焦点）。
        self.sync_modal_frames();

        // 一次性快照「当前是否有展开的下拉/日期/颜色/级联/菜单面板」：Escape 应先收面板、
        // 而不是穿透去关宿主。必须在下方逐件循环**前**算好（循环内任何 `&self` 方法都会与
        // `self.widgets` 的借期碰撞），也因面板会在本轮被收起而必须取收起前的状态。
        let popup_panel_open = self.any_expanded_popup_panel();
        // Escape 关闭宿主时需在其关闭入口后清理其子件残留的下拉浮层（下方循环内不能调 &mut self 方法）
        let mut escape_close_host: Option<u64> = None;

        // §84 ColorPicker 数值框编辑：Backspace/←→/Enter/Escape 优先截获（压过 Tab 导航与 Enter 激活）。
        let cp_keys = self.expanded_editing_color_pickers();
        let mut cp_handled: Option<(u64, WidgetPtr, Option<String>)> = None;
        for (id, widget) in cp_keys {
            let mut result: Option<(bool, Option<String>)> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(cp) = w.as_any_mut().downcast_mut::<crate::component::widget::color_picker::ColorPicker>() {
                    result = Some(match key {
                        "Backspace" => (cp.edit_backspace(), None),
                        "ArrowLeft" => (cp.edit_move(-1), None),
                        "ArrowRight" => (cp.edit_move(1), None),
                        "Enter" => (true, cp.commit_edit()),
                        "Escape" => (cp.cancel_edit(), None),
                        _ => (false, None),
                    });
                }
            if let Some((handled, change)) = result
                && handled {
                    cp_handled = Some((id, widget, change));
                    break;
                }
        }
        if let Some((id, widget, change)) = cp_handled {
            self.mark_select_host_dirty(id, &widget);
            self.pending_overlay_reregister.insert(id);
            if let Some(hex) = change {
                events.push(Event::new(EventType::Change, id).with_value(hex));
            }
            return events;
        }

        // =====  键盘焦点遍历拦截（Tab/Shift-Tab）+ 键盘激活（Enter）=====
        if key == "Tab" {
            // 放行合法吃 Tab 缩进的文本编辑器（Code/TextArea/RichEditor）→ 落到下方既有逐件 handle_key。
            if !self.focused_is_text_editor() {
                return self.handle_tab_navigation(!mods.shift);
            }
        } else if key == "Enter" {
            // 焦点件为 Button/Link 时合成一条 @click（键盘激活）；Select/Table/Tab 等 Enter
            // 语义由既有逐件/展开项处理负责，故不在 enter_activates_tag 内 → 零回归。
            if let Some(fid) = self.focused_id {
                let activate = self
                    .find_tag_in_focus_source(fid)
                    .map(|t| crate::component::widget::focus_util::enter_activates_tag(&t))
                    .unwrap_or(false);
                if activate && self.widget_is_clickable(fid) {
                    return vec![Event::new(EventType::Click, fid)];
                }
            }
        }

        // A2 拖拽总线：Escape 取消进行中的内部 DnD（未在拖拽则返回空，零影响）。
        if key == "Escape" {
            events.extend(self.drag_cancel_events());
        }

        // 优先检查展开的 filterable Select，截获键盘输入。
        // 与 handle_char_input 同理：容器缓存的内容子件不在 `widgets` 里，必须用
        // `expanded_filterable_selects` 一并纳入，否则片段里的 Select 键盘完全失效。
        for (id, widget) in self.expanded_filterable_selects() {
            let mut just_collapsed = false;
            let mut change_events: Vec<Event> = Vec::new();
            let mut snapshot: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && select.is_expanded && select.is_filterable {
                        let handled = match key {
                            "Backspace" => {
                                if select.filter_cursor > 0 {
                                    select.filter_cursor -= 1;
                                    let byte_idx = select.filter_text.char_indices()
                                        .nth(select.filter_cursor)
                                        .map(|(i, _)| i)
                                        .unwrap_or(select.filter_text.len());
                                    select.filter_text.remove(byte_idx);
                                    select.update_filtered_indices();
                                    true
                                } else { false }
                            }
                            "Escape" => {
                                select.is_expanded = false;
                                select.is_focused = false;
                                select.reset_filter_state();
                                // 需要注销 overlay（通过 mark_overlay_reregister 会在 process 中发现 is_expanded=false 跳过注册）
                                // 直接标记 select_just_collapsed 让调用方处理 overlay 注销
                                just_collapsed = true;
                                true
                            }
                            "Enter" => {
                                // 选中当前 hover 的选项；hover 落在禁用项（或尚无 hover）时
                                // 退到可见列表里第一个可用项，全不可用则不动
                                let target_idx = select.enter_target();
                                if let Some(orig_idx) = target_idx {
                                    if select.filtered_indices.contains(&orig_idx) {
                                        if select.is_multiple {
                                            // 多选：切换该项并保持展开
                                            select.toggle_option(orig_idx);
                                            if let Some(cv) = select.take_pending_change() {
                                                change_events.push(Event::new(EventType::Change, id).with_value(cv));
                                            }
                                        } else {
                                            let old_index = select.selected_index;
                                            select.selected_index = orig_idx;
                                            select.is_expanded = false;
                                            select.reset_filter_state();
                                            just_collapsed = true;
                                            if old_index != orig_idx {
                                                change_events.push(Event::new(EventType::Change, id).with_value(select.get_selected_value().unwrap_or("")));
                                            }
                                        }
                                    }
                                } else if !select.is_multiple {
                                    // 没有匹配选项，收起
                                    select.is_expanded = false;
                                    select.reset_filter_state();
                                    just_collapsed = true;
                                }
                                true
                            }
                            "ArrowUp" => {
                                // 在过滤选项中向上移动 hover（跳过禁用项）
                                select.move_hover_by(-1);
                                true
                            }
                            "ArrowDown" => {
                                // 在过滤选项中向下移动 hover（跳过禁用项）
                                select.move_hover_by(1);
                                true
                            }
                            _ => false,
                        };
                        if handled {
                            snapshot = Some((select.filter_text.clone(), select.filter_method.is_some()));
                        }
                    }
            // 选项切换/选中产生的 @change 先于 @input 发出，与原事件顺序一致
            events.extend(change_events);
            if just_collapsed {
                self.select_just_collapsed = true;
            }
            if let Some((text, has_filter_method)) = snapshot {
                // 内部件不在 `widgets` 里，需反查宿主容器代标脏
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text.clone()));
                if has_filter_method && key != "Escape" && key != "Enter" && key != "ArrowUp" && key != "ArrowDown" {
                    events.push(Event::new(EventType::Filter, id).with_value(text));
                }
            }
        }

        // 展开的可搜索 TreeSelect（搜索树下拉）：Backspace 删字符、左右方向键移光标。
        // Escape 不在此处理——下方既有的 TreeSelect Escape 分支统一收起面板（含清空搜索）。
        for (id, widget) in self.expanded_searchable_tree_selects() {
            let mut snapshot: Option<String> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_searching() {
                        let handled = match key {
                            "Backspace" => ts.delete_search_char_before_cursor(),
                            "ArrowLeft" => ts.move_search_cursor(-1),
                            "ArrowRight" => ts.move_search_cursor(1),
                            _ => false,
                        };
                        if handled {
                            snapshot = Some(ts.search_text.clone());
                        }
                    }
            if let Some(text) = snapshot {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(text));
            }
        }

        // 同上：必须在遍历循环之前一次性计算，避免循环体持锁时对同一 Mutex 二次加锁自死锁。
        // 内部 Select（片段/ScrollView 内）也要算进来，否则搜索时按键会被 Input 分支吞掉。
        // 可搜索 TreeSelect 展开时同样要跳过 Input/TextArea 分支（搜索退格会被输入框吃掉）。
        let has_filterable_select = !self.expanded_filterable_selects().is_empty()
            || !self.expanded_searchable_tree_selects().is_empty();

        // TreeSelect：Escape 收起展开的下拉树面板（注销 Overlay）
        if key == "Escape" {
            let mut ts_close_ids: Vec<u64> = Vec::new();
            for (id, widget) in &self.widgets {
                if let Ok(mut w) = widget.lock()
                    && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                        && ts.is_expanded {
                            ts.close_expanded();
                            self.dirty_widgets.insert(*id);
                            ts_close_ids.push(*id);
                        }
            }
            if !ts_close_ids.is_empty() {
                for id in ts_close_ids {
                    self.overlay_inner_sources.remove(&id);
                    self.unregister_overlay(id);
                    self.needs_full_render = true;
                }
                return events;
            }
        }

        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // 如果有展开的 filterable Select，跳过 Input/TextArea 的键盘处理
                if has_filterable_select {
                    continue;
                }

                // Preview 键盘翻页：仅获得焦点时响应 PageUp/PageDown/Home/End/方向键，翻页标脏 + 派发 @change；
                // 首次加载后的首个按键顺带冲刷一次 best-effort @load（对齐 Video）。
                if self.focused_id == Some(*id)
                    && let Some(preview) = w.as_any_mut().downcast_mut::<crate::component::widget::preview::Preview>()
                        && preview.key_page(key) {
                            self.dirty_widgets.insert(*id);
                            let page = preview.page;
                            if preview.take_pending_load() {
                                events.push(Event::new(EventType::HtmlLoad, *id).with_value(page.to_string()));
                            }
                            events.push(Event::new(EventType::Change, *id).with_value(page.to_string()));
                        }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly && !input.is_disabled {
                        // 回车提交：派发 @confirm（event.value=当前文本）。
                        // 单行输入框不插入换行、文本未改变，故不标脏也不冒泡 @input。
                        if key == "Enter" {
                            // @confirm 派发前先上屏合成串，令 value == 屏幕所见
                            // （组字态下 Enter 一般被输入法消费、不会走到这里，此为边缘路径兜底）。
                            if input.finalize_ime_preedit(true) {
                                self.dirty_widgets.insert(*id);
                                self.needs_full_render = true;
                            }
                            events.push(Event::new(EventType::Confirm, *id).with_value(input.text.clone()));
                            continue;
                        }
                        // 其余按键（含 Ctrl+A/C/X/V 全选/复制/剪切/粘贴）统一交由组件处理。
                        if input.handle_key(key) {
                            self.dirty_widgets.insert(*id);
                            let value = input.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused
                        && textarea.handle_key(key, mods) {
                            self.dirty_widgets.insert(*id);
                            let value = textarea.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                // Code：聚焦时处理退格/删除/回车/Tab/方向键等命名按键（可打印字符走 handle_char_input）。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && code.is_focused
                        && code.handle_key(key) {
                            self.dirty_widgets.insert(*id);
                            let value = code.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                            // 命名按键（方向键/Home/End/退格/回车等）后光标可能位移，
                            // 随全文之外再回报落点，供状态栏实时刷新行列（纯移动不改文本、不入撤销栈）。
                            events.push(Event::new(EventType::CursorChange, *id)
                                .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                        }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused
                        && rich.handle_key(key, mods) {
                            self.dirty_widgets.insert(*id);
                            let value = rich.plain_text();
                            events.push(Event::new(EventType::Input, *id).with_value(value));
                        }
                // TabControl: 转发按键事件到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::Input, *id));
                        for (tid, row, field, value) in tab.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                        // 回收页内 Code 命名按键（退格/回车/Tab 系）以子件 id 冒泡的 @input
                        events.extend(tab.take_pending_events());
                    }
                // Pagination: 跳转框聚焦时的 Backspace/Enter/Escape（提交跳页派发 @change）
                if let Some(pg) = w.as_any_mut().downcast_mut::<crate::component::widget::pagination::Pagination>()
                    && pg.is_jumper_focused() {
                        let before = pg.current;
                        let changed = match key {
                            "Backspace" => pg.on_backspace(),
                            "Enter" => pg.on_enter(),
                            "Escape" => pg.on_escape(),
                            _ => false,
                        };
                        if changed {
                            self.dirty_widgets.insert(*id);
                            self.needs_full_render = true;
                            if pg.current != before {
                                let cur = pg.current;
                                events.push(Event::new(EventType::Change, *id).with_value(cur as f64));
                            }
                        }
                    }
                // ScrollView: 转发按键事件到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        // 收集内部 Input 删除键冒泡的 @input（与打字一致，保证退格能更新搜索）
                        events.extend(scroll.take_pending_events());
                        // 内部 Table Enter 提交：以对应 Table 的 template_id 发出 @change
                        for (tid, row, field, value) in scroll.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                    }
                // Splitter: S1 转发按键到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.handle_key_event(key, mods) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                // Dialog: Escape 兜底关闭（内容子件的按键在作用域主表里已由通用链处理，此处不再逐类型转发）
                if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>()
                    && dialog.is_visible && key == "Escape" && !popup_panel_open {
                        dialog.result = crate::component::widget::dialog::DialogResult::Close;
                        // Esc 也是一条可诊断的关闭来源（先写来源再 hide，hide 才不会回落 "program"）
                        dialog.close_reason = "escape".to_string();
                        dialog.hide();
                        events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                        events.push(Event::new(EventType::Close, *id).with_value("escape".to_string()));
                        // hide 后 is_visible=false：重注册流程会注销 Overlay 且不再重建，等效关闭
                        self.pending_overlay_reregister.insert(*id);
                        escape_close_host = Some(*id);
                    }
                // Drawer: Escape 兜底关闭抽屉（同上，内容子件按键已由通用链在服务）
                if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>()
                    && drawer.is_visible && key == "Escape" && !popup_panel_open {
                        drawer.hide();
                        events.push(Event::new(EventType::Click, *id).with_value("close".to_string()));
                        events.push(Event::new(EventType::Close, *id));
                        // hide 后 is_visible=false：重注册流程会注销 Overlay 且不再重建，等效关闭
                        self.pending_overlay_reregister.insert(*id);
                        escape_close_host = Some(*id);
                    }
                // FloatLayout: 转发按键到聚焦的内容子组件（非模态：Escape 不关闭，显隐只由 API/绑定驱动）
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.is_visible && fl.handle_key_event(key, mods) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                // Table: 编辑模式下的键盘处理；非编辑态下 Ctrl+C 复制划选中的单元格文本
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if table.is_editing() {
                        if table.handle_edit_key(key) {
                            self.dirty_widgets.insert(*id);
                            if let Some((row, field, value)) = table.take_last_committed() {
                                events.push(Event::new(EventType::Change, *id)
                                    .with_item(row, format!("{}={}", field, value))
                                    .with_value(value));
                            }
                        }
                    } else if key == "Ctrl+c" && table.copy_selected_text() {
                        // （用户需求「table 文本要能鼠标划选并复制」）：沿用 Input/TextArea/Code
                        // 既有范式 `Ctrl+c → platform::clipboard_put`，仅在确有选区时消费本次按键。
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        // 宿主因 Escape 关闭：其内容子件本轮展开的下拉/日期面板已随宿主隐去，
        // 不兼并清理就会成为孤儿浮层挂在 Overlay 层（既盖住下一轮点击，也无人能收起它）。
        if let Some(host) = escape_close_host {
            self.purge_host_child_overlays(host);
        }
        // =====  模态协调（事件末尾）：本次按键内若 Esc 关闭了对话框/抽屉（`dialog.hide()` 使 is_visible=false），
        // 此处弹帧并归还 opener 焦点，与下一事件入口的顶部协调互为补充。 =====
        self.sync_modal_frames();
        events
    }

    /// 向当前聚焦的文本输入组件（Input/TextArea/RichEditor）派发 `@keydown`，携带按键名 key。
    /// 仅生成事件供回调（快捷键、Esc 自定义关闭、实时拦截等），**不**改变组件文本状态
    /// （实际编辑仍由 `handle_key_event`/`handle_char_input` 完成，二者相互独立，一次按键只派发一次）。
    /// ScrollView 内部聚焦子组件经其 `pending_events` 冒泡（携带内部 template id）。
    pub fn dispatch_key_down(&mut self, key: &str) -> Vec<Event> {
        self.dispatch_key_scoped(EventType::KeyDown, key)
    }

    /// 向当前聚焦的文本输入组件派发 `@keyup`（松键），语义与 `dispatch_key_down` 对称。
    pub fn dispatch_key_up(&mut self, key: &str) -> Vec<Event> {
        self.dispatch_key_scoped(EventType::KeyUp, key)
    }

    ///  键盘事件门面：`@keydown/@keyup` 不经过 `handle_key_event`，因而不会自动进入宿主作用域。
    /// 焦点在抽屉/对话框的内容子件上时（异步剪贴板、平台回调等也同此路）需同样子件临时主表化，
    /// 否则抽屉里的输入框能打字却收不到 `@keydown` 回调。
    fn dispatch_key_scoped(&mut self, ty: EventType, key: &str) -> Vec<Event> {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                let events = self.dispatch_key_event(ty, key);
                self.end_host_scope();
                return events;
            }
        self.dispatch_key_event(ty, key)
    }

    /// 登记一个声明了 `@globalkeydown` 的组件 id（在 DSL 构建阶段调用）。
    pub fn mark_global_keydown(&mut self, id: u64) {
        self.global_keydown_widgets.insert(id);
    }

    /// 登记一个声明了 `@globalkeyup` 的组件 id。
    pub fn mark_global_keyup(&mut self, id: u64) {
        self.global_keyup_widgets.insert(id);
    }

    /// 追加一条编程式全局快捷键：(精确组合键枚举, 合成 widget id)。
    /// 合成 id 的回调处理函数名由调用方（WidgetFactory）登记到 callback_handlers，
    /// 本注册表只负责“命中即对合成 id 发事件”。
    pub fn add_global_shortcut(&mut self, combo: Shortcut, synth_id: u64) {
        // 去重：同一组合再次注册时覆盖旧的合成 id，避免一次按键触发多个处理。
        self.global_shortcuts.retain(|(c, _)| c != &combo);
        self.global_shortcuts.push((combo, synth_id));
    }

    /// 本注册表是否登记了 `key` 这个全局键（`advice §8.2`）。
    ///
    /// 给「应用级热键派发」做**预筛**：全局键要跨全部存活视图问一遍，但真正需要派发的只是
    /// 登记过的那几个；无登记的视图连 `dispatch_global_key` 那趟遍历都省了。
    /// 与 [`Self::dispatch_global_key`] 同一份判据（同一张 `global_shortcuts` 表），不会漂移。
    pub fn has_global_key(&self, key: &Shortcut, ty: EventType) -> bool {
        match ty {
            EventType::GlobalKeyDown => {
                !self.global_keydown_widgets.is_empty()
                    || self.global_shortcuts.iter().any(|(combo, _)| combo == key)
            }
            EventType::GlobalKeyUp => !self.global_keyup_widgets.is_empty(),
            _ => false,
        }
    }

    /// 应用内全局键盘派发：**不依赖任何组件聚焦**，只要窗口在前台收到按键即触发。
    /// - `ty` 为 `GlobalKeyDown` 时：向所有 `@globalkeydown` 组件发事件（携带按键供其内部 match），
    ///   并检查编程式快捷键 `global_shortcuts`，精确命中的组合向对应合成 id 发事件；
    /// - `ty` 为 `GlobalKeyUp` 时：仅向 `@globalkeyup` 组件派发。
    ///   产生的事件经 `WidgetFactory::dispatch_event` 按 (widget_id, 事件类型) 路由到 View 回调。
    ///   `Event.value` 仍是规范编码字符串（`key.to_string()`），兼容既有 View handler 的 match。
    pub fn dispatch_global_key(&mut self, key: &Shortcut, ty: EventType) -> Vec<Event> {
        let mut events = Vec::new();
        let key_name = key.to_string();
        match ty {
            EventType::GlobalKeyDown => {
                for id in &self.global_keydown_widgets {
                    events.push(Event::new(ty, *id).with_value(key_name.as_str()));
                }
                for (combo, synth_id) in &self.global_shortcuts {
                    if combo == key {
                        events.push(Event::new(ty, *synth_id).with_value(key_name.as_str()));
                    }
                }
            }
            EventType::GlobalKeyUp => {
                for id in &self.global_keyup_widgets {
                    events.push(Event::new(ty, *id).with_value(key_name.as_str()));
                }
            }
            _ => {}
        }
        events
    }

    /// keydown/keyup 共用派发实现：遍历组件树，向聚焦的可输入组件生成一个携带按键名的事件。
    fn dispatch_key_event(&mut self, ty: EventType, key: &str) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_disabled {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        events.push(Event::new(ty, *id).with_value(key));
                    }
                } else if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    // 转发到 ScrollView 内部聚焦组件，命中后收集其冒泡的事件
                    if scroll.dispatch_key_event(ty, key) {
                        events.extend(scroll.take_pending_events());
                    }
                }
            }
        }
        events
    }

    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_disabled {
                        input.update_scroll_offset(render);
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    if textarea.is_focused {
                        textarea.scroll_y = textarea.update_scroll(render);
                    } else {
                        // 对未聚焦的 textarea 也 clamp scroll_y，防止滚轮滚动超出范围
                        let max_scroll = textarea.max_scroll(render);
                        textarea.scroll_y = textarea.scroll_y.clamp(0.0, max_scroll);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    if rich.is_focused {
                        rich.scroll_y = rich.update_scroll(render);
                    } else {
                        let max_scroll = rich.max_scroll(render);
                        rich.scroll_y = rich.scroll_y.clamp(0.0, max_scroll);
                    }
                }
                // TabControl: 转发滚动偏移更新到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    tab.update_scroll_offsets(render);
                }
                // ScrollView: 转发滚动偏移更新到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.update_scroll_offsets(render);
                }
            }
        }
    }

    ///  滚轮派发门面：光标落在某个浮层面板内时**只**往该面板的子件上派（单趟互斥）。
    /// 旧行为里滚轮完全进不了抽屉，在抽屉里滚反而会把背面被遮住的 ScrollView/Table 滚走。
    pub fn handle_mouse_wheel(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> Vec<Event> {
        if let Some(host) = self.scope_host_at(x, y, false)
            && self.begin_host_scope(host) {
                let events = self.handle_mouse_wheel_inner(x, y, delta_x, delta_y);
                self.end_host_scope();
                return events;
            }
        self.handle_mouse_wheel_inner(x, y, delta_x, delta_y)
    }

    fn handle_mouse_wheel_inner(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) -> Vec<Event> {
        // delta_* 已由事件入口换算为「逻辑像素」，正值=向上滚；此处直接使用，不可再乘系数
        // （历史上此处又乘了一次 30，与 app 层的 ×30 叠加成每格 900px）。
        let mut events: Vec<Event> = Vec::new();

        // 最高优先级：若存在展开的 Select 且光标落在其下拉面板上，滚轮只滚动面板本身，
        // 绝不穿透到父级 ScrollView——否则面板（屏幕坐标快照）与其宿主 Select（随父滚动位移）
        // 会错位，露出未重绘的黑条。面板经共享原子读取偏移，重绘走 overlay-dirty 路径。
        if let Some((sid, widget)) = self.find_expanded_select() {
            let hit = {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        // 面板几何取钉住的那份（可能已上翻/被视口收缩）；屏幕坐标 -> 内容坐标
                        // 需加回父滚动偏移
                        let (px, py, pw, ph) = select.dropdown_panel_rect();
                        let cy = y + select.scroll_offset;
                        let in_list = x >= px && x <= px + pw && cy >= py && cy <= py + ph;
                        if in_list && select.dropdown_scroll_max() > 0.0 {
                            select.scroll_dropdown_by(-delta_y);
                            Some(sid)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(id) = hit {
                self.mark_overlay_dirty();
                self.dirty_widgets.insert(id);
                return events;
            }
        }

        // 展开的 Dropdown 同理——光标落在菜单面板上时滚轮只滚面板（项数超过
        // `MAX_DROPDOWN_ROWS` 才有内容可滚），不外泄给被遮在背后的 ScrollView/List。
        // `panel_rect()` 已是屏幕坐标，故此处直接用 x/y，不再折算 scroll_offset。
        if let Some((dd_id, widget)) = self.find_expanded_dropdown() {
            let consumed = {
                if let Ok(mut w) = widget.lock() {
                    if let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                        let (px, py, pw, ph) = dd.panel_rect();
                        let in_panel = x >= px && x <= px + pw && y >= py && y <= py + ph;
                        in_panel && dd.scroll_panel_by(-delta_y)
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            if consumed {
                self.mark_overlay_dirty();
                self.dirty_widgets.insert(dd_id);
                return events;
            }
        }

        // 次高优先级：若存在展开的 TreeSelect 且光标落在其下拉树面板上，滚轮只滚动面板自身，
        // 绝不穿透到父级 ScrollView（否则面板屏幕快照与宿主随父滚动错位）。面板经共享原子
        // 读取偏移，重绘走 overlay-dirty 路径（与 Select 一致）。
        if let Some((sid, widget)) = self.find_open_tree_select() {
            let consumed = {
                if let Ok(mut w) = widget.lock() {
                    if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                        ts.handle_mouse_wheel(x, y, delta_y)
                    } else {
                        false
                    }
                } else {
                    false
                }
            };
            if consumed {
                self.mark_overlay_dirty();
                self.dirty_widgets.insert(sid);
                return events;
            }
        }

        // 收集 ScrollView 内部因滚动收起的 Select Overlay 注销请求：
        // 不能在循环内直接 self.unregister_overlay，否则与 self.widgets 借用冲突。
        let mut scroll_inner_unregs: Vec<u64> = Vec::new();
        // 本次滚轮是否已被某个溢出标签条（顶层 Tab）消费：消费后同一次派发不再让 ScrollView 滚动，
        // 否则光标停在标签条上滚标签时会莫名带动整页。
        // 必须先于主循环预扫：widgets 是无序表，若等到循环里才置位，排在 Tab 之前的 ScrollView 仍会先滚。
        let mut strip_consumed_wheel = false;
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock()
                && let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && tab.strip_can_hscroll()
                        && x >= tab.x && x <= tab.x + tab.width
                        && y >= tab.y && y < tab.y + tab.tab_height
                    {
                        strip_consumed_wheel = true;
                        break;
                    }
        }
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // MouseArea 滚轮（QML onWheel）：命中区域矩形即派发 @wheel，值 "x,y,delta"
                // （局部坐标 + 已缩放滚动增量，正值=向上）。与 List/Table 等滚动消费互不影响。
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>()
                    && area.enabled && area.is_inside(x, y) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        events.push(Event::new(EventType::Wheel, *id)
                            .with_value(format!("{:.1},{:.1},{:.1}", lx, ly, delta_y)));
                    }
                // Preview 滚轮翻页：命中控件矩形则上/下翻一页，成功则标脏 + 派发 @change（值=当前页）。
                // 首次取到页面后顺带冲刷一次 best-effort @load（对齐 Video）。
                if let Some(preview) = w.as_any_mut().downcast_mut::<crate::component::widget::preview::Preview>() {
                    let (wx, wy) = (preview.x, preview.y);
                    let (ww, wh) = (preview.width, preview.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        let changed = preview.wheel_page(delta_y);
                        if changed {
                            self.dirty_widgets.insert(*id);
                        }
                        let page = preview.page;
                        if preview.take_pending_load() {
                            events.push(Event::new(EventType::HtmlLoad, *id).with_value(page.to_string()));
                        }
                        if changed {
                            events.push(Event::new(EventType::Change, *id).with_value(page.to_string()));
                        }
                    }
                }
                // D2：Scene3D 滚轮缩放——orbit 开启且光标命中视口矩形时消费本次滚轮
                //（delta_y 正值=向上滚=拉近，与 orbit_zoom 语义一致）
                #[cfg(feature = "3d")]
                if let Some(s3d) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    if s3d.orbit_enabled
                        && x >= s3d.x && x <= s3d.x + s3d.width
                        && y >= s3d.y && y <= s3d.y + s3d.height
                    {
                        if s3d.orbit_zoom(delta_y) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let (wx, wy) = (list.x, list.y);
                    let (ww, wh) = (list.width, list.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽（Android 触屏在滑块上合成滚轮）：吞弃本次滚轮增量，
                        // 避免与 1:1 拖拽落位叠加致 2 倍速（与 ScrollView is_thumb_dragging 门控同构）。
                        if !list.is_scrolling() {
                            list.scroll_by(delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let (wx, wy) = (tree.x, tree.y);
                    let (ww, wh) = (tree.width, tree.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽（Android 触屏在滑块上合成滚轮）：吞弃本次滚轮增量，
                        // 避免与 1:1 拖拽落位叠加致 2 倍速（与 List/ScrollView 门控同构）。
                        if !tree.is_scrolling() {
                            tree.scroll_by(delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                // GridView：滚轮按矩形命中消费，滑块拖拽期间吞弃合成增量（门控同 List/Tree）
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    let (wx, wy) = (grid.x, grid.y);
                    let (ww, wh) = (grid.width, grid.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        if !grid.is_scrolling() {
                            grid.scroll_by(delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    // 与 List/Tree 一致按光标矩形判定命中，否则滚轮落在窗口任意位置都会推动所有表格
                    let (wx, wy) = (table.x, table.y);
                    let (ww, wh) = (table.width, table.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽时吞弃合成滚轮增量（门控同 List），防与 1:1 拖拽落位叠加 2 倍速
                        if !table.is_scrollbar_dragging() {
                            // scroll_by 语义为「正值=向上」，与 delta_y 同向，此前取反导致方向相反
                            table.scroll_by(delta_y);
                            // 触控板横向手势：同时推动表格自带的横向滚动条（无溢出时自然失效）
                            table.scroll_x_by(delta_x);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    // 条带/内容区矩形按 tab-position 划分（Top 条带在顶 / Bottom 在底）
                    let (srx, sry, srw, srh) = tab.strip_rect();
                    let (cx, cy, cw, ch) = tab.content_rect();
                    if x >= srx && x <= srx + srw && y >= sry && y <= sry + srh {
                        // 标签条带内：滚轮横向滚动标签条（触控板横向优先，下滚=右移）。
                        // 只要标签条溢出就独占本次滚轮（到达边界后也不外泄），未溢出则不消费留给外层。
                        if tab.strip_can_hscroll() {
                            if tab.handle_strip_wheel(delta_x, delta_y) {
                                self.dirty_widgets.insert(*id);
                            }
                            strip_consumed_wheel = true;
                        }
                    } else if x >= cx && x <= cx + cw && y >= cy && y <= cy + ch {
                        // 优先转发页内 Code 滚轮（Code 自持 scroll_y 纵向滚动），
                        // 未命中页内可滚子件时回退整页 scroll_offset（历史行为）
                        if !tab.handle_content_wheel(x, y, -delta_y) {
                            tab.handle_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.viewport_width = self.window_width;
                    scroll.viewport_height = self.window_height;
                    if strip_consumed_wheel {
                        // 已被标签条消费，外层不滚动（也不进滚动条热区判定）
                    } else if scroll.is_inside(x, y) || scroll.is_in_scrollbar_zone(x, y) {
                        // 横向手势（触屏左右滑 / 触控板）：转发内层 Table 横滚，内层未消费则滚自身横向滚动条
                        scroll.handle_wheel_x(x, y, delta_x);
                        // 优先转发给内部可滚动组件，否则自身滚动（handle_content_wheel 约定正值=向下）
                        scroll.handle_content_wheel(x, y, -delta_y);
                        self.dirty_widgets.insert(*id);
                        // 采捕内部 Select 因滚动强制收起后冒泡的 Unregister 请求
                        for req in scroll.take_pending_overlay() {
                            if let crate::component::widget::scrollview::InnerSelectOverlayReq::Unregister(sid) = req {
                                scroll_inner_unregs.push(sid);
                            }
                        }
                        // 滚动偏移变化冒泡的 @scroll（含嵌套内层上冒）合入事件队列
                        events.extend(scroll.take_pending_events());
                        // #14：ScrollView 内嵌 Html 跟随滚动平移（更新 webview 叠加层位置/可见性）
                        Self::update_html_overlay_for_scroll(&*scroll);
                        Self::update_video_overlay_for_scroll(&*scroll);
                    }
                }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>() {
                    let (wx, wy) = textarea.get_position();
                    let (ww, wh) = textarea.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 滑块正被拖拽时吞弃合成滚轮增量（门控同 List），防与 1:1 拖拽落位叠加 2 倍速
                        if !textarea.is_scrollbar_dragging {
                            // 汇入渐进/惯性动画：delta_y 正值=向上 → scroll_y 减小；
                            // 内部含 max_scroll_cache 上下界钳制（只钳下界会文字消失）
                            textarea.handle_wheel_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
                    let (wx, wy) = code.get_position();
                    let (ww, wh) = code.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        // 悬浮说明卡打开且指针在卡内、内容溢出时：滚轮滚卡片内容，
                        // 不转发给编辑器（scroll_by 会收起悬浮卡）。
                        if !code.hover_wheel_scroll(x, y, -delta_y) {
                            // 只读代码视图纵向滚动：delta_y 正值=向上 → scroll_y 减小（内部已钳制 [0, max]）
                            code.scroll_by(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    let (wx, wy) = rich.get_position();
                    let (ww, wh) = rich.get_size();
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        if !rich.is_scrollbar_dragging {
                            // 同上：旧实现只钳下界（无上界），现经 handle_wheel_scroll 用渲染缓存钳双界
                            rich.handle_wheel_scroll(-delta_y);
                        }
                        self.dirty_widgets.insert(*id);
                    }
                }
                // Splitter：面板子件（如设计器左侧项目树 Tree、编辑区 Tab 页内 Code）不进主 self.widgets，
                // 上面各顶层分支都触达不到——按命中矩形下钻子件滚动（与按下下钻 `hit_content_child` 同族）。
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.handle_content_wheel(x, y, delta_x, delta_y) {
                        // 与 `tick_cursor_blink` 的 Splitter 分支同口径：只标脏宿主 Splitter、走增量重绘。
                        // Splitter::render → render_full 会先铺满面板背景覆盖整个组件矩形（天然擦净旧滚动
                        // 像素），再按面板裁剪重绘子件（Tree/Code）——滚动不残影。故无需 needs_full_render：
                        // 曾每滚轮格强制全量渲染（clear 整窗 + 全 registry 重绘 + ~48ms 全幅 present @2560×1680），
                        // 而滚动只改子件内部偏移、不改面板几何，增量帧（dirty_widgets 命中宿主 id）即足够且更省。
                        self.dirty_widgets.insert(*id);
                    }
            }
        }
        // 循环外应用 Overlay 注销（避免与 self.widgets 借用冲突）
        for sid in scroll_inner_unregs {
            self.overlay_inner_sources.remove(&sid);
            self.unregister_overlay(sid);
        }
        events
    }

    /// 处理鼠标双击事件（主要用于 Table 双击编辑），返回需派发的 @change 事件
    ///  双击派发门面：命中浮层内容子件时在其作用域内跑（抽屉里的 Table 双击编辑由此打通）。
    pub fn handle_mouse_dbclick(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = if let Some(host) = self.scope_host_at(x, y, true)
            && self.begin_host_scope(host) {
                let inner = self.handle_mouse_dbclick_inner(x, y);
                self.end_host_scope();
                inner
            } else {
                self.handle_mouse_dbclick_inner(x, y)
            };
        for ev in &mut events {
            ev.pointer_pos = Some((x, y));
        }
        events
    }

    fn handle_mouse_dbclick_inner(&mut self, x: f32, y: f32) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // MouseArea 双击（QML onDoubleClicked）：命中区域即派发 @doubleclick（局部坐标）
                if let Some(area) = w.as_any().downcast_ref::<crate::component::widget::mouse_area::MouseArea>()
                    && area.enabled && area.accepts_left_press() && area.is_inside(x, y) {
                        let lx = x - area.x;
                        let ly = y - area.y;
                        events.push(Event::new(EventType::DoubleClick, *id)
                            .with_value(format!("{:.1},{:.1}", lx, ly)));
                    }
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    if x >= table.x && x <= table.x + table.width && y >= table.y && y <= table.y + table.height {
                        table.handle_mouse_dbclick(x, y);
                        self.dirty_widgets.insert(*id);
                        // 通用 `@doubleclick`：表头带报 `-1,col`，数据行报 `row,col`；
                        // Table 自身进入内联编辑时不派发，避免宿主重复处理。可编辑提交仍由
                        // 下方 `take_last_committed` → `@change` 承接。
                        if !table.is_editing()
                            && let Some((row, col)) = table.hit_cell_at(x, y) {
                                let row_s = row.map(|r| r.to_string()).unwrap_or_else(|| "-1".into());
                                events.push(Event::new(EventType::DoubleClick, *id)
                                    .with_value(format!("{row_s},{col}")));
                            }
                    }
                    if let Some((row, field, value)) = table.take_last_committed() {
                        events.push(Event::new(EventType::Change, *id)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                    }
                }
                // TabControl: 将双击转发到页内 Table / Code
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_content_dbclick(x, y) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        events.extend(tab.take_pending_events());
                    }
                // Splitter：将双击转发到面板内嵌的 Tab/Code（设计器编辑区即 Splitter→Tab→Code 两层嵌套）。
                // 与单击 hit_content_child 同口径，缺此臂时嵌套 Code 双击只会落到单击定位而不选词。
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let inner_events = splitter.handle_content_dbclick(x, y);
                    let has_inner = !inner_events.is_empty();
                    if has_inner {
                        self.dirty_widgets.insert(*id);
                        events.extend(inner_events);
                    }
                    // Splitter 面板子件不进主注册表：命中 Tree / Tab 页签条等子件时按子件 id
                    // 补发通用 @doubleclick（Tree 附节点 key、Tab 附页签索引），使面板内
                    // `@doubleclick` 回调与顶层控件同口径。
                    if let Some((mut cid, mut cptr)) = splitter.hit_content_child_widget(x, y) {
                        // 嵌套 Splitter（如中栏竖直分栏）须继续下钻到最内层实际子件，
                        // 否则双击命中内层 Splitter 本身，面板内的 ScrollView 等收不到事件。
                        for _ in 0..8 {
                            let deeper = {
                                let Ok(cw) = cptr.lock() else { break };
                                cw.as_any()
                                    .downcast_ref::<crate::component::widget::splitter::Splitter>()
                                    .and_then(|inner| inner.hit_content_child_widget(x, y))
                            };
                            match deeper {
                                Some((icid, icptr)) => { cid = icid; cptr = icptr; }
                                None => break,
                            }
                        }
                        if let Ok(cw) = cptr.lock() {
                            if let Some(tree) = cw.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                                && let Some((key, node_data)) = tree.node_data_at_point(x, y) {
                                    let rect = tree.inline_edit_rect_for_node(&key);
                                    events.push(Event::new(EventType::DoubleClick, cid)
                                        .with_target_node(key, node_data)
                                        .with_inline_edit_rect(rect));
                                } else if let Some(tab) = cw.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                                    && let Some(idx) = tab.strip_index_at(x, y) {
                                        let rect = tab.inline_edit_rect_for_index(idx);
                                        events.push(Event::new(EventType::DoubleClick, cid)
                                            .with_item(idx, String::new())
                                            .with_inline_edit_rect(rect));
                                    } else if let Some(sv) = cw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                                        // ScrollView 双击派发「内容坐标」（相对内容左上，已叠加滚动偏移）：
                                        // 面板内 Repeater 模板展开的单元格不进主注册表，宿主据此反查命中单元格。
                                        let (sx, sy) = sv.get_position();
                                        let cx = x - sx + sv.scroll_offset_x;
                                        let cy = y - sy + sv.scroll_offset;
                                        events.push(Event::new(EventType::DoubleClick, cid)
                                            .with_value(format!("{:.1},{:.1}", cx, cy)));
                                    } else if !has_inner {
                                        events.push(Event::new(EventType::DoubleClick, cid));
                                    }
                        }
                    }
                }
                // Code：双击选词并把光标精确定位到词尾（宿主作用域下页内 Code 同样经通用链命中）。
                // 同时回报 @cursorchange（状态栏行列）与 @select（选中词），与单击/拖选同一事件口径。
                if let Some(code) = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>()
                    && x >= code.x && x <= code.x + code.width && y >= code.y && y <= code.y + code.height
                    && let Some(sel) = code.select_word_at_cached(x, y) {
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::CursorChange, *id)
                            .with_value(format!("{}:{}", code.cursor_line, code.cursor_col)));
                        events.push(Event::new(EventType::Select, *id).with_value(sel));
                    }
                // ScrollView: 将双击转发到内容插槽内的可编辑 Table
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_mouse_dbclick(x, y) {
                        self.dirty_widgets.insert(*id);
                        self.needs_full_render = true;
                        for (tid, row, field, value) in scroll.take_inner_table_commits() {
                            events.push(Event::new(EventType::Change, tid)
                                .with_item(row, format!("{}={}", field, value))
                                .with_value(value));
                        }
                    }
            }
        }
        // Tab 页签双击：TabControl 走自绘 TabItemLayout 模板，其子件不在主注册表，
        // 故 deepest_dbclick_target 无法命中；用只读 strip_index_at 反查命中页签并派发
        // @doubleclick（携带 item_index），供页签内联重命名等场景绑定。
        for (&id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && let Some(idx) = tab.strip_index_at(x, y) {
                        let rect = tab.inline_edit_rect_for_index(idx);
                        events.push(Event::new(EventType::DoubleClick, id)
                            .with_item(idx, String::new())
                            .with_inline_edit_rect(rect));
                    }
                if let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                    && let Some((key, node_data)) = tree.node_data_at_point(x, y) {
                        let rect = tree.inline_edit_rect_for_node(&key);
                        events.push(Event::new(EventType::DoubleClick, id)
                            .with_target_node(key, node_data)
                            .with_inline_edit_rect(rect));
                    }
            }
        }
        // `advice 10.4`：`@doubleclick` 必须派发到**任意命中件**，而不只是 MouseArea / Table。
        // 只发**父链最深**那一件：祖先靠 `bubble_events` 上抛，与点击冒泡同语义；命中件没注册
        // 该事件时引擎判 `Miss`、零副作用。
        if let Some((tid, (lx, ly))) = self.deepest_dbclick_target(x, y) {
            events.push(Event::new(EventType::DoubleClick, tid)
                .with_value(format!("{:.1},{:.1}", lx, ly)));
        }
        // 单独收集 Tab/Stacked 内 Table 因双击切换导致的上一编辑提交
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock()
                && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    for (tid, row, field, value) in tab.take_inner_table_commits() {
                        events.push(Event::new(EventType::Change, tid)
                            .with_item(row, format!("{}={}", field, value))
                            .with_value(value));
                    }
                }
        }
        events
    }

    /// 命中的**最深层**可双击件 → `(id, 本件局部坐标)`（`advice 10.4` 的通用派发用）。
    ///
    /// 判据是矩形含点（`get_position` / `get_size`，与布局同一份几何），深度走 `parent_of`
    /// 父链（限深 256，同 `set_parent` 的防御口径）。
    ///
    /// 跳过四类**已在上游自行合成/转发**双击的件（MouseArea / Table / TabControl /
    /// ScrollView）：它们各有自己的语义（命中区、编辑列、页内转发），再发一条会让同一回调
    /// 跑两遍。其余控件（Canvas / Surface / Button / Link / SpeedDial / ToolBar …）由此获得
    /// 与点击一致的 `@doubleclick`。
    fn deepest_dbclick_target(&self, x: f32, y: f32) -> Option<(u64, (f32, f32))> {
        let mut best: Option<(u64, usize, (f32, f32))> = None;
        for (id, widget) in &self.widgets {
            let Ok(w) = widget.lock() else { continue };
            let any = w.as_any();
            if any.is::<crate::component::widget::mouse_area::MouseArea>()
                || any.is::<crate::component::widget::table::Table>()
                || any.is::<crate::component::widget::tab::TabControl>()
                || any.is::<crate::component::widget::scrollview::ScrollView>()
            {
                continue;
            }
            let (wx, wy) = w.get_position();
            let (ww, wh) = w.get_size();
            if !(ww > 0.0 && wh > 0.0) || !wx.is_finite() || !wy.is_finite() {
                continue;
            }
            if x < wx || x > wx + ww || y < wy || y > wy + wh {
                continue;
            }
            let mut depth = 0usize;
            let mut cur = Some(*id);
            while let Some(c) = cur {
                if depth >= 256 {
                    break;
                }
                cur = self.parent_of(c);
                depth += 1;
            }
            if best.map(|(_, d, _)| depth > d).unwrap_or(true) {
                best = Some((*id, depth, (x - wx, y - wy)));
            }
        }
        best.map(|(id, _, local)| (id, local))
    }

    ///  IME 预编辑门面：焦点在浮层内容子件上时在其作用域内跑。
    pub fn handle_ime_preedit(&mut self, text: Option<String>) {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                self.handle_ime_preedit_inner(text);
                self.end_host_scope();
                return;
            }
        self.handle_ime_preedit_inner(text)
    }

    fn handle_ime_preedit_inner(&mut self, text: Option<String>) {
        // 非空合成串 = 用户重新组字 ⇒ 之后紧随的同文提交是合法新输入、不是回声。
        // 空串 / None（合成结束）不算——Commit 批次本身就带 Preedit("")，不能自证清白。
        // 顺带清字符回声护栏：回声挂在提交批次的确认键 pending keydown 上，必然先于下一次
        // 组字抵达；组字既已开始，护栏里残余的未消费回声不可能再命中，留着只会误吞
        // 新焦点会话里的直投字符。
        if let Some(t) = &text
            && !t.is_empty() {
                self.ime_composed_since_commit = true;
                self.ime_commit_echo_pending = None;
            }
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_disabled {
                        input.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused {
                        textarea.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused {
                        rich.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                // TabControl: 转发 IME 预编辑到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && let Some(ref t) = text
                        && tab.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                // ScrollView: 转发 IME 预编辑到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && let Some(ref t) = text
                        && scroll.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                // Splitter: S1 转发 IME 预编辑到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && let Some(ref t) = text
                        && splitter.handle_ime_preedit(t) {
                            self.dirty_widgets.insert(*id);
                        }
                // Dialog / Drawer: IME 预编辑同字符输入——内容子件已在作用域主表里由上方通用链接手，
                // 旧的转发臂会令同一段预编辑写两遍，此处作废。
                // FloatLayout: 转发 IME 预编辑到聚焦的内容子组件，刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && let Some(ref t) = text
                        && fl.is_visible && fl.handle_ime_preedit(t) {
                            self.pending_overlay_reregister.insert(*id);
                        }
            }
        }
    }

    /// 把当前聚焦单行 `Input` 的光标矩形按 DPI 换算成物理像素后上报 OS
    /// 输入法候选窗（winit `set_ime_cursor_area`），修「中文组字时候选框不随光标走」。
    ///
    /// - **去重**：与 `WidgetRegistry::last_ime_cursor_rect` 同值则不下发（IME / 点击链每次都上报无意义）；
    /// - 焦点在浮层宿主（Dialog/Drawer/FloatLayout）子件上时，经 `begin_host_scope` 临时主表化后查找；
    /// - **仅单行 `Input`** 有精确光标几何可用，其余件 / 无焦点 ⇒ `focused_input_caret_rect` 返 `None`，
    ///   本函数直接返回、不动候选窗（无回归）。边界如实登记：TextArea/RichEditor 多行光标定位、
    ///   以及 Tab/ScrollView 深层内嵌 Input 暂未覆盖（当时的复现场景是登录页顶层单行 Input）。
    ///
    /// 线程口径：内部经 `Window::set_ime_cursor_area_physical` 调 winit，后者走 `maybe_queue_on_main`
    /// 非阻塞投递，与 `Window::set_cursor_shape` 同安全性，故调用方持窗口锁 + registry 锁时可安全调用。
    pub fn refresh_ime_cursor_area(
        &mut self,
        render: &dyn huiyu_gui_graphics::render::Render,
        win: &crate::window::window::Window,
    ) {
        let rect = if let Some(host) = self.focused_host_id() {
            if self.begin_host_scope(host) {
                let r = self.focused_input_caret_rect(render);
                self.end_host_scope();
                r
            } else {
                self.focused_input_caret_rect(render)
            }
        } else {
            self.focused_input_caret_rect(render)
        };
        let Some((x, y, w, h)) = rect else { return };
        let sf = win.get_scale_factor().max(0.01);
        let phys = (
            (x * sf).round() as i32,
            (y * sf).round() as i32,
            ((w * sf).round() as u32).max(1),
            ((h * sf).round() as u32).max(1),
        );
        if self.last_ime_cursor_rect == Some(phys) {
            return;
        }
        self.last_ime_cursor_rect = Some(phys);
        win.set_ime_cursor_area_physical(phys.0, phys.1, phys.2, phys.3);
    }

    /// 在主表（可能含 `begin_host_scope` 换入的浮层子件）里查找处于聚焦态的单行 `Input`，
    /// 返回其逻辑坐标光标矩形。找不到（无焦点 / 焦点在其它件）返回 `None`。
    fn focused_input_caret_rect(
        &self,
        render: &dyn huiyu_gui_graphics::render::Render,
    ) -> Option<(f32, f32, f32, f32)> {
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock()
                && let Some(input) =
                    w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_disabled {
                        return Some(input.ime_cursor_area(render));
                    }
        }
        None
    }

    ///  IME 提交门面：焦点在浮层内容子件上时在其作用域内跑。
    pub fn handle_ime_commit(&mut self, text: &str) -> Vec<Event> {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                let events = self.handle_ime_commit_inner(text);
                self.end_host_scope();
                return events;
            }
        self.handle_ime_commit_inner(text)
    }

    fn handle_ime_commit_inner(&mut self, text: &str) -> Vec<Event> {
        let mut events = Vec::new();

        // （IME 切换重复输入修复）：提交回声去重（Commit-vs-Commit）。
        // 逐字相同的两次提交、其间没有非空合成串 ⇒ 第二份是平台/输入法切换时的回声，丢弃。
        // 合法的「再打同一个词」必先重新组字（非空 Preedit 会把下面的旗标置真）⇒ 放行。
        let composed_between = self.ime_composed_since_commit;
        self.ime_composed_since_commit = false;
        if !text.is_empty() && !composed_between && self.last_ime_commit.as_deref() == Some(text) {
            tracing::debug!(
                "IME commit echo suppressed (identical commit without composition in between): {:?}",
                text
            );
            return events;
        }
        self.last_ime_commit = Some(text.to_string());
        // Commit-vs-字符回声登记：仅非 ASCII 提交（合成串的字母键在组字态已被 IME 吃掉，
        // 切英文后接打的 ASCII 首字母永不构成回声，见字段注释）。
        self.ime_commit_echo_pending = if !text.is_ascii() {
            Some(text.to_string())
        } else {
            None
        };

        // 展开的可搜索 Select 优先截获 IME 提交：中文等合成字符不经 KeyPressEvent 的
        // `to_text`，只从这里到达；不在此接住就会「英文能过滤、打中文毫无反应」。
        let filter_targets = self.expanded_filterable_selects();
        let has_filterable_select = !filter_targets.is_empty();
        for (id, widget) in filter_targets {
            let mut typed: Option<(String, bool)> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && select.is_expanded && select.is_filterable {
                        let byte_idx = select.filter_text.char_indices()
                            .nth(select.filter_cursor)
                            .map(|(i, _)| i)
                            .unwrap_or(select.filter_text.len());
                        select.filter_text.insert_str(byte_idx, text);
                        select.filter_cursor += text.chars().count();
                        select.update_filtered_indices();
                        typed = Some((select.filter_text.clone(), select.filter_method.is_some()));
                    }
            if let Some((value, has_filter_method)) = typed {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(value.clone()));
                if has_filter_method {
                    events.push(Event::new(EventType::Filter, id).with_value(value));
                }
            }
        }

        // 展开的可搜索 TreeSelect：同样截获 IME 提交（科室名等中文过滤词只从这里到达）。
        let ts_search_targets = self.expanded_searchable_tree_selects();
        let has_searchable_ts = !ts_search_targets.is_empty();
        for (id, widget) in ts_search_targets {
            let mut typed: Option<String> = None;
            if let Ok(mut w) = widget.lock()
                && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>()
                    && ts.is_searching() {
                        ts.insert_search_str(text);
                        typed = Some(ts.search_text.clone());
                    }
            if let Some(value) = typed {
                self.mark_select_host_dirty(id, &widget);
                self.pending_overlay_reregister.insert(id);
                events.push(Event::new(EventType::Input, id).with_value(value));
            }
        }
        // 过滤结果已改变，立即重注册 Overlay：IME 链路的调用方（各平台 handler）
        // 不会像 KeyPressEvent 那样代跑这一步，否则下拉列表停在旧结果上。
        self.process_overlay_reregister();

        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                // 展开的搜索框正在取字：不再把提交串写进其它输入框
                if has_filterable_select || has_searchable_ts {
                    continue;
                }
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && !input.is_readonly && !input.is_disabled {
                        input.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && !textarea.is_readonly {
                        textarea.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = textarea.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                if let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>()
                    && rich.is_focused && !rich.is_readonly {
                        rich.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = rich.plain_text();
                        events.push(Event::new(EventType::Input, *id).with_value(value));
                    }
                // TabControl: 转发 IME 提交到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        events.push(Event::new(EventType::Input, *id));
                    }
                // ScrollView: 转发 IME 提交到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        // 收集内部 Input IME 提交冒泡的 @input
                        events.extend(scroll.take_pending_events());
                    }
                // Splitter: S1 转发 IME 提交到聚焦的内容子组件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.handle_ime_commit(text) {
                        self.dirty_widgets.insert(*id);
                        events.extend(splitter.take_pending_events());
                    }
                // Dialog / Drawer: IME 提交同字符输入——由  作用域内的通用链接手，转发臂作废。
                // FloatLayout: 转发 IME 提交到聚焦的内容子组件，刷新 Overlay 面板
                if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.is_visible && fl.handle_ime_commit(text) {
                        events.extend(fl.take_pending_events());
                        self.pending_overlay_reregister.insert(*id);
                    }
                // Table: 编辑模式下的 IME 输入
                if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>()
                    && table.is_editing() {
                        for c in text.chars() {
                            table.handle_edit_char(c);
                        }
                        self.dirty_widgets.insert(*id);
                    }
            }
        }
        events
    }

    /// 送达异步剪贴板读取结果（`UiMessage::PasteResult` 回投）：
    /// 遍历顶层组件，把文本交给处于 `paste_pending` 认领态的 TextArea；
    /// ScrollView/TabControl 转发到其内部组件。返回是否有组件认领成功（据此触发重绘）。
    ///  粘贴结果门面：异步剪贴板回投时已不在任何派发作用域内，不将子件临时主表化就会
    /// 「抽屉里 Ctrl+V 有按下反应、结果回来却写不进框」。
    pub fn handle_paste_result(&mut self, text: Option<String>) -> bool {
        if let Some(host) = self.focused_host_id()
            && self.begin_host_scope(host) {
                let applied = self.handle_paste_result_inner(text);
                self.end_host_scope();
                return applied;
            }
        self.handle_paste_result_inner(text)
    }

    fn handle_paste_result_inner(&mut self, text: Option<String>) -> bool {
        let mut applied = false;
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>()
                    && input.is_focused && input.paste_pending
                        && input.apply_paste_result(text.clone()) {
                            self.dirty_widgets.insert(*id);
                            applied = true;
                        }
                if let Some(textarea) = w.as_any_mut().downcast_mut::<crate::component::widget::textarea::TextArea>()
                    && textarea.is_focused && textarea.paste_pending
                        && textarea.apply_paste_result(text.clone()) {
                            self.dirty_widgets.insert(*id);
                            applied = true;
                        }
                // TabControl: 转发粘贴结果到内容组件
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>()
                    && tab.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                // ScrollView: 转发粘贴结果到内容组件
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                    && scroll.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
                // Splitter: 转发粘贴结果到面板内输入子件
                if let Some(splitter) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>()
                    && splitter.handle_paste_result(text.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
            }
        }
        applied
    }

    /// 送达异步文件选择结果（`UiMessage::FilePicked` 回投）：
    /// 按 token 匹配处于 `pick_token` 认领态的 Upload 组件（顶层 + ScrollView/TabControl 内部）；
    /// FileDialog 认领成功时额外派发事件（选中→`@confirm`(全部路径 CSV)+`@close`；取消→仅 `@close`）。
    /// 返回 `(是否有组件认领成功, 待派发事件)`。
    pub fn handle_file_picked(&mut self, token: u64, paths: Vec<String>) -> (bool, Vec<Event>) {
        let mut applied = false;
        let mut events = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(mut w) = widget.lock() {
                if let Some(upload) = w.as_any_mut().downcast_mut::<crate::component::widget::upload::UploadComponent>()
                    && upload.pick_token == Some(token) && upload.apply_file_picked(token, paths.clone()) {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        // 选中回投派发 @change（value=全部选中路径 CSV），与 FileDialog @confirm 对齐。
                        if !paths.is_empty() {
                            events.push(Event::new(EventType::Change, *id).with_value(paths.join(",")));
                        }
                    }
                // TabControl: 转发文件选择结果到内容组件（内容 Upload 认领时回带 @change）
                if let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    let evs = tab.handle_file_picked(token, paths.clone());
                    if !evs.is_empty() {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        events.extend(evs);
                    }
                }
                // ScrollView: 转发文件选择结果到内容组件（Upload 常嵌于 ScrollView，认领时回带 @change）
                if let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    let evs = scroll.handle_file_picked(token, paths.clone());
                    if !evs.is_empty() {
                        self.dirty_widgets.insert(*id);
                        applied = true;
                        events.extend(evs);
                    }
                }
                // FileDialog: Open 模式原生面板回投认领。选中派发 @confirm(全路径 CSV) + @close；
                // 取消（paths 为空）仅派发 @close（与旧自绘浮层“点任意处取消”语义保持兼容）。
                if let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>()
                    && dlg.pick_token == Some(token) {
                        dlg.pick_token = None;
                        if !paths.is_empty() {
                            events.push(Event::new(EventType::Confirm, *id).with_value(paths.join(",")));
                        }
                        events.push(Event::new(EventType::Close, *id));
                        self.dirty_widgets.insert(*id);
                        applied = true;
                    }
            }
        }
        (applied, events)
    }

    /// widget→model 反写快照：`(字段名, 控件当前值)`，供 [`sync_bindings_to_view`] 写回模型。
    ///
    /// **advice §8.1**：`Input` 只在「用户改过框内文本」（`Input::editing` 闸着，获焦时清、
    /// 一次被接受的 `text`/`value` 推入时清）时才参与反写。没闸的框不交快照——它不是用户输入，
    /// 只是一份可能陈旧的显示值；把它写回模型就会把回调刚写的字段盖回旧值（`{{}}` 重放再把它
    /// 推回框里，从此模型与框一起停在旧值，而同一轮回调写的其他字段（如 Label 文本）已是新值）。
    /// 未纳入闸位的控件（TextArea/Select/CheckBox/Switch）行为逐字不变。
    ///
    /// [`sync_bindings_to_view`]: crate::ui::widget_factory::WidgetFactory::sync_bindings_to_view
    pub fn get_input_bindings(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();
        let (main_ids, host_ids) = self.binding_sources();
        for id in main_ids {
            let Some(widget) = self.widgets.get(&id) else { continue };
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if let Some(field_name) = self.reverse_bindings.get(&id)
                        && input.editing {
                            result.push((field_name.clone(), input.model_value_with_preedit()));
                        }
                } else if let Some(textarea) = w
                    .as_any()
                    .downcast_ref::<crate::component::widget::textarea::TextArea>()
                {
                    // TextArea 与 Input 同为文本输入控件，需参与 widget→model 双向回写：
                    // 否则在其内部选中删除/退格/打字后，绑定的 model 字段（如 text: {{content}}）
                    // 不会被同步更新。回写后 sync_bindings_to_view 会 set_field 写回模型。
                    if let Some(field_name) = self.reverse_bindings.get(&id) {
                        result.push((field_name.clone(), textarea.text.clone()));
                    }
                } else if let Some(select) = w
                    .as_any()
                    .downcast_ref::<crate::component::widget::select::Select>()
                {
                    // Select 纳入双向绑定模型侧回写（与 Input/TextArea 同口径）：
                    // 选中项变更后把值写回 `value: {{field}}` 绑定的模型字段。
                    // 单选回写选中项值；多选回写逗号拼接（与 set_attr 的 value 拆分互逆）。
                    if let Some(field_name) = self.reverse_bindings.get(&id) {
                        result.push((field_name.clone(), select.get_selected_value_string()));
                    }
                }
            }
        }
        // Dialog 等内容子组件不进主 widgets，但其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定
        // 同样需 widget→model 回写（否则浮层内表单输入不会同步回模型字段）。
        // 宿主子件实时读取 inner_widget_entries()，不受 binding_sources 缓存时效影响。
        for hid in host_ids {
            let Some(widget) = self.widgets.get(&hid) else { continue };
            if let Ok(w) = widget.lock() {
                if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    for (cid, cw) in dialog.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                if input.editing {
                                    result.push((field_name, input.model_value_with_preedit()));
                                }
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sel) = c.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((field_name, sel.get_selected_value_string()));
                            }
                        }
                    }
                }
                // Drawer 内容子组件同样不进主 widgets，其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定需回写模型
                if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    for (cid, cw) in drawer.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                if input.editing {
                                    result.push((field_name, input.model_value_with_preedit()));
                                }
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sel) = c.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((field_name, sel.get_selected_value_string()));
                            }
                        }
                    }
                }
                // FloatLayout 内容子组件同样不进主 widgets，其 Input/TextArea/CheckBox/Switch 的 {{}} 绑定需回写模型
                if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    for (cid, cw) in fl.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                if input.editing {
                                    result.push((field_name, input.model_value_with_preedit()));
                                }
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sel) = c.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((field_name, sel.get_selected_value_string()));
                            }
                        }
                    }
                }
                // Splitter 面板子件同样不进主 widgets，其文本/勾选类 {{}} 绑定需回写模型
                if let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    for (cid, cw) in splitter.inner_widget_entries() {
                        let field_name = match self.reverse_bindings.get(&cid) {
                            Some(f) => f.clone(),
                            None => continue,
                        };
                        if let Ok(c) = cw.lock() {
                            if let Some(input) = c.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                                if input.editing {
                                    result.push((field_name, input.model_value_with_preedit()));
                                }
                            } else if let Some(ta) = c.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>() {
                                result.push((field_name, ta.text.clone()));
                            } else if let Some(cb) = c.as_any().downcast_ref::<crate::component::widget::check_box::CheckBox>() {
                                result.push((field_name, if cb.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sw) = c.as_any().downcast_ref::<crate::component::widget::switch::Switch>() {
                                result.push((field_name, if sw.checked { "true".to_string() } else { String::new() }));
                            } else if let Some(sel) = c.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((field_name, sel.get_selected_value_string()));
                            }
                        }
                    }
                }
            }
        }
        result
    }

    pub fn set_select_options(&mut self, widget_id: u64, options: Vec<crate::component::widget::select::SelectOption>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    // 同值重灌（未 opt-in 脏集的视图每轮全量回灌）不标脏，保持脏集可空。
                    let changed = select.set_options(options.clone());
                    if changed {
                        self.dirty_widgets.insert(widget_id);
                    }
                    return true;
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    let changed = radio.set_options(options.clone());
                    if changed {
                        self.dirty_widgets.insert(widget_id);
                    }
                    return true;
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    tracing::debug!("set_select_options called for List with {} options", options.len());
                    let changed = list.item_count != options.len();
                    list.set_item_count(options.len());
                    if changed {
                        self.dirty_widgets.insert(widget_id);
                    }
                    return true;
                }
            }
        // 顶层 widgets 中找不到：尝试在容器内部缓存里查找
        //（内部组件不注册到顶层 widgets，与 set_list_data_any 同模式）
        self.set_select_options_inners(widget_id, options)
    }
    
    /// 在**任意容器**的内部子件里设 Select/RadioGroup/List 的 options（统一寻址）。
    ///
    /// 旧实现只认 ScrollView + Dialog/Drawer/FloatLayout/Splitter（**独缺 Tab**），与 List/Tree 那几支
    /// 的容器白名单正好互补不一致 ⇒ 页内 Select 的 `options: {{…}}` 永远进不来。现改走
    /// [`with_inner_widget_mut`](Self::with_inner_widget_mut)，本函数只剩类型筛选。
    fn set_select_options_inners(&mut self, widget_id: u64, options: Vec<crate::component::widget::select::SelectOption>) -> bool {
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                Some(select.set_options(options.clone()))
            } else if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                Some(radio.set_options(options.clone()))
            } else if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                let changed = list.item_count != options.len();
                list.set_item_count(options.len());
                Some(changed)
            } else {
                None
            }
        })
    }

    /// 按 widget id 查找 TabControl 指针：主注册表 / 嵌套宿主 / Splitter 内部件。
    /// Splitter 面板子件由 `Splitter::create_and_push` 内部持有、不进主 registry，
    /// 故须与 `with_tab_by_id` 同口径下钻，否则 Splitter 内的 `Tab { pages: {{…}} }`
    /// 声明式回灌恒找不到控件（advice #33 真机修复）。
    fn find_tab_ptr_by_id(&self, widget_id: u64) -> Option<WidgetPtr> {
        let ptr = self.widgets.get(&widget_id).cloned()
            .or_else(|| self.find_nested_widget(widget_id))
            .or_else(|| {
                for sp in self.widgets.values() {
                    if let Ok(w) = sp.lock()
                        && let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                        && let Some(found) = splitter.find_widget_by_id(widget_id) {
                            return Some(found);
                        }
                }
                None
            })?;
        if ptr.lock().ok()?
            .as_any()
            .downcast_ref::<crate::component::widget::tab::TabControl>()
            .is_some()
        {
            Some(ptr)
        } else {
            None
        }
    }

    /// 该 id 是否为 TabControl（含容器内层件），供 `sync_view_data_inner` 把 `pages: {{…}}`
    /// 分流到声明式页集合通道，而不是误走 Select/List/Tree/Table 分支。
    pub fn is_widget_tab(&self, widget_id: u64) -> bool {
        self.find_tab_ptr_by_id(widget_id).is_some()
    }

    /// advice #33：`Tab { pages: {{field}} }` 声明式页集合回灌入口。
    /// 返回 true 表示目标确为 TabControl（防止落回 List/Tree/Table 分支）。
    /// 已存在的动态页保留上次选中索引与分屏态；页集合未变化时直接返回 true 且标脏集合不动。
    pub fn set_tab_pages_data(&mut self, widget_id: u64, pages: Vec<crate::component::widget::tab::TabDynamicPage>) -> bool {
        let Some(widget_ptr) = self.find_tab_ptr_by_id(widget_id) else { return false; };
        let Ok(mut w) = widget_ptr.lock() else { return false; };
        let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() else { return false; };

        let same = tab.data_pages_snapshot().is_some_and(|(prev, _, _)| {
            prev.len() == pages.len() && prev.iter().zip(&pages).all(|(a, b)| {
                a.title == b.title && a.type_key == b.type_key && a.vars == b.vars
            })
        });
        if same {
            return true;
        }
        let prev = tab.data_pages_snapshot();
        if let Some((_, selected, split)) = prev {
            tab.restore_data_pages(pages, selected, split);
        } else {
            tab.set_pages_from_data(pages);
        }
        let (tx, ty) = tab.get_position();
        let (tw, th) = tab.get_size();
        drop(w);
        self.dirty_widgets.insert(widget_id);
        // Splitter 宿主自绘子件：页集合变化登记该 Tab 的布局盒为宿主局部脏区，
        // 无需把整个窗口钉成全帧（仅在定位不到宿主几何时保留整帧兜底）。
        // 注意先 drop(w) 再递归寻址，避免回锁同一个 widget_ptr 自死锁。
        if !self.widgets.contains_key(&widget_id) {
            if let Some((host_id, _, _)) = self.locate_inner_widget_with_host(widget_id)
                && tw > 0.0 && th > 0.0 {
                    self.dirty_widgets.insert(host_id);
                    self.record_dirty_region(host_id, (tx, ty, tw, th));
                } else {
                    self.request_full_render();
                }
        }
        true
    }

    /// 为 List 组件设置数据，支持 Vec<基础类型/String/impl FieldGettable>
    pub fn set_list_data<T: crate::component::widget::list::ListItemData + 'static>(&mut self, widget_id: u64, items: Vec<T>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
        false
    }

    /// 为 List 组件设置数据（从 View 字段同步，已包装为 ListItemData）
    ///
    /// GridView 与 List 共用 [`ListItemData`](crate::component::widget::list::ListItemData)，
    /// 故这里加一条 downcast 腿就等于把 `data:` / `model:` 的全部 5 个调用点一次接通——
    /// 另开 `set_grid_data_any` 只会让「同一份行数据两个出口」，日后必分叉。
    /// 只有不依赖全表键值的等高行可按需取 payload；排序/过滤及变高测量保留完整快照。
    pub(crate) fn lazy_list_window(&self, id: u64) -> Option<crate::component::virtual_view::VisibleRange> {
        let ptr = self.resolve_widget_by_id(id)?;
        let widget = ptr.lock().ok()?;
        if let Some(list) = widget.as_any().downcast_ref::<crate::component::widget::list::List>()
            && list.sort_by.trim().is_empty() && list.filter_text.trim().is_empty() {
                return Some(list.visible_row_range());
            }
        if let Some(grid) = widget.as_any().downcast_ref::<crate::component::widget::grid_view::GridView>()
            && !grid.var_height_enabled() { return Some(grid.visible_cells()); }
        None
    }

    pub fn set_list_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::list::ListItemData>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data_boxed(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
                // List 未命中时 `items` 仍在手上（上面的 move 只发生在命中分支，该分支直接 return）
                if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                    grid.set_data_boxed(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        // 在 widgets 中找不到，下钻容器内部子件（不再只认 Tab/ScrollView/Splitter 三家，
        // Dialog/Drawer/FloatLayout 与任意层嵌套均可达，「抽屉里的 List 拿不到行数据」即此缺口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                list.set_data_boxed(items);
                Some(true)
            } else if let Some(grid) = w.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
                grid.set_data_boxed(items);
                Some(true)
            } else {
                None
            }
        })
    }

    // ==================== GridView 真实件档（`delegate-mode: widgets`）的注册表侧 ====================

    /// 该 id 是否为**走真实件档的 GridView**。供 sync 腿决定要不要把它记进「本轮要重注注入窗口」
    /// 的清单——自绘档不需要，白记一次就是一次无谓的整树重建。
    ///
    /// 顶层未命中时下钻容器内层件（`find_nested_widget`）：内层网格同样会被建出来、同样要参与
    /// 档位判定，只是它注定拿不到注入服务（注入件进不了主表），由 `GridView` 自己的
    /// `injected_window.is_some()` 门退回自绘档。这里若只认主表，内层网格就会连档位都读不到。
    pub fn is_widget_delegate_grid(&self, widget_id: u64) -> bool {
        let ptr = self
            .widgets
            .get(&widget_id)
            .cloned()
            .or_else(|| self.find_nested_widget(widget_id));
        match ptr {
            Some(p) => match p.lock() {
                Ok(w) => w
                    .as_any()
                    .downcast_ref::<crate::component::widget::grid_view::GridView>()
                    .is_some_and(|g| g.is_widget_delegate()),
                Err(_) => false,
            },
            None => false,
        }
    }

    /// 真实件档网格的**每帧滚动同步**：由 app 层在滚轮 / 鼠标移动处理完之后各调一次。
    ///
    /// 两阶段是硬要求。阶段 1 只读地把每格的判据收成 `(id, GridSyncAction)`（`sync_action` 是
    /// `&self`），阶段 2 才动注册表自身。混在一个循环里，就等于在一把 `widget_ptr.lock()` 还没放
    /// 的时候去改 `self.dirty_widgets`——借用检查过不去；反过来先写脏表再读判据，又会读到已经改
    /// 了一半的落位尺，表现为「同一格被平移两次」。
    ///
    /// 平移必须作用于注入件的**整棵子树**：`set_position` 只挪本件，卡片里的 Label / Button 各是
    /// 独立 widget，只挪根件就成了「卡片背景动了、文字留在原地」。`widget_parents` 只有
    /// child→parent 一条向，故先把整张表反转成 parent→children 再自根件 BFS（只在确有位移时建一次，
    /// 且注入件总数是个位数到几十，不构成新的热点）。
    ///
    /// 返回**需要重注注入窗口**的网格 id 清单（跨行边界、或本实例还没烘过）。调用方是
    /// `WidgetFactory::expand_grid_content`，它必须在 `render_dirty_window` **之前**被调用——本函数
    /// 只挪位置不重建组件树，重建会取 VIEW_REGISTRY 写锁，而渲染路径持着读锁（ABBA）。
    pub fn sync_grid_cells(&mut self) -> Vec<u64> {
        use crate::component::widget::grid_view::GridSyncAction;

        // ---- 阶段 1：只读收集判据 ----
        let mut actions: Vec<(u64, GridSyncAction)> = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(grid) = w
                    .as_any()
                    .downcast_ref::<crate::component::widget::grid_view::GridView>()
                {
                    match grid.sync_action() {
                        GridSyncAction::Idle => {}
                        other => actions.push((*id, other)),
                    }
                }
        }
        if actions.is_empty() {
            return Vec::new();
        }

        // ---- 阶段 2：先备父链反查表，再落地位移 ----
        let needs_map = actions.iter().any(|(_, a)| matches!(a, GridSyncAction::Translate(_)));
        let kids: HashMap<u64, Vec<u64>> = if needs_map {
            let mut m: HashMap<u64, Vec<u64>> = HashMap::new();
            for (child, parent) in &self.widget_parents {
                m.entry(*parent).or_default().push(*child);
            }
            m
        } else {
            HashMap::new()
        };

        let mut rebake = Vec::new();
        let mut moved = false;
        for (id, action) in actions {
            match action {
                GridSyncAction::Rebake => rebake.push(id),
                GridSyncAction::Translate(delta) => {
                    // 根件 = 本网格的全部直接子件（每个注入单元一个），再连它们的子树一起挪。
                    let mut stack: Vec<u64> = kids.get(&id).cloned().unwrap_or_default();
                    let mut targets: Vec<u64> = Vec::new();
                    while let Some(node) = stack.pop() {
                        targets.push(node);
                        if let Some(cs) = kids.get(&node) {
                            stack.extend(cs.iter().copied());
                        }
                    }
                    for cid in &targets {
                        if let Some(ptr) = self.widgets.get(cid)
                            && let Ok(mut w) = ptr.lock() {
                                let (x, y) = w.get_position();
                                w.set_position(x, y + delta);
                            }
                        self.dirty_widgets.insert(*cid);
                    }
                    // 记账：落位尺与注入件位置必须同帧对齐，否则下一帧又按同一个 delta 再挪一次。
                    if let Some(ptr) = self.widgets.get(&id)
                        && let Ok(mut w) = ptr.lock()
                            && let Some(grid) = w
                                .as_any_mut()
                                .downcast_mut::<crate::component::widget::grid_view::GridView>()
                            {
                                grid.commit_translate();
                            }
                    moved = moved || !targets.is_empty();
                }
                GridSyncAction::Idle => {}
            }
        }

        // 平移过的注入件要整帧重绘：增量帧只重画「脏件自己的矩形」，而卡片挪走后**腾出来的那块**
        // 不在任何脏矩形里，旧帧的卡片会留在原地成残影（注入件彼此相邻，残影就叠在新卡片边上）。
        if moved {
            self.needs_full_render = true;
        }
        rebake
    }

    /// 为 Repeater 组件设置数据（从 View 字段同步）。命中目标 widget 是 Repeater 才成功并返回 true。
    ///
    /// 与 List/Tree/Table 互斥：Repeater 在 [`Self::set_list_data_any`] 里 downcast 失败（它不是 List），
    /// 故 [`crate::ui::widget_factory::WidgetFactory::sync_view_data`] 的 any_vec 分支须**先**调用本方法，
    /// 命中即把展开重排记账、不再走 List/Cascader/Tree/Table 分支。
    pub fn set_repeater_data(&mut self, widget_id: u64, items: &[std::sync::Arc<dyn crate::component::widget::list::ListItemData>]) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(repeater) = w
                    .as_any_mut()
                    .downcast_mut::<crate::component::widget::repeater::Repeater>()
                {
                    // 项数未变不标脏：未 opt-in 脏集的视图每轮全量回灌同一份数据，
                    // 无条件 insert 会让脏集每拍非空、零脏早退形同虚设。
                    let before = repeater.rendered_count();
                    let changed = repeater.set_items(items.to_vec());
                    if changed {
                        self.dirty_widgets.insert(widget_id);
                        // 项数收缩时被移除的展开项不再有对应 widget 参与增量重绘；
                        // 不整帧清底就会残留旧行像素（实机表现为点击在两张旧画面间来回切换）。
                        if items.len() < before {
                            self.needs_full_render = true;
                        }
                    }
                    return true;
                }
        // 与 List/Tree/Table 同属 `data:` 族，容器内部（抽屉/对话框/Tab 页）同样可达
        let items: Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>> = items.to_vec();
        self.with_inner_widget_mut(widget_id, move |w| {
            w.as_any_mut()
                .downcast_mut::<crate::component::widget::repeater::Repeater>()
                .map(|repeater| repeater.set_items(items))
        })
    }

    /// 为 Tree 组件设置数据（从 View 字段同步，已包装为 TreeItemData）
    pub fn set_tree_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_empty = tree.root_count() == 0;
                    tree.set_data_any(items);
                    self.dirty_widgets.insert(widget_id);
                    // Tree 从无数据变为有数据时，需要全量渲染以确保正确显示
                    if was_empty && tree.root_count() > 0 {
                        self.needs_full_render = true;
                    }
                    return true;
                }
        // 在 widgets 中找不到，下钻容器内部子件（与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                tree.set_data_any(items);
                Some(true)
            } else {
                None
            }
        })
    }

    /// 从 Box&lt;dyn TreeItemData&gt; 列表设置 Tree 数据（推荐，能正确递归构建子树）
    pub fn set_tree_data_from_items(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::tree::TreeItemData>>) -> bool {
        tracing::debug!("[TREE_DATA] set_tree_data_from_items called: widget_id={}, items_count={}", widget_id, items.len());
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_empty = tree.root_count() == 0;
                    tree.set_data_from_items(items);
                    self.dirty_widgets.insert(widget_id);
                    if was_empty && tree.root_count() > 0 {
                        self.needs_full_render = true;
                    }
                    tracing::debug!("[TREE_DATA] Set directly on Tree widget, root_count={}", tree.root_count());
                    return true;
                }
        tracing::debug!("[TREE_DATA] Widget not found in top-level, searching container inner widgets...");
        // 在 widgets 中找不到，下钻容器内部子件（与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, |w| {
            if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                tree.set_data_from_items(items);
                tracing::debug!("[TREE_DATA] Set on Tree inside container cache, root_count={}", tree.root_count());
                Some(true)
            } else {
                tracing::debug!("[TREE_DATA] widget_id={widget_id} 命中了内部子件但不是 Tree");
                None
            }
        })
    }

    pub fn set_table_data_any(&mut self, id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        // 先转换为 TableItemData
        let table_items: Vec<Box<dyn crate::component::widget::table::TableItemData>> = items
            .into_iter()
            .map(|item| Box::new(crate::component::widget::table::AnyTableItemData::new(item)) as Box<dyn crate::component::widget::table::TableItemData>)
            .collect();
        self.set_table_data_from_items(id, table_items)
    }

    pub fn set_table_data_from_items(&mut self, id: u64, items: Vec<Box<dyn crate::component::widget::table::TableItemData>>) -> bool {
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                    table.set_data_from_items(items);
                    self.dirty_widgets.insert(id);
                    return true;
                }
        // 在 widgets 中找不到，下钻容器内部子件（与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(id, move |w| {
            if let Some(table) = w.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
                table.set_data_from_items(items);
                Some(true)
            } else {
                None
            }
        })
    }

    /// 把 TreeItemData 节点（含 children 递归）转换为 Cascader 级联节点
    fn cascader_node_from_item(item: &dyn crate::component::widget::tree::TreeItemData) -> crate::component::widget::cascader::CascaderNode {
        crate::component::widget::cascader::CascaderNode {
            label: item.display_value(),
            value: item.key(),
            children: item.children().iter().map(|c| Self::cascader_node_from_item(c.as_ref())).collect(),
        }
    }

    /// 向 Cascader 组件注入级联数据（数据绑定同步用，与 set_tree_data_any 同源）。
    /// 仅当目标 widget 是 Cascader（顶层或**任意容器**的内部子件）时成功。
    pub fn set_cascader_data(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        let nodes: Vec<crate::component::widget::cascader::CascaderNode> = items.into_iter()
            .map(|item| {
                let wrapped = crate::component::widget::tree::AnyTreeItemData::new(item);
                Self::cascader_node_from_item(&wrapped)
            })
            .collect();
        self.set_cascader_nodes(widget_id, nodes, Vec::new())
    }

    /// 向 Cascader 组件设置级联节点数据与确认选中路径（重建恢复与命令式注入共用）
    pub fn set_cascader_nodes(&mut self, widget_id: u64, nodes: Vec<crate::component::widget::cascader::CascaderNode>, confirmed: Vec<usize>) -> bool {
        if let Some(widget) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget.lock()
                && let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                    ca.set_nodes(nodes);
                    if !confirmed.is_empty() {
                        ca.set_confirmed(confirmed);
                    }
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
        // 顶层 widgets 找不到：下钻容器内部子件（与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, move |w| {
            if let Some(ca) = w.as_any_mut().downcast_mut::<crate::component::widget::cascader::Cascader>() {
                ca.set_nodes(nodes);
                if !confirmed.is_empty() {
                    ca.set_confirmed(confirmed);
                }
                Some(true)
            } else {
                None
            }
        })
    }

    /// 收集所有 Cascader 的级联数据与确认选中路径（顶层与 ScrollView 内部），供 resize 重建后恢复
    pub fn get_all_cascader_data(&self) -> Vec<(u64, Vec<crate::component::widget::cascader::CascaderNode>, Vec<usize>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(ca) = w.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>()
                    && !ca.nodes.is_empty() {
                        result.push((*id, ca.nodes.clone(), ca.confirmed.clone()));
                    }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock()
                            && let Some(ca) = iw.as_any().downcast_ref::<crate::component::widget::cascader::Cascader>()
                                && !ca.nodes.is_empty() {
                                    result.push((iid, ca.nodes.clone(), ca.confirmed.clone()));
                                }
                    }
                }
            }
        }
        result
    }

    /// 把 TreeItemData 节点（含 children 递归）转换为 TreeSelect 树节点
    fn tree_select_node_from_item(item: &dyn crate::component::widget::tree::TreeItemData) -> crate::component::widget::tree_select::TreeSelectNode {
        crate::component::widget::tree_select::TreeSelectNode {
            label: item.display_value(),
            value: item.key(),
            children: item.children().iter().map(|c| Self::tree_select_node_from_item(c.as_ref())).collect(),
        }
    }

    /// 向 TreeSelect 组件注入树数据（数据绑定同步用，与 set_cascader_data 同源）。
    /// 仅当目标 widget 是 TreeSelect（顶层或**任意容器**的内部子件）时成功。
    pub fn set_tree_select_data(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        let nodes: Vec<crate::component::widget::tree_select::TreeSelectNode> = items.into_iter()
            .map(|item| {
                let wrapped = crate::component::widget::tree::AnyTreeItemData::new(item);
                Self::tree_select_node_from_item(&wrapped)
            })
            .collect();
        self.set_tree_select_nodes(widget_id, nodes, Vec::new())
    }

    /// 向 TreeSelect 组件设置树节点数据与已勾选叶子集合（重建恢复与命令式注入共用）
    pub fn set_tree_select_nodes(&mut self, widget_id: u64, nodes: Vec<crate::component::widget::tree_select::TreeSelectNode>, checked: Vec<String>) -> bool {
        let apply = |ts: &mut crate::component::widget::tree_select::TreeSelect| {
            ts.set_nodes(nodes.clone());
            if !checked.is_empty() {
                ts.set_checked_values(checked.clone());
            }
        };
        if let Some(widget) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget.lock()
                && let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                    let was_empty = ts.nodes.is_empty();
                    apply(ts);
                    self.dirty_widgets.insert(widget_id);
                    if was_empty {
                        self.needs_full_render = true;
                    }
                    return true;
                }
        // 顶层 widgets 找不到：下钻容器内部子件（与 set_list_data_any 同一条出口）
        self.with_inner_widget_mut(widget_id, move |w| {
            if let Some(ts) = w.as_any_mut().downcast_mut::<crate::component::widget::tree_select::TreeSelect>() {
                ts.set_nodes(nodes);
                if !checked.is_empty() {
                    ts.set_checked_values(checked);
                }
                Some(true)
            } else {
                None
            }
        })
    }

    /// 收集所有 TreeSelect 的树数据与已勾选叶子集合（顶层与 ScrollView 内部），供 resize 重建后恢复
    pub fn get_all_tree_select_data(&self) -> Vec<(u64, Vec<crate::component::widget::tree_select::TreeSelectNode>, Vec<String>)> {
        let mut result = Vec::new();
        let collect = |ts: &crate::component::widget::tree_select::TreeSelect, id: u64, out: &mut Vec<(u64, Vec<crate::component::widget::tree_select::TreeSelectNode>, Vec<String>)>| {
            if !ts.nodes.is_empty() {
                let checked: Vec<String> = ts.value_csv().split(',').map(|s| s.to_string()).filter(|s| !s.is_empty()).collect();
                out.push((id, ts.nodes.clone(), checked));
            }
        };
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(ts) = w.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                    collect(ts, *id, &mut result);
                }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock()
                            && let Some(ts) = iw.as_any().downcast_ref::<crate::component::widget::tree_select::TreeSelect>() {
                                collect(ts, iid, &mut result);
                            }
                    }
                }
            }
        }
        result
    }

    pub fn get_select_selected_index(&self, widget_id: u64) -> Option<usize> {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(w) = widget_ptr.lock()
                && let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    return Some(select.selected_index);
                }
        None
    }

    pub fn set_select_selected_index(&mut self, widget_id: u64, index: usize) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && index < select.options.len() {
                        select.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>()
                    && index < radio.options.len() {
                        radio.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
            }
        false
    }

    /// 应用某 Select 的多选选中索引集合（重建恢复用）。
    pub fn set_select_selected_indices(&mut self, widget_id: u64, indices: Vec<usize>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                    && select.is_multiple {
                        select.set_selected_indices(indices);
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
        // 顶层 widgets 找不到：下钻 ScrollView 内部缓存（内部 Select 不注册到顶层）
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock()
                            && let Some(select) = inner_w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>()
                                && select.is_multiple {
                                    select.set_selected_indices(indices);
                                    self.needs_full_render = true;
                                    return true;
                                }
                        return false;
                    }
        }
        false
    }

    /// 收集所有多选 Select 当前选中的原始索引集合（顶层与 ScrollView 内部），供重建后恢复。
    pub fn get_all_select_multi_states(&self) -> Vec<(u64, Vec<usize>)> {
        let mut out = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>()
                    && select.is_multiple && !select.selected_set.is_empty() {
                        out.push((*id, select.selected_set.clone()));
                    }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock()
                            && let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>()
                                && select.is_multiple && !select.selected_set.is_empty() {
                                    out.push((iid, select.selected_set.clone()));
                                }
                    }
                }
            }
        }
        out
    }

    pub fn get_all_select_states(&self) -> Vec<(u64, usize)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    result.push((*id, select.selected_index));
                }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                    result.push((*id, radio.selected_index));
                }
                // ScrollView 内部的 Select/RadioGroup 不在顶层 widgets 中，需一并收集，
                // 否则重建（resize/reload）后其选中状态会丢失。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                                result.push((iid, select.selected_index));
                            }
                            if let Some(radio) = iw.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                                result.push((iid, radio.selected_index));
                            }
                        }
                    }
                }
            }
        }
        result
    }

    pub fn get_all_select_options(&self) -> Vec<(u64, Vec<crate::component::widget::select::SelectOption>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>()
                    && !select.options.is_empty() {
                        result.push((*id, select.options.clone()));
                    }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>()
                    && !radio.options.is_empty() {
                        result.push((*id, radio.options.clone()));
                    }
                // ScrollView 内部的 Select/RadioGroup 不在顶层 widgets 中，需一并收集选项，
                // 否则重建（resize/reload）后内部 Select 的 {{options}} 绑定会丢失（下拉为空）。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock() {
                            if let Some(select) = iw.as_any().downcast_ref::<crate::component::widget::select::Select>()
                                && !select.options.is_empty() {
                                    result.push((iid, select.options.clone()));
                                }
                            if let Some(radio) = iw.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>()
                                && !radio.options.is_empty() {
                                    result.push((iid, radio.options.clone()));
                                }
                        }
                    }
                }
            }
        }
        result
    }

    // =====  运行期态自述回注（取代逐组件手写快照对）=====

    /// 采集**全部**组件自述的运行期态（整树重建前调用）。
    ///
    /// 与旧的 `get_all_select_states` / `get_all_splitter_ratios` 那类手写采集的区别：本函数沿
    /// [`Widget::child_widget_entries`] 这一条通用递归下钻，**没有容器类型白名单**——新容器只覆写
    /// 钩子就自动被覆盖，不会再出现「只扫顶层 ⇒ 嵌在 Splitter 面板里的 Tab 选中页必丢」这类
    /// 覆盖面漂移。`bound_attrs` 按 widget id 交出该件声明了 `{{}}` 的属性名，供组件判断某态
    /// 是否已归模型所有（详见 [`Widget::runtime_state_snapshot`]）。
    pub fn collect_runtime_states(&self, bound_attrs: &HashMap<u64, Vec<String>>) -> Vec<(u64, RuntimeState)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::walk_runtime_states(&**w, *id, bound_attrs, &mut result);
            }
        }
        result
    }

    /// 单子件递归：先收本件自述态，再下钻其内部子件（深度优先，顺序无意义）。
    fn walk_runtime_states(
        widget: &dyn Widget,
        id: u64,
        bound_attrs: &HashMap<u64, Vec<String>>,
        out: &mut Vec<(u64, RuntimeState)>,
    ) {
        let empty: Vec<String> = Vec::new();
        if let Some(state) = widget.runtime_state_snapshot(bound_attrs.get(&id).unwrap_or(&empty)) {
            out.push((id, state));
        }
        for (cid, cwp) in widget.child_widget_entries() {
            if let Ok(cw) = cwp.lock() {
                Self::walk_runtime_states(&**cw, cid, bound_attrs, out);
            }
        }
    }

    /// 整树重建后回注运行期态（须在数据重同步与 `{{}}` 绑定重放**之后**调用，否则会被
    /// 后到的绑定盖掉）。按 id 定位：顶层命中即取，未命中沿与抓取时**同一条**递归
    /// （`find_widget_deep``）下钻，杜绝「抓得到、放不回去」。
    /// 件在新树里不存在（该处被删 / 换成了别的 tag）则静默丢弃该载荷。
    pub fn apply_runtime_states(&mut self, entries: Vec<(u64, RuntimeState)>) {
        for (widget_id, state) in entries {
            let ptr = match self.widgets.get(&widget_id) {
                Some(p) => p.clone(),
                None => match self.find_widget_deep(widget_id) {
                    Some(p) => p,
                    None => continue,
                },
            };
            // 先在锁内回注字段并产出/收起浮层，锁外再动
            // 注册表的 Overlay 表（避免持 widget 锁调注册表方法引发的嵌套顺序问题）。
            let mut overlay_entry: Option<OverlayEntry> = None;
            let mut needs_unregister = false;
            if let Ok(mut w) = ptr.lock() {
                w.restore_runtime_state(state);
                // 回注可能改变外观（折叠箭头 / 选中高亮 / 光标），标脏让增量路径也重绘。
                self.dirty_widgets.insert(widget_id);
                // 浮层宿主统一同步：按回注后的真实显隐向，重注册（拖过的框用回注后的坐标
                // 产出新条目）或注销（DSL 声明可见但重建前已被运行期关掉的不再复活）。
                // 兼并清理对非宿主 / 无孤儿场景是 no-op，与旧 hide_dialog / hide_drawer /
                // hide_speed_dial / hide_float_layout 的清理面并集一致。
                match w.overlay_host_state() {
                    Some(h) if h.is_visible => {
                        overlay_entry = w.show_host_create_overlay(widget_id, self.window_width, self.window_height);
                    }
                    Some(_) => {
                        needs_unregister = w.hide_host();
                    }
                    None => {}
                }
            }
            if let Some(entry) = overlay_entry {
                self.register_overlay(entry);
            }
            if needs_unregister {
                self.unregister_overlay(widget_id);
                self.purge_host_child_overlays(widget_id);
                self.overlay_inner_sources.remove(&widget_id);
            }
        }
    }

    /// 按 id 沿 [`Widget::child_widget_entries`] 递归取内部子件（迭代 + 栈，避免深层嵌套递归过深）。
    /// 与 [`collect_runtime_states`](Self::collect_runtime_states) 共用同一条递归口径是刻意为之：
    /// 只要容器覆写了钩子，抓取与回注就必然同时覆盖到它的子件。
    fn find_widget_deep(&self, widget_id: u64) -> Option<WidgetPtr> {
        let mut stack: Vec<WidgetPtr> = self.widgets.values().cloned().collect();
        while let Some(ptr) = stack.pop() {
            let Ok(w) = ptr.lock() else { continue };
            for (cid, cwp) in w.child_widget_entries() {
                if cid == widget_id {
                    return Some(cwp);
                }
                stack.push(cwp);
            }
        }
        None
    }

    /// **容器内部子件**按数值 id 定位的唯一入口（数据/选项回灌共用）。
    ///
    /// 两趟：
    /// 1. 逐个顶层宿主问 [`Widget::inner_widget_by_numeric_id`]（保留各宿主自己的命中优先级，如 Tab
    ///    的「当前可见页优先」）；
    /// 2. 未命中再沿 [`Widget::child_widget_entries`] 全递归（[`find_widget_deep`](Self::find_widget_deep)）
    ///    兜底，覆盖「Dialog 里再套 ScrollView/Splitter」这类宿主自持子件的宿主。
    ///
    /// 存在的理由：`data:` / `options:` / `model:` 的回灌此前在**每个** setter 里手写一份 downcast
    /// 容器白名单，且各处清单不一致——List/Tree/Table/Cascader/TreeSelect 五支只认
    /// Tab/ScrollView/Splitter（**穿不进 Dialog/Drawer/FloatLayout**），Select options 一支反而只认
    /// 浮层（**穿不进 Tab**）。同一子件上「标量 `{{}}` 生效、集合绑定静默失效」即此成因（标量走
    /// `set_widget_attr`，那条早已按宿主 `set_inner_widget_attr` 穿透）。改为一条通用寻址后，
    /// **新增容器只要覆写 `child_widget_entries` 就自动被回灌覆盖**，与  运行期态递归同哲学。
    fn locate_inner_widget(&self, widget_id: u64) -> Option<WidgetPtr> {
        self.locate_inner_widget_with_host(widget_id).map(|(_, _, ptr)| ptr)
    }

    /// 定位内部子件并同时带回**宿主标脏口径**：`(顶层宿主 id, 宿主是否 ScrollView, 子件指针)`。
    ///
    /// 两趟寻址与 [`locate_inner_widget`](Self::locate_inner_widget) 逐条等价，差别只在于记下
    /// 命中的顶层宿主：第 1 趟语义天然对齐（命中即本顶层宿主所持）；第 2 趟全递归兜底只知
    /// 根节点，把根节点的「宿主 id / 是否 ScrollView」原样带给其下子件——嵌套容器里的内件
    /// 只认顶层宿主，保守走全量。
    fn locate_inner_widget_with_host(&self, widget_id: u64) -> Option<(u64, bool, WidgetPtr)> {
        for (host_id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(found) = w.inner_widget_by_numeric_id(widget_id) {
                    return Some((*host_id, w.is_scroll_view(), found));
                }
        }
        let mut stack: Vec<(u64, bool, WidgetPtr)> = self
            .widgets
            .iter()
            .map(|(id, ptr)| {
                let is_scroll = ptr.lock().map(|w| w.is_scroll_view()).unwrap_or(false);
                (*id, is_scroll, ptr.clone())
            })
            .collect();
        while let Some((host_id, is_scroll, ptr)) = stack.pop() {
            let Ok(w) = ptr.lock() else { continue };
            for (cid, cwp) in w.child_widget_entries() {
                if cid == widget_id {
                    return Some((host_id, is_scroll, cwp));
                }
                stack.push((host_id, is_scroll, cwp));
            }
        }
        None
    }

    /// 对「不进主注册表的容器内部子件」执行一次可变操作（数据/选项回灌共用出口）。
    ///
    /// 闭包返回 `None` = 同 id 命中但不是目标组件（回 `false`，与旧白名单分支一致）；
    /// `Some(changed)` = 已应用到目标件，`changed` 表示数据**是否真的发生变化**。函数返回值仍是
    /// 「是否命中」——调用方（如 Repeater 展开记账）靠它判分支，不能与「是否变更」混为一谈。
    ///
    /// 标脏按宿主类型区分，与 [`Self::with_widget_by_id`] / [`Self::set_inner_attr_penetrating`]
    /// 既有约定同口径，且**只在 `changed` 时落脏**：
    /// - ScrollView 宿主：内容在脏区体系内，标脏宿主即可，宿主渲染路径顺带重绘内部子件；
    /// - Splitter / Tab 面板宿主：登记内件布局盒为局部脏区，走宿主增量提交；
    /// - 浮层宿主（Dialog / Drawer / FloatLayout）：不在基础层增量提交路径内，仍须整帧重绘。
    ///
    /// ⚠ 旧实现命中即 `needs_full_render = true`、不看数据是否变：未 opt-in 脏集的视图每轮全量
    /// 回灌都会把 ScrollView 内的 Repeater 重推一遍同值数据 ⇒ 每拍被迫整帧渲染（「每帧全量」风暴）。
    /// 锁被占/件不存在返回 `false`。
    fn with_inner_widget_mut(
        &mut self,
        widget_id: u64,
        apply: impl FnOnce(&mut dyn Widget) -> Option<bool>,
    ) -> bool {
        let Some((host_id, host_is_scroll, ptr)) = self.locate_inner_widget_with_host(widget_id) else {
            return false;
        };
        let Ok(mut w) = ptr.lock() else { return false };
        // 两层解引用：先卸 `MutexGuard`、再卸 `Box`（`&mut *w` 只会停在 `&mut Box<dyn Widget>`）
        let inner: &mut dyn Widget = &mut **w;
        let before_count = inner
            .as_any()
            .downcast_ref::<crate::component::widget::repeater::Repeater>()
            .map(|r| r.rendered_count());
        let Some(changed) = apply(inner) else { return false };
        let shrank = inner
            .as_any()
            .downcast_ref::<crate::component::widget::repeater::Repeater>()
            .map(|r| before_count.is_some_and(|b| r.rendered_count() < b))
            .unwrap_or(false);
        if changed {
            if host_is_scroll {
                self.mark_dirty(host_id);
                // 收缩后的旧行没有对应 widget 参与增量重绘，必须整帧清底防止残影/画面切换。
                if shrank {
                    self.needs_full_render = true;
                }
            } else if self.host_is_overlay(host_id) {
                self.mark_dirty_full(host_id);
            } else {
                // 非浮层、非 ScrollView 宿主内件数据变更：登记其布局盒为局部重绘区，取代整帧。
                let (ix, iy) = inner.get_position();
                let (iw, ih) = inner.get_size();
                self.dirty_widgets.insert(host_id);
                if iw > 0.0 && ih > 0.0 {
                    self.record_dirty_region(host_id, (ix, iy, iw, ih));
                } else {
                    self.needs_full_render = true;
                }
            }
        }
        true
    }

    /// 收集各「数据驱动」TabControl 的动态页数据（仅经 `set_pages_from_data` 注入过的页），
    /// 连同其当前选中索引，供整树重建后回注。静态 DSL 页随树自然重建（`data_pages_snapshot()`
    /// 返回 None）故被过滤，绝不干预——避免把内联内容页误擦为仅标题页。
    /// 递归下钻 Splitter/ScrollView 面板——设计器编辑区 `editor_tabs` 嵌在 Splitter 里、
    /// 不在顶层 `widgets`，只扫顶层会让重建后新实例零页（render 早退，编辑区整块黑）。
    pub fn get_all_data_tab_pages(&self) -> Vec<(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_data_tab_pages(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件动态页收集（命中数据驱动 Tab 即记；并递归下钻 Splitter/ScrollView/Tab 页内子件，
    /// 与 `collect_splitter_ratios` 同口径）。
    fn collect_data_tab_pages(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)>) {
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            if let Some((pages, selected, split)) = tab.data_pages_snapshot() {
                out.push((id, pages, selected, split));
            }
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_data_tab_pages(&**iw, iid, out);
                }
            }
        }
    }

    /// 重建后回注各数据驱动 TabControl 的动态页并恢复选中索引。须在数据回填完成后再走
    /// 选中索引类回注（含  的运行期态递归），使索引钳制到有效页范围内。
    /// 顶层未命中经 `find_nested_widget` 下钻 Splitter/ScrollView/Tab 面板子件回注。
    pub fn restore_data_tab_pages(&mut self, entries: &[(u64, Vec<crate::component::widget::tab::TabDynamicPage>, usize, crate::component::widget::tab::TabSplitState)]) {
        for (widget_id, pages, selected, split) in entries {
            if let Some(widget_ptr) = self.widgets.get(widget_id)
                && let Ok(mut w) = widget_ptr.lock()
                    && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        tab.restore_data_pages(pages.clone(), *selected, split.clone());
                        continue;
                    }
            if let Some(inner) = self.find_nested_widget(*widget_id)
                && let Ok(mut w) = inner.lock()
                    && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                        tab.restore_data_pages(pages.clone(), *selected, split.clone());
                    }
        }
    }

    /// 采集各可滚组件的 `(组件 id, 纵向偏移, 横向偏移)`。
    ///
    /// 横向一并采集：resize/reload 走 clear + 整树重建，只存纵向会让 Table 横向滚动条、
    /// ScrollView 叠加横条、Tab 标签条横向位置在窗口变化后全部弹回最左。
    pub fn get_all_scroll_offsets(&self) -> Vec<(u64, f32, f32)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_scroll_offsets(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件滚动偏移收集（递归下钻 ScrollView 内部）
    fn collect_scroll_offsets(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, f32, f32)>) {
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            if scroll.scroll_offset > 0.0 || scroll.scroll_offset_x > 0.0 {
                out.push((id, scroll.scroll_offset, scroll.scroll_offset_x));
            }
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            if tab.scroll_offset > 0.0 || tab.strip_scroll > 0.0 {
                out.push((id, tab.scroll_offset, tab.strip_scroll));
            }
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        // Splitter 自身无滚动，但面板子件会有（ScrollView/List/Tree/Table），
        // 且它们不在主注册表里——不逐面板下钻，resize 重建后这些子件的滚动位置全部弹回起点。
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_scroll_offsets(&**iw, iid, out);
                }
            }
            return;
        }
        // (纵向, 横向)：List/Tree 无横向溢出能力，第二项恒为 0
        let (offset, offset_x) = if let Some(list) = widget.as_any().downcast_ref::<crate::component::widget::list::List>() {
            (list.scroll_offset, 0.0)
        } else if let Some(grid) = widget.as_any().downcast_ref::<crate::component::widget::grid_view::GridView>() {
            // 网格只有纵向溢出（列数由宽度决定），横项恒 0，与 List/Tree 同档
            (grid.scroll_offset, 0.0)
        } else if let Some(tree) = widget.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
            (tree.scroll_offset, 0.0)
        } else if let Some(table) = widget.as_any().downcast_ref::<crate::component::widget::table::Table>() {
            (table.scroll_offset_y, table.scroll_offset_x)
        } else if let Some(code) = widget.as_any().downcast_ref::<crate::component::widget::code::Code>() {
            // 整树重建（resize/reload）后保住编辑器纵向滚动位置（Code 无横向溢出滚动条语义）。
            (code.scroll_y, 0.0)
        } else {
            (0.0, 0.0)
        };
        if offset > 0.0 || offset_x > 0.0 {
            out.push((id, offset, offset_x));
        }
    }

    /// 重建后恢复各组件的滚动偏移（纵/横两轴）。
    ///
    /// 必须在 List/Tree/Table 的数据恢复之后调用：这些组件的可滚范围由条目数与行高
    /// 算出，若条目尚未回填则 max=0，钳制会把旧偏移直接压成 0（等于没恢复）。
    pub fn restore_scroll_offsets(&mut self, offsets: &[(u64, f32, f32)]) {
        for (widget_id, offset, offset_x) in offsets {
            if *offset <= 0.0 && *offset_x <= 0.0 {
                continue;
            }
            self.apply_scroll_offset_by_id(*widget_id, *offset, *offset_x);
        }
    }

    /// 重建前快照各 Splitter 的运行期分隔边界（全部分隔条）。
    /// 整树重建后新实例复位为 DSL 声明值，拖定比例不回注则最大化/resize 后面板比例丢失。
    /// `boundaries` 为各条中心比例（长度 = 分隔条数）。
    ///
    /// 递归下钻——S4 起面板内可再嵌 Splitter（内层件不在顶层 `widgets` 里），
    /// 只扫顶层则嵌套件的比例在 resize 后丢失；ScrollView/Tab 内的 Splitter 同此一并覆盖。
    pub fn get_all_splitter_ratios(&self) -> Vec<(u64, Vec<f32>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_splitter_ratios(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件分隔边界收集（递归下钻 Splitter / ScrollView / TabControl 的内部子件）
    fn collect_splitter_ratios(widget: &dyn Widget, id: u64, out: &mut Vec<(u64, Vec<f32>)>) {
        if let Some(sp) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            out.push((id, sp.boundaries.clone()));
            for (iid, iwp) in sp.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_splitter_ratios(&**iw, iid, out);
                }
            }
        }
    }

    /// 重建后回注 Splitter 分隔边界。set_boundaries 逐条夹取并 relayout
    /// 面板子件；无变化则不标脏。
    pub fn restore_splitter_ratio(&mut self, widget_id: u64, boundaries: &[f32]) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(sp) = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let changed = sp.boundaries.len() == boundaries.len()
                        && sp.boundaries.iter().zip(boundaries).any(|(a, b)| (a - b).abs() > 1e-4);
                    if changed {
                        sp.set_boundaries(boundaries);
                        self.dirty_widgets.insert(widget_id);
                    }
                    return true;
                }
        // 嵌套 Splitter 不在顶层 widgets 里，需经宿主容器下钻寻址
        //（内部子件不在脏区体系内，改比例后要整帧重绘才能体现新分隔）
        if let Some(inner_widget) = self.find_nested_widget(widget_id)
            && let Ok(mut iw) = inner_widget.lock()
                && let Some(sp) = iw.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>() {
                    let changed = sp.boundaries.len() == boundaries.len()
                        && sp.boundaries.iter().zip(boundaries).any(|(a, b)| (a - b).abs() > 1e-4);
                    if changed {
                        sp.set_boundaries(boundaries);
                        self.needs_full_render = true;
                        return true;
                    }
                }
        false
    }

    /// 在「容器内部子件」中按 id 查 widget：顶层 `widgets` 未命中时，依次下钻
    /// ScrollView / TabControl / Splitter（三者都持有不进主注册表的内部子件）。
    /// 供重建态回注家族（滚动偏移 / Tree 展开态 / 分隔边界）共用。
    fn find_nested_widget(&self, widget_id: u64) -> Option<WidgetPtr> {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock() {
                let found = if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    scroll.find_widget_by_id(widget_id)
                } else if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                    tab.find_widget_by_id(widget_id)
                } else if let Some(sp) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
                    sp.find_widget_by_id(widget_id)
                } else {
                    None
                };
                if found.is_some() {
                    return found;
                }
            }
        }
        None
    }

    /// 按 id 写入滚动偏移：先查顶层 widgets，未命中再下钻 ScrollView 内部缓存
    /// （与 set_select_options 同模式）
    fn apply_scroll_offset_by_id(&mut self, widget_id: u64, offset: f32, offset_x: f32) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && Self::apply_scroll_offset(&mut **w, offset, offset_x) {
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock()
                            && Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                // 内部子组件不在脏区体系内，需整帧重绘才能体现偏移
                                self.needs_full_render = true;
                                return true;
                            }
                        return false;
                    }
        }
        // 再下钻 TabControl 各页缓存组件（同样不在脏区体系内，需整帧重绘）
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && let Some(inner_widget) = tab.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock()
                            && Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                self.needs_full_render = true;
                                return true;
                            }
                        return false;
                    }
        }
        // 最后下钻 Splitter 面板子件（`find_widget_by_id` 已递归，嵌套面板一并覆盖）
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && let Some(inner_widget) = splitter.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock()
                            && Self::apply_scroll_offset(&mut **inner_w, offset, offset_x) {
                                self.needs_full_render = true;
                                return true;
                            }
                        return false;
                    }
        }
        false
    }

    /// 按组件类型写回滚动偏移，各组件内部自行按新的可滚范围钳制。
    /// 横向偏移仅对有横滚能力的组件生效（ScrollView / Tab 标签条 / Table）。
    fn apply_scroll_offset(widget: &mut dyn Widget, offset: f32, offset_x: f32) -> bool {
        if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
            scroll.restore_scroll_offset(offset);
            scroll.restore_scroll_offset_x(offset_x);
            return true;
        }
        if let Some(tab) = widget.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
            // 逐轴守卫：仅有横向偏移时不能把 scroll_offset 写 0（会抹掉纵向位置）
            if offset > 0.0 {
                tab.scroll_offset = offset;
            }
            tab.restore_strip_scroll(offset_x);
            return true;
        }
        if let Some(list) = widget.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
            list.restore_scroll_offset(offset);
            return true;
        }
        // 重建后回注网格滚动位（内部按新的可滚上限钳制，与 List 同一条恢复腿）
        if let Some(grid) = widget.as_any_mut().downcast_mut::<crate::component::widget::grid_view::GridView>() {
            grid.restore_scroll_offset(offset);
            return true;
        }
        if let Some(tree) = widget.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
            tree.restore_scroll_offset(offset);
            return true;
        }
        if let Some(table) = widget.as_any_mut().downcast_mut::<crate::component::widget::table::Table>() {
            table.restore_scroll_offset(offset);
            table.restore_scroll_offset_x(offset_x);
            return true;
        }
        if let Some(code) = widget.as_any_mut().downcast_mut::<crate::component::widget::code::Code>() {
            // 回注纵向滚动（Code 内部按 max_scroll 夹取）。
            code.restore_scroll_offset(offset);
            return true;
        }
        false
    }

    /// 收集所有 Tree 的展开节点路径与选中路径（顶层 + ScrollView/TabControl 内部缓存），
    /// 供整树重建后恢复。窗口最大化/还原会 `clear()` 重建，新 Tree 实例默认全部折叠且无选中，
    /// 故必须在重建前抓取展开/选中态。枚举范围与恢复一致，都需下钻容器内部（同 scroll offsets）。
    pub fn get_all_tree_states(&self) -> Vec<TreeStateSnapshot> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                Self::collect_tree_states(&**w, *id, &mut result);
            }
        }
        result
    }

    /// 单组件 Tree 状态收集（递归下钻 ScrollView/TabControl/Splitter 内部）
    fn collect_tree_states(widget: &dyn Widget, id: u64, out: &mut Vec<TreeStateSnapshot>) {
        if let Some(tree) = widget.as_any().downcast_ref::<crate::component::widget::tree::Tree>() {
            out.push((id, tree.collect_expanded_paths(), tree.get_selected_path().map(|p| p.to_vec())));
            return;
        }
        if let Some(scroll) = widget.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
            for (iid, iwp) in scroll.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
            return;
        }
        if let Some(tab) = widget.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
            for (iid, iwp) in tab.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
            return;
        }
        // Splitter 面板子件（含嵌套 Splitter）同样按 id 快照 Tree 展开/选中态
        if let Some(splitter) = widget.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>() {
            for (iid, iwp) in splitter.inner_widget_entries() {
                if let Ok(iw) = iwp.lock() {
                    Self::collect_tree_states(&**iw, iid, out);
                }
            }
        }
    }

    /// 整树重建（且 Tree 数据已回填）后恢复各 Tree 的展开与选中状态。
    /// 必须在 set_tree_data_* 之后调用：数据尚未回填时路径无节点可展开/选中。
    pub fn restore_tree_states(&mut self, snapshots: &[TreeStateSnapshot]) {
        for (widget_id, expanded, selected) in snapshots {
            if expanded.is_empty() && selected.is_none() {
                continue;
            }
            self.apply_tree_state_by_id(*widget_id, expanded, selected);
        }
    }

    /// 按 id 写回 Tree 展开/选中态：先查顶层 widgets，未命中再经 `find_nested_widget`
    /// 下钻 ScrollView/TabControl/Splitter 内部缓存。
    fn apply_tree_state_by_id(&mut self, widget_id: u64, expanded: &[Vec<usize>], selected: &Option<Vec<usize>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.restore_expanded_paths(expanded);
                    tree.restore_selected_path(selected);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
        if let Some(inner_widget) = self.find_nested_widget(widget_id)
            && let Ok(mut guard) = inner_widget.lock()
                && let Some(tree) = guard.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.restore_expanded_paths(expanded);
                    tree.restore_selected_path(selected);
                    let (ix, iy) = tree.get_position();
                    let (rw, rh) = tree.get_size();
                    drop(guard);
                    // 嵌套 Tree 展开/选中变化：登记其布局盒为宿主局部脏区，取代整帧重绘。
                    if let Some((host_id, _, _)) = self.locate_inner_widget_with_host(widget_id)
                        && rw > 0.0 && rh > 0.0 {
                            self.dirty_widgets.insert(host_id);
                            self.record_dirty_region(host_id, (ix, iy, rw, rh));
                        } else {
                            self.needs_full_render = true;
                        }
                    return true;
                }
        false
    }

    pub fn get_widget_id_by_binding(&self, field_name: &str) -> Option<u64> {
        self.reverse_bindings.iter()
            .find(|(_, name)| *name == field_name)
            .map(|(id, _)| *id)
    }

    /// 查找第一个 Popup 类型的 widget id
    pub fn find_popup_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::popup::Popup>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 换肤样式重放：把烘好的组件树里的样式同步到各 widget 内部持有的组件模板。
    ///
    /// 自绘模板子件不在主 widget 表内，单靠 `set_widget_attr` 触不到；
    /// 这里统一走 [`Widget::sync_template_styles`] 钩子，不重建 widget、不按类型特例分发。
    pub fn reapply_template_styles(&mut self, components: &[Component]) {
        fn walk(comps: &[Component], reg: &mut WidgetRegistry) {
            for c in comps {
                if let Some(ptr) = reg.widgets.get(&c.id)
                    && let Ok(mut w) = ptr.lock() {
                        w.sync_template_styles(c);
                    }
                walk(&c.children, reg);
            }
        }
        walk(components, self);
    }

    /// 按 name 查找 Popup 的 widget id（上下文菜单需定位到指定命名的 Popup）
    pub fn find_popup_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(p) = w.as_any().downcast_ref::<crate::component::widget::popup::Popup>()
                    && p.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    /// 查找第一个 Dialog 类型的 widget id
    pub fn find_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 按 name 查找 Dialog 的 widget id（供按名显隐门面使用，镜像 find_speed_dial_by_name）
    pub fn find_dialog_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>()
                    && dialog.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    /// 查找第一个 Drawer 类型的 widget id
    pub fn find_drawer_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    pub fn find_canvas_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 收集主注册表中**全部** Canvas 的 id（多画布场景需逐个绘制）
    pub fn find_all_canvas_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some() {
                    ids.push(*id);
                }
        }
        ids
    }

    /// 收集主注册表中**全部** Html 组件的 webview 叠加参数。
    ///
    /// 每项为 `(handle, content, x, y, w, h, visible, new_window, hosts)`：`x/y/w/h` 为窗口客户区**逻辑像素**
    /// （顶层 widget 的 layout 已解析为绝对坐标），交由平台侧按 scale_factor 换算物理像素。
    /// 供 [`crate::ui::widget_factory::WidgetFactory::sync_html_for_view`] 在建树/resize/
    /// 局部刷新后逐个幂等 upsert。
    ///  #14：同时穿透 ScrollView 内层 Html，把内容坐标折算为屏幕坐标并裁剪可见性。
    #[allow(clippy::type_complexity)]
    pub fn collect_html_ops(&self) -> Vec<(String, crate::platform::HtmlContent, f32, f32, f32, f32, bool, String, String)> {
        let mut out = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(html) = w.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                    let (x, y) = html.get_position();
                    let (width, height) = html.get_size();
                    out.push((
                        html.handle.clone(),
                        html.content(),
                        x,
                        y,
                        width,
                        height,
                        html.visible,
                        html.new_window.clone(),
                        html.hosts.clone(),
                    ));
                }
                // ScrollView 内层 Html：跟随滚动平移（#14）。
                // 内容空间 y 减去 scroll_offset 得屏幕 y；超出 ScrollView 视口则隐藏。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let offset = scroll.scroll_offset;
                    let offset_x = scroll.scroll_offset_x;
                    let vp_top = scroll.y;
                    let vp_bottom = scroll.y + scroll.height;
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                                let (cx, cy) = (html.x, html.y);
                                let (w, h) = (html.width, html.height);
                                let screen_x = cx - offset_x;
                                let screen_y = cy - offset;
                                // 与视口有交集才可见（webview 不支持裁剪，完全离屏时隐藏）
                                let in_viewport = screen_y + h > vp_top && screen_y < vp_bottom;
                                out.push((
                                    html.handle.clone(),
                                    html.content(),
                                    screen_x,
                                    screen_y,
                                    w,
                                    h,
                                    html.visible && in_viewport,
                                    html.new_window.clone(),
                                    html.hosts.clone(),
                                ));
                            }
                    }
                }
            }
        }
        out
    }

    /// 按字符串句柄（= Html 组件的 DSL `id`）查找其在主注册表中的数字 widget id。
    ///
    /// 供原生侧回投的 Html 事件（`@load`/`@message` 等）经 `handle` 定位到具体组件，
    /// 再组装 `Event{widget_id}` 走 `WidgetFactory::dispatch_event` 路由。穿透 ScrollView 内层。
    pub fn find_html_widget_id_by_handle(&self, handle: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(html) = w.as_any().downcast_ref::<crate::component::widget::html::Html>()
                    && html.handle == handle {
                        return Some(*id);
                    }
                // 穿透 ScrollView 内层查找（#14）
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>()
                                && html.handle == handle {
                                    return Some(tid);
                                }
                    }
                }
            }
        }
        None
    }

    /// 更新指定 ScrollView 内所有 Html 叠加层的屏幕位置与可见性（#14 滚动跟随）。
    ///
    /// 在 `handle_mouse_wheel` / `handle_mouse_drag` 中 ScrollView 滚动偏移变化后调用。
    /// 调用方须持有该 ScrollView widget 的锁（故参数为 `&ScrollView`）；平台函数是全局无锁调用，
    /// 不会与 widget 锁构成死锁。仅当 `webview_available()` 且 window_id 可得时执行。
    pub fn update_html_overlay_for_scroll(scroll: &crate::component::widget::scrollview::ScrollView) {
        if !crate::platform::webview_available() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_current_window_id() else {
            return;
        };
        let offset = scroll.scroll_offset;
        let offset_x = scroll.scroll_offset_x;
        let vp_top = scroll.y;
        let vp_bottom = scroll.y + scroll.height;
        for (_, inner) in scroll.inner_widget_entries() {
            if let Ok(iw) = inner.lock()
                && let Some(html) = iw.as_any().downcast_ref::<crate::component::widget::html::Html>() {
                    let screen_x = html.x - offset_x;
                    let screen_y = html.y - offset;
                    let in_viewport = screen_y + html.height > vp_top && screen_y < vp_bottom;
                    crate::platform::html_set_bounds(&html.handle, window_id, screen_x, screen_y, html.width, html.height);
                    crate::platform::html_set_visible(&html.handle, window_id, html.visible && in_viewport);
                }
        }
    }

    /// 收集主注册表中**全部**已设 src 的 Video 组件的原生 `<video>` 叠加参数（仅 Web 使用）。
    ///
    /// 每项为 `(handle, src_path, x, y, w, h, autoplay, loop, volume)`：`x/y/w/h` 为窗口客户区
    /// 逻辑像素（顶层 widget 的 layout 已解析为绝对坐标），交由平台侧换算物理像素。
    /// 穿透 ScrollView 内层 Video，把内容坐标折算为屏幕坐标并裁剪可见性（同 Html）。
    #[allow(clippy::type_complexity)]
    pub fn collect_video_ops(&self) -> Vec<(String, String, f32, f32, f32, f32, bool, bool, f32, bool)> {
        let mut out = Vec::new();
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(video) = w.as_any().downcast_ref::<crate::component::widget::video::Video>()
                    && let Some(src) = &video.src {
                        let (x, y) = video.get_position();
                        let (width, height) = video.get_size();
                        out.push((
                            video.handle.clone(),
                            src.clone(),
                            x, y, width, height,
                            video.autoplay, video.loop_play, video.volume,
                            true,
                        ));
                    }
                // ScrollView 内层 Video：跟随滚动平移。
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    let offset = scroll.scroll_offset;
                    let offset_x = scroll.scroll_offset_x;
                    let vp_top = scroll.y;
                    let vp_bottom = scroll.y + scroll.height;
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>()
                                && let Some(src) = &video.src {
                                    let screen_x = video.x - offset_x;
                                    let screen_y = video.y - offset;
                                    let in_viewport = screen_y + video.height > vp_top && screen_y < vp_bottom;
                                    out.push((
                                        video.handle.clone(),
                                        src.clone(),
                                        screen_x, screen_y, video.width, video.height,
                                        video.autoplay, video.loop_play, video.volume,
                                        in_viewport,
                                    ));
                                }
                    }
                }
            }
        }
        out
    }

    /// 按字符串句柄（= Video 组件的 DSL `id`）查找其在主注册表中的数字 widget id（穿透 ScrollView 内层）。
    pub fn find_video_widget_id_by_handle(&self, handle: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock() {
                if let Some(video) = w.as_any().downcast_ref::<crate::component::widget::video::Video>()
                    && video.handle == handle {
                        return Some(*id);
                    }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>()
                                && video.handle == handle {
                                    return Some(tid);
                                }
                    }
                }
            }
        }
        None
    }

    /// 更新指定 ScrollView 内所有 Video 叠加层的屏幕位置与可见性（滚动跟随）。
    ///
    /// 在 `handle_mouse_wheel` / `handle_mouse_drag` 中 ScrollView 滚动偏移变化后调用。
    /// 调用方须持有该 ScrollView widget 的锁（故参数为 `&ScrollView`）；平台函数为全局无锁调用。
    /// 仅当 `video_available()` 且 window_id 可得时执行。
    pub fn update_video_overlay_for_scroll(scroll: &crate::component::widget::scrollview::ScrollView) {
        if !crate::platform::video_available() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_current_window_id() else {
            return;
        };
        let offset = scroll.scroll_offset;
        let offset_x = scroll.scroll_offset_x;
        let vp_top = scroll.y;
        let vp_bottom = scroll.y + scroll.height;
        for (_, inner) in scroll.inner_widget_entries() {
            if let Ok(iw) = inner.lock()
                && let Some(video) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>() {
                    if video.src.is_none() {
                        continue;
                    }
                    let screen_x = video.x - offset_x;
                    let screen_y = video.y - offset;
                    let in_viewport = screen_y + video.height > vp_top && screen_y < vp_bottom;
                    crate::platform::video_set_bounds(&video.handle, window_id, screen_x, screen_y, video.width, video.height);
                    crate::platform::video_set_visible(&video.handle, window_id, in_viewport);
                }
        }
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Canvas 并逐个执行绘制操作。
    /// 用于 update_region 片段创建的多个 Canvas——它们位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 先收集后锁外回调（避免同时持有多把 widget 锁），绘制后标脏各自宿主 ScrollView。
    /// 返回命中并绘制的 Canvas 数量。
    pub fn with_all_inner_canvases_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        // (宿主 ScrollView id, Canvas widget 指针)；同一 ScrollView 内可能有多个 Canvas
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_canvas = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some(),
                            Err(_) => false,
                        };
                        if is_canvas {
                            found.push((*sid, inner));
                        }
                    }
                }
        }
        let mut count = 0usize;
        for (scroll_id, canvas_ptr) in found {
            if let Ok(mut w) = canvas_ptr.lock()
                && let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    f(canvas);
                    count += 1;
                }
            // 标脏宿主 ScrollView：使 registry 增量渲染进入该 ScrollView.render。
            self.mark_dirty(scroll_id);
            // 仅 mark_dirty 不足以击穿 ScrollView.render 的「无变化早退」：偏移未变、dirty_children
            // 空、画面可复用、未置 needs_full_redraw 时，ScrollView.render 只复绘边框/滚动条（装饰）
            // 而**跳过内容重绘** → 刚烘焙进内层 Canvas 的新图元被漏画（增量/复用路径成因）。
            // 故把该 Canvas 登记为宿主 ScrollView 的脏子组件，令其走「局部重绘」分支真正重画该画布。
            if let Some(sp) = self.widgets.get(&scroll_id)
                && let Ok(sw) = sp.lock()
                    && let Some(scroll) = sw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.mark_child_dirty(&canvas_ptr);
                    }
        }
        count
    }

    /// 只读遍历所有插槽 ScrollView 内部缓存的 Canvas（命中第一个 id 相同即回调返回），
    /// 与 `with_all_inner_canvases_mut` 的区别：**只读、绝不 mark_dirty**。
    /// 供 `crate::ui::widget_factory::WidgetFactory::read_canvas_by_id` 补扫内层画布——
    /// 放进 ScrollView 的 Canvas 不在主注册表顶层，而在其内部缓存里，仅靠 find_all_canvas_ids 会漏读。
    pub fn read_inner_canvas_by_id<R, F>(&self, id: &str, mut f: F) -> Option<R>
    where
        F: FnMut(&crate::component::widget::canvas::Canvas) -> R,
    {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_tid, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(canvas) = iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                                && canvas.id == id {
                                    return Some(f(canvas));
                                }
                    }
                }
        }
        None
    }

    /// 复位主注册表与内部缓存中全部 Canvas 的脏子矩形（damage_rects）。
    /// 全帧渲染入口在 `clear` 整帧后、递归渲染前调用：`Canvas::effective_clip` 会在 damage_rects
    /// 非空时把绘制裁剪收窄到脏区并集；若某次增量叠加（如 ECG 平行尺/测幅值拖拽经由
    /// repaint_overlay_damage 遗留 damage_rects）之后发生任何全量重绘（焦点/光标进入/尺寸变化/
    /// 帧不可复用），则裁剪区外像素已被 clear 却不重画，导致大面积白屏。全量路径统一复位可根除。
    pub fn reset_all_canvas_damage(&mut self) {
        // 主注册表 Canvas：widget 藏在 Arc<Mutex> 后，仅需 &self 即可进入其可变引用
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock()
                && let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    canvas.clear_damage_rects();
                }
        }
        // 内部缓存（插槽 ScrollView 内）Canvas：复用统一遍历，宿主标脏无副作用（全量重绘本就不依赖增量）
        self.with_all_inner_canvases_mut(|canvas| canvas.clear_damage_rects());
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找 Canvas 并执行绘制操作。
    /// 用于 update_region 片段创建的 Canvas——它位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 绘制成功后标脏宿主 ScrollView 以触发该区域重绘。返回是否找到并绘制了 Canvas。
    pub fn with_inner_canvas_mut<F>(&mut self, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        let mut target: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_canvas = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>().is_some(),
                            Err(_) => false,
                        };
                        if is_canvas {
                            target = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if target.is_some() {
                break;
            }
        }
        if let Some((scroll_id, canvas_ptr)) = target {
            if let Ok(mut w) = canvas_ptr.lock()
                && let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                    f(canvas);
                }
            // 标脏宿主 ScrollView + 登记该 Canvas 为脏子组件（击穿 ScrollView 无变化早退，
            // 详见 with_all_inner_canvases_mut 同名注释）；canvas 锁已释放后再取 ScrollView 锁。
            self.mark_dirty(scroll_id);
            if let Some(sp) = self.widgets.get(&scroll_id)
                && let Ok(sw) = sp.lock()
                    && let Some(scroll) = sw.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.mark_child_dirty(&canvas_ptr);
                    }
            return true;
        }
        false
    }

    /// 收集主注册表中**全部** Surface 的 id（多曲面场景需逐个绘制）
    pub fn find_all_surface_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some() {
                    ids.push(*id);
                }
        }
        ids
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Surface 并逐个执行绘制操作。
    /// 用于 update_region 片段创建的 Surface——它们位于插槽 ScrollView 内部缓存，不进主注册表；
    /// 先收集后锁外回调（避免同时持有多把 widget 锁），绘制后标脏各自宿主 ScrollView。
    /// 返回命中并绘制的 Surface 数量。
    pub fn with_all_inner_surfaces_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_surface = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some(),
                            Err(_) => false,
                        };
                        if is_surface {
                            found.push((*sid, inner));
                        }
                    }
                }
        }
        let mut count = 0usize;
        for (scroll_id, surface_ptr) in found {
            if let Ok(mut w) = surface_ptr.lock()
                && let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                    f(surface);
                    count += 1;
                }
            self.mark_dirty(scroll_id);
        }
        count
    }

    /// `with_all_inner_surfaces_mut` 的**谓词增量**变体：逐个回调内部缓存 Surface，仅当回调
    /// 返回 `true`（实际绘制）才标脏其宿主 ScrollView。供连续帧源（如 Camera 帧上屏）配合
    /// `WidgetFactory::paint_surfaces_matching` 走增量重绘，避免每帧无差别标脏全部宿主。
    /// 返回命中（回调返回 true）的 Surface 数量。
    pub fn paint_all_inner_surfaces_matching<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface) -> bool,
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_surface = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>().is_some(),
                            Err(_) => false,
                        };
                        if is_surface {
                            found.push((*sid, inner));
                        }
                    }
                }
        }
        let mut count = 0usize;
        for (scroll_id, surface_ptr) in found {
            let mut hit = false;
            if let Ok(mut w) = surface_ptr.lock()
                && let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                    hit = f(surface);
                }
            if hit {
                self.mark_dirty(scroll_id);
                count += 1;
            }
        }
        count
    }

    /// 只读探测：主注册表中是否存在前台缓冲为空（尚未成功提交一帧）的 Surface。
    /// 与 `find_all_surface_ids` 配合宿主判断是否需补绘，无任何标脏/重绘副作用。
    pub fn any_surface_blank(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(surface) = w.as_any().downcast_ref::<crate::component::widget::surface::Surface>()
                    && !surface.has_content() {
                        return true;
                    }
        }
        false
    }

    /// 只读探测：插槽 ScrollView 内部缓存中是否存在前台缓冲为空（未绘制）的 Surface。
    /// 与 `with_all_inner_surfaces_mut` 同构但不可变且不标脏，供宿主判断是否需补绘。
    pub fn any_inner_surface_blank(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(surface) = iw.as_any().downcast_ref::<crate::component::widget::surface::Surface>()
                                && !surface.has_content() {
                                    return true;
                                }
                    }
                }
        }
        false
    }

    /// 按 `pub_name` 命中一个 RichEditor 并执行回调，随后标脏宿主 widget 触发重绘。
    /// 采用「先收集指针、锁外回调」避免同时持有多把 widget 锁及 `self` 的双重借用。
    /// 返回是否命中并回调。
    pub fn with_richtext_by_name<F>(&mut self, name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::rich_text::RichEditor),
    {
        // 1. 主注册表路径
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.pub_name == name {
                        hit = Some((*id, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((id, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    f(rich);
                }
            self.mark_dirty(id);
            return true;
        }
        // 2. 内部缓存路径（插槽 ScrollView 内的 RichEditor）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                                .map(|rich| rich.pub_name == name)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(rich) = w.as_any_mut().downcast_mut::<crate::component::widget::rich_text::RichEditor>() {
                    f(rich);
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 只读取指定 `pub_name` 的 RichEditor 纯文本（不标脏），供统计字数等场景使用。未找到返回 `None`。
    pub fn read_richtext_plain(&self, name: &str) -> Option<String> {
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                    && rich.pub_name == name {
                        return Some(rich.plain_text());
                    }
        }
        // 穿透插槽 ScrollView 内部缓存
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        if let Ok(iw) = inner.lock()
                            && let Some(rich) = iw.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
                                && rich.pub_name == name {
                                    return Some(rich.plain_text());
                                }
                    }
                }
        }
        None
    }

    /// 通配版按 DSL 字符串 `id` 命中任意组件并执行回调：泛型参数 `T` 即目标组件类型
    /// （须 `Widget + 'static`），命中后标脏宿主 widget 触发重绘。返回是否命中。
    ///
    /// 查找顺序：① `dsl_index` 索引（构建期按 `id:` 属性登记，与组件类型、与组件是否
    /// 有 `id` 字段均无关）→ ② 主注册表按 `dsl_id()` 比对（兼容旧路径）→ ③ 宿主内部件：
    /// 逐个顶层容器问 [`Widget::inner_dsl_entries`]，覆盖 ScrollView 内容 / Tab 页 /
    /// Splitter 面板 / Dialog、Drawer、FloatLayout 内容区，容器实现内部已递归下钻。
    /// 于是**任何组件、在任何位置，只要写了 `id:` 即可被命中**。
    /// 空 id 直接返回 false，避免误命中未设置 id 的组件。
    pub fn with_widget_by_id<T, F>(&mut self, id: &str, mut f: F) -> bool
    where
        T: Widget + 'static,
        F: FnMut(&mut T),
    {
        if id.is_empty() {
            return false;
        }
        // 0. id 索引路径（方案 C）：构建期已把 DSL `id:` 登记为 dsl_id → widget_id，与组件
        //    类型无关——没有 `id` 字段、未覆写 `Widget::dsl_id` 的组件（Label/Input/Select…）
        //    同样在此命中。类型不符时不短路，继续往下走下钻路径（同 id 可能落在内部件上）。
        if let Some((wid, ptr)) = self.resolve_dsl_id(id) {
            let mut applied = false;
            if let Ok(mut w) = ptr.lock()
                && let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                    applied = true;
                }
            if applied {
                self.mark_dirty(wid);
                return true;
            }
        }
        // 1. 主注册表路径：先收集命中的 (widget_id, 指针)，锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(t) = w.as_any().downcast_ref::<T>()
                    && t.dsl_id() == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 宿主内部件路径：ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
        //    FloatLayout 内容区的子件都不进主注册表，由宿主自持「DSL id → 子件」明细
        //    （见 Widget::inner_dsl_entries），此处按 id 逐容器询问；容器实现内部已递归
        //    覆盖嵌套情形（Splitter 内嵌 Tab 页、ScrollView 内嵌 ScrollView 等）。
        //    同 id 可能落在多个容器（同模版多页），故命中 id 后仍需确认类型：类型不符
        //    则继续问下一个容器，而非直接放弃。
        //    标脏口径按宿主类型区分：ScrollView 内容在脏区体系内，标脏即重绘；页内/
        //    面板内件在脏区体系外，需整帧重绘才能反映回调改动（与 set_widget_attr 穿透同处理）。
        let mut inner_hit: Option<(u64, WidgetPtr, bool)> = None;
        'hosts: for (host_id, widget_ptr) in &self.widgets {
            // 先取出明细并释放宿主锁，再逐个试锁内部件：避免同时持有多把 widget 锁。
            let (entries, needs_full_redraw) = match widget_ptr.lock() {
                Ok(w) => (w.inner_dsl_entries(), !w.is_scroll_view()),
                Err(_) => continue,
            };
            for (dsl, ptr) in entries {
                if dsl != id {
                    continue;
                }
                let matched = match ptr.lock() {
                    Ok(w) => w.as_any().downcast_ref::<T>().is_some(),
                    Err(_) => false,
                };
                if matched {
                    inner_hit = Some((*host_id, ptr, needs_full_redraw));
                    break 'hosts;
                }
            }
        }
        if let Some((host_id, ptr, needs_full_redraw)) = inner_hit {
            let mut applied = false;
            if let Ok(mut w) = ptr.lock()
                && let Some(t) = w.as_any_mut().downcast_mut::<T>() {
                    f(t);
                    applied = true;
                }
            if applied {
                if needs_full_redraw {
                    self.mark_dirty_full(host_id);
                } else {
                    self.mark_dirty(host_id);
                }
                return true;
            }
        }
        false
    }

    /// **只读**版按 DSL id 取组件：不标脏、不改状态，回调收到 `&T`。
    ///
    /// 为何单开一条：`with_widget_by_id` 命中后一律 `mark_dirty`（它为「改控件」而设计），
    /// 用它做几何/状态查询会凭空逼出一帧重绘，还要求调用方接受 `&mut`。查询必须无副作用。
    ///
    /// 覆盖档位与 `with_widget_by_id` 一致：`dsl_index` 索引 → 主表逐件 → 宿主内部件
    ///（ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、FloatLayout 内容区）。
    pub fn peek_widget_by_id<T, R, F>(&self, id: &str, f: F) -> Option<R>
    where
        T: Widget + 'static,
        F: Fn(&T) -> R,
    {
        if id.is_empty() {
            return None;
        }
        // 1. id 索引路径：类型不符不短路，继续往下按主表/宿主逐级试。
        if let Some((_wid, ptr)) = self.resolve_dsl_id(id)
            && let Ok(w) = ptr.lock()
                && let Some(t) = w.as_any().downcast_ref::<T>() {
                    return Some(f(t));
                }
        // 2. 主注册表逐件（未走索引的旧形态：组件自带 `id` 字段且未登记进 `dsl_index`）。
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(t) = w.as_any().downcast_ref::<T>()
                    && t.dsl_id() == id {
                        return Some(f(t));
                    }
        }
        // 3. 宿主内部件路径：不进主表的子件由宿主自报「DSL id → 子件」明细（递归已含嵌套层）。
        for widget_ptr in self.widgets.values() {
            // 先取完明细并释放宿主锁，再逐个试锁内部件：不同时持多把 widget 锁。
            let entries = match widget_ptr.lock() {
                Ok(w) => w.inner_dsl_entries(),
                Err(_) => continue,
            };
            for (dsl, ptr) in entries {
                if dsl != id {
                    continue;
                }
                if let Ok(w) = ptr.lock()
                    && let Some(t) = w.as_any().downcast_ref::<T>() {
                        return Some(f(t));
                    }
            }
        }
        None
    }

    /// 按 DSL 字符串 `id` 命中一个 Tree 并执行回调，随后标脏宿主 widget 触发重绘。
    /// 供 View 命令式初始化/刷新树状态（expand_all、set_checked_synced 等）。
    /// 先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。返回是否命中。
    pub fn with_tree_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tree::Tree),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(tree) = w.as_any().downcast_ref::<crate::component::widget::tree::Tree>()
                    && tree.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 Tree 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::tree::Tree>()
                                .map(|tree| tree.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        // 3. Splitter 面板路径：嵌套在 SplitterPanel 里的 Tree（如设计器项目树 `project_tree`）
        //    不进主注册表、也不在插槽 ScrollView 内，前两条路径都搜不到——须经 Splitter 递归下钻
        //    children/containers（含嵌套 Splitter/Tab 页内件）按 DSL id 命中。命中后页内容不在脏区
        // 体系内，需标脏宿主 Splitter 并登记该 Tree 的布局盒走局部增量提交
        // （与 `with_tab_by_id` 的 path 3、`set_tree_data_from_items` 的 Splitter 穿透同口径）。
        let mut splitter_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && let Some(inner_ptr) = splitter.find_inner_widget_by_dsl_id(id) {
                        splitter_hit = Some((*sid, inner_ptr));
                        break;
                    }
        }
        if let Some((splitter_id, ptr)) = splitter_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            // 页内 Tree 状态变化：登记其布局盒到宿主局部脏区，取代整帧。
            self.dirty_widgets.insert(splitter_id);
            if !self.record_inner_region_by_ptr(splitter_id, &ptr) {
                self.needs_full_render = true;
            }
            return true;
        }
        // 4. 浮层宿主路径：Dialog/Drawer/FloatLayout 的内容子件不进主注册表、也不在插槽
        //    ScrollView/Splitter 内（同 `get_input_bindings` 的宿主下钻口径），前三条路都搜不到
        //    ——须逐浮层宿主下钻 `inner_widget_entries` 按 DSL id 命中。命中后标脏宿主并请求
        //    全量渲染：浮层内容不在基础层脏区体系内，宿主级全量重绘是唯一稳妥的回写显示口径
        //    （典型调用点：对话框内 `checkable` 树的勾选集合读取后的重绘）。
        let mut host_hit: Option<(u64, WidgetPtr)> = None;
        for (hid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                let entries: Vec<(u64, WidgetPtr)> = if let Some(d) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                    d.inner_widget_entries()
                } else if let Some(dr) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                    dr.inner_widget_entries()
                } else if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                    fl.inner_widget_entries()
                } else {
                    Vec::new()
                };
                for (_, inner) in entries {
                    let matched = match inner.lock() {
                        Ok(iw) => iw
                            .as_any()
                            .downcast_ref::<crate::component::widget::tree::Tree>()
                            .map(|tree| tree.id == id)
                            .unwrap_or(false),
                        Err(_) => false,
                    };
                    if matched {
                        host_hit = Some((*hid, inner));
                        break;
                    }
                }
            }
            if host_hit.is_some() {
                break;
            }
        }
        if let Some((host_id, ptr)) = host_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    f(tree);
                }
            self.mark_dirty_full(host_id);
            self.overlay_dirty = true;
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 Tab 并执行回调（如运行时切换 `tab_position`），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存
    /// （示例里 Tab 常作为片段注入 content_slot ScrollView，故需内部路径）。返回是否命中。
    /// 按业务键值（`TabPage.value`）选中本视图内首个命中的 Tab，供导航 fragment
    /// `nav("ui/settings#user")` 直达指定子页。命中可见页返回 true 并标脏重绘。
    pub fn select_tab_by_value(&self, value: &str) -> bool {
        let mut hit: Option<WidgetPtr> = None;
        for ptr in self.widgets.values() {
            if let Ok(w) = ptr.lock()
                && let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && (tab.active_value().as_deref() == Some(value)
                        || tab.pages_contain_value(value))
                    {
                        hit = Some(ptr.clone());
                        break;
                    }
        }
        let Some(ptr) = hit else { return false };
        if let Ok(mut w) = ptr.lock()
            && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                return tab.select_page_by_value(value);
            }
        false
    }

    pub fn with_tab_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tab::TabControl),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>()
                    && tab.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 Tab 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::tab::TabControl>()
                                .map(|tab| tab.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        // 3. Splitter 面板路径（嵌套在 SplitterPanel 里的 Tab 不进主注册表，
        //    设计器编辑区 editor_tabs 即此形态）——经 Splitter 递归下钻 children/containers 命中。
        //    页集合变化登记该 Tab 的布局盒到宿主 Splitter 局部脏区，取代整帧重绘
        // （与 set_tree_data_* 的 Splitter 穿透同处理）。
        let mut splitter_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(splitter) = w.as_any().downcast_ref::<crate::component::widget::splitter::Splitter>()
                    && let Some(tab_ptr) = splitter.find_inner_tab(id) {
                        splitter_hit = Some((*sid, tab_ptr));
                        break;
                    }
        }
        if let Some((splitter_id, ptr)) = splitter_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(tab) = w.as_any_mut().downcast_mut::<crate::component::widget::tab::TabControl>() {
                    f(tab);
                }
            // 页内 Tab 状态变化：登记其布局盒到宿主局部脏区，取代整帧。
            self.dirty_widgets.insert(splitter_id);
            if !self.record_inner_region_by_ptr(splitter_id, &ptr) {
                self.needs_full_render = true;
            }
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 List 并执行回调（如命令式设置选中项索引以同步高亮），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。
    pub fn with_list_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::list::List),
    {
        // 1. 主注册表路径：先收集指针、锁外回调，避免同时持有多把 widget 锁
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(list) = w.as_any().downcast_ref::<crate::component::widget::list::List>()
                    && list.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    f(list);
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 List 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::list::List>()
                                .map(|list| list.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    f(list);
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 ScrollView 并执行回调（程序化设置横/纵向滚动偏移等，
    /// 如分屏对比里两条滚动条同步联动）。命中后标脏宿主 widget 触发重绘。
    /// 先查主注册表，未命中再穿透插槽 ScrollView 内部缓存（与 Tree/List/Tab 同一惯例）。
    /// 依赖 widget_factory 在 ScrollView 创建时把 DSL `id` 属性写入 `ScrollView::id` 字段。
    pub fn with_scrollview_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(sv) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && sv.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(sv) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    f(sv);
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（片段注入的 ScrollView 可能位于另一宿主 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                                .map(|sv| sv.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(sv) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                    f(sv);
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 MenuBar 并执行回调（动态增删顶级菜单、改写子菜单等），
    /// 命中后标脏宿主 widget 触发重绘。先查主注册表，未命中再穿透插槽 ScrollView 内部缓存。
    pub fn with_menu_bar_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::menu_bar::MenuBar),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(mb) = w.as_any().downcast_ref::<crate::component::widget::menu_bar::MenuBar>()
                    && mb.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(mb) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    f(mb);
                    mb.close_menu();
                }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 内部缓存路径（update_region 片段中的 MenuBar 位于插槽 ScrollView 内部）
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::menu_bar::MenuBar>()
                                .map(|mb| mb.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock()
                && let Some(mb) = w.as_any_mut().downcast_mut::<crate::component::widget::menu_bar::MenuBar>() {
                    f(mb);
                    mb.close_menu();
                }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 Scene3D 并执行回调（命令式增删实体、改属性等）。
    /// 命中后自动标脏宿主 widget，下帧 present 重新收集视口合成新快照。先查主注册表，
    /// 未命中再穿透插槽 ScrollView 内部缓存（与 Tree/List/MenuBar 同一惯例）。
    /// 仅 `3d` feature 下存在（Scene3D 本体受该门控）。
    #[cfg(feature = "3d")]
    pub fn with_scene3d_by_id<F>(&mut self, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scene3d::Scene3D),
    {
        // 1. 主注册表
        let mut hit: Option<(u64, WidgetPtr)> = None;
        for (wid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(s) = w.as_any().downcast_ref::<crate::component::widget::scene3d::Scene3D>() {
                    if s.id == id {
                        hit = Some((*wid, widget_ptr.clone()));
                        break;
                    }
                }
            }
        }
        if let Some((wid, ptr)) = hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    f(s);
                }
            }
            self.mark_dirty(wid);
            return true;
        }
        // 2. 插槽 ScrollView 内部缓存
        let mut inner_hit: Option<(u64, WidgetPtr)> = None;
        for (sid, widget_ptr) in self.widgets.iter() {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let matched = match inner.lock() {
                            Ok(iw) => iw
                                .as_any()
                                .downcast_ref::<crate::component::widget::scene3d::Scene3D>()
                                .map(|s| s.id == id)
                                .unwrap_or(false),
                            Err(_) => false,
                        };
                        if matched {
                            inner_hit = Some((*sid, inner));
                            break;
                        }
                    }
                }
            }
            if inner_hit.is_some() {
                break;
            }
        }
        if let Some((scroll_id, ptr)) = inner_hit {
            if let Ok(mut w) = ptr.lock() {
                if let Some(s) = w.as_any_mut().downcast_mut::<crate::component::widget::scene3d::Scene3D>() {
                    f(s);
                }
            }
            self.mark_dirty(scroll_id);
            return true;
        }
        false
    }

    /// 按 `name` 命中一个 ContextMenu 并执行回调（动态 set_items / 增删子项）。
    /// 命中后标脏；若菜单正可见则重建其 Overlay 以即时反映新菜单树。返回是否命中。
    pub fn with_context_menu_by_name<F>(&mut self, name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::context_menu::ContextMenu),
    {
        let id = match self.find_context_menu_id_by_name(name) {
            Some(i) => i,
            None => return false,
        };
        let mut refresh: Option<OverlayEntry> = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                    f(menu);
                    if menu.is_visible {
                        refresh = Some(menu.create_overlay_entry(id, self.window_width, self.window_height));
                    }
                }
        self.mark_dirty(id);
        if let Some(entry) = refresh {
            self.register_overlay(entry);
            self.needs_full_render = true;
        }
        true
    }

    /// 收集主注册表中**全部** Video 的 id（片段外的顶层 Video 直放主注册表时用）
    pub fn find_all_video_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some() {
                    ids.push(*id);
                }
        }
        ids
    }

    /// 在 ScrollView 等组件的内部缓存 widget 中查找**全部** Video 并逐个执行回调
    /// （如加载并播放文件、暂停/继续）。用于 update_region 片段创建的 Video——它们位于
    /// 插槽 ScrollView 内部缓存，不进主注册表；先收集后锁外回调，回调后标脏各自宿主 ScrollView。
    /// 返回命中并回调的 Video 数量。
    pub fn with_all_inner_videos_mut<F>(&mut self, mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::video::Video),
    {
        let mut found: Vec<(u64, WidgetPtr)> = Vec::new();
        for (sid, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (_, inner) in scroll.inner_widget_entries() {
                        let is_video = match inner.lock() {
                            Ok(iw) => iw.as_any().downcast_ref::<crate::component::widget::video::Video>().is_some(),
                            Err(_) => false,
                        };
                        if is_video {
                            found.push((*sid, inner));
                        }
                    }
                }
        }
        let mut count = 0usize;
        for (scroll_id, video_ptr) in found {
            if let Ok(mut w) = video_ptr.lock()
                && let Some(video) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                    f(video);
                    count += 1;
                }
            self.mark_dirty(scroll_id);
        }
        count
    }

    /// 采集所有 `Video` 的运行期播放态（顶层与 ScrollView 内部缓存），以 `(组件 id, 状态)` 返回，
    /// 供整树重建（resize/热重载）前抓取、重建后回注。不回注则最大化后 Video 引擎（存活于 widget 内）
    /// 随 `clear()` 销毁而音视频中断、画面黑屏（「放大窗口视频消失」问题根因）。
    ///
    /// Video 常位于 update_region 插槽的 ScrollView 内部缓存（不在顶层 widgets），故与
    /// `get_all_select_states` 同源经 `inner_widget_entries` 一并下钻采集。
    pub fn get_all_video_states(&self) -> Vec<(u64, crate::component::widget::video::VideoRuntimeState)> {
        let mut out = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(v) = w.as_any().downcast_ref::<crate::component::widget::video::Video>()
                    && let Some(st) = v.capture_runtime_state() {
                        out.push((*id, st));
                    }
                if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                    for (iid, iwp) in scroll.inner_widget_entries() {
                        if let Ok(iw) = iwp.lock()
                            && let Some(v) = iw.as_any().downcast_ref::<crate::component::widget::video::Video>()
                                && let Some(st) = v.capture_runtime_state() {
                                    out.push((iid, st));
                                }
                    }
                }
            }
        }
        out
    }

    /// 重建后按组件 id 回注各 `Video` 运行期播放态（顶层优先，再下钻 ScrollView 内部缓存）。
    pub fn restore_video_states(&mut self, states: &[(u64, crate::component::widget::video::VideoRuntimeState)]) {
        for (widget_id, st) in states {
            self.apply_video_state(*widget_id, st);
        }
    }

    /// 按 id 将一份运行期态写入对应 `Video`：先查顶层，未命中再下钻 ScrollView 内部缓存
    /// （与 [`set_select_selected_indices`] 同模式）。
    fn apply_video_state(&mut self, widget_id: u64, st: &crate::component::widget::video::VideoRuntimeState) -> bool {
        // 1. 顶层 widgets
        if let Some(widget_ptr) = self.widgets.get(&widget_id)
            && let Ok(mut w) = widget_ptr.lock()
                && let Some(v) = w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                    v.restore_runtime_state(st);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
        // 2. 下钻 ScrollView 内部缓存（插槽片段的 Video 在此；内部子件不在脏区体系，需整帧重绘）
        for widget_ptr in self.widgets.values() {
            if let Ok(w) = widget_ptr.lock()
                && let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>()
                    && let Some(inner_widget) = scroll.find_widget_by_id(widget_id) {
                        drop(w);
                        if let Ok(mut inner_w) = inner_widget.lock()
                            && let Some(v) = inner_w.as_any_mut().downcast_mut::<crate::component::widget::video::Video>() {
                                v.restore_runtime_state(st);
                                self.needs_full_render = true;
                                return true;
                            }
                        return false;
                    }
        }
        false
    }

    /// 显式显示 Dialog 前按最新模板重建内容子件，再注册 Overlay。
    /// 仅用于真正「打开弹框」的入口；整树重建后的 `apply_runtime_states` 走
    /// `show_host_create_overlay`，不经过本方法，故不会覆盖刚重放的模型绑定值。
    fn rebuild_dialog_content_for_show(&mut self, id: u64) {
        use huiyu_gui_ui::tree::tokenizer::AttrValue;
        // 找未烘值的原始 Dialog 模板：DSL `id:` 走 dsl_index，只有 `name:` 时按名反查。
        // 不可直接拿 `ViewInfo.components` / `content_host`，那两处可能已被 Repeater 展开
        // 或布局绑定烘成上一轮字面值（表现为复用弹框时输入框残留上次输入）。
        let template = self.original_dialog_templates.iter().find(|c| {
            if let Some(AttrValue::String(dsl_id)) = c.attributes.get("id") {
                self.dsl_index.get(dsl_id).copied() == Some(id)
            } else if let Some(AttrValue::String(name)) = c.attributes.get("name") {
                self.find_dialog_id_by_name(name) == Some(id)
            } else {
                false
            }
        }).cloned();
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    if let Some(host) = &template {
                        dialog.set_content_template(host);
                    }
                    dialog.rebuild_content();
                }
    }

    /// 显示 Dialog（注册 Overlay）
    pub fn show_dialog(&mut self, id: u64) {
        self.rebuild_dialog_content_for_show(id);
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.show();
                    overlay_entry = Some(dialog.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Dialog（注销 Overlay）
    pub fn hide_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                    dialog.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 内容子件在抽屉里展开的下拉/日期面板不属宿主自己，上面那次注销碰不到；
            // 不兼并清理就会成为孤儿浮层挂在 Overlay 层并继续吃掉后续点击。
            self.purge_host_child_overlays(id);
        }
    }

    /// 切换 Dialog 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_dialog(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>().map(|d| d.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_dialog(id);
        } else {
            self.show_dialog(id);
        }
    }

    // ===== 浮层宿主泛化显隐门面 =====

    /// 按 id 显示任意浮层宿主（Dialog/Drawer/FloatLayout/SpeedDial/Popup/Dropdown/ContextMenu）：
    /// 经 [`Widget::show_host_create_overlay`] 统一钩子产出条目并注册。
    /// 类型不匹配（id 不是浮层宿主）时静默 no-op。供 `{{visible}}` 绑定拦截臂按统一口径代发，
    /// 不再逐类型枚举（原先只认 FloatLayout/SpeedDial，Dialog 写了就是假口径）。
    pub fn show_overlay_host(&mut self, id: u64) {
        self.rebuild_dialog_content_for_show(id);
        let mut entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock() {
                entry = w.show_host_create_overlay(id, self.window_width, self.window_height);
                self.dirty_widgets.insert(id);
            }
        if let Some(e) = entry {
            self.register_overlay(e);
        }
    }

    /// 按 id 隐藏任意浮层宿主：经 [`Widget::hide_host`] 统一钩子收起，并注销 Overlay +
    /// 兼并清理宿主内容子件的孤儿浮层与内层源映射（对非宿主 / 无孤儿是 no-op）。
    pub fn hide_overlay_host(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock() {
                should_unregister = w.hide_host();
                self.dirty_widgets.insert(id);
            }
        if should_unregister {
            self.unregister_overlay(id);
            self.purge_host_child_overlays(id);
            self.overlay_inner_sources.remove(&id);
        }
    }

    /// 显示 Drawer（注册 Overlay）
    pub fn show_drawer(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.show();
                    overlay_entry = Some(drawer.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Drawer（注销 Overlay）
    pub fn hide_drawer(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                    drawer.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 同上：一并清掉抽屉内容子件留下的孤儿浮层与内层源映射
            self.purge_host_child_overlays(id);
        }
    }

    /// 显示 FloatLayout（注册 Overlay 悬浮面板）
    pub fn show_float_layout(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    fl.show();
                    overlay_entry = Some(fl.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 FloatLayout（注销 Overlay）
    pub fn hide_float_layout(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                    fl.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            self.overlay_inner_sources.remove(&id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 切换 FloatLayout 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_float_layout(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>().map(|fl| fl.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_float_layout(id);
        } else {
            self.show_float_layout(id);
        }
    }

    /// 按 name 查找 FloatLayout 的 widget id（供按钮/API 按名切换显隐）
    pub fn find_float_layout_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>()
                    && fl.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    /// 显示 SpeedDial（注册常驻浮层 Overlay：FAB 本体即浮层，收起态仅触发器）。
    /// 常规“随模型状态显隐”无需调用本函数：DSL 写 `visible: {{字段}}`，
    /// 绑定重放会在状态跃变时自动调用（见 [`WidgetRegistry::set_widget_attr`]）。
    pub fn show_speed_dial(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    sd.show();
                    overlay_entry = Some(sd.create_overlay_entry(id));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 SpeedDial（注销常驻浮层 Overlay）
    pub fn hide_speed_dial(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                    sd.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            self.overlay_inner_sources.remove(&id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 切换 SpeedDial 显隐（当前可见则隐藏，反之显示）
    pub fn toggle_speed_dial(&mut self, id: u64) {
        let is_visible = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>().map(|sd| sd.is_visible)
            })
        }).unwrap_or(false);
        if is_visible {
            self.hide_speed_dial(id);
        } else {
            self.show_speed_dial(id);
        }
    }

    /// 按 name 查找 SpeedDial 的 widget id（供按名显隐门面与重建后运行期态回注使用）
    pub fn find_speed_dial_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>()
                    && sd.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    // SpeedDial / Dialog 的运行期显隐快照对
    // （`get_all_speed_dial_states` / `restore_speed_dial_states` 与
    // `get_all_dialog_states` / `restore_dialog_states`）已并入 Widget 统一浮层宿主钩子
    // —— 抓取走 `runtime_state_snapshot`（`collect_runtime_states` 沿通用递归采集，
    // 无名实例与嵌套宿主同样覆盖），回注与 Overlay 重注册走 `apply_runtime_states`。
        // 各宿主的钩子实现在 dialog.rs / drawer.rs / float_layout.rs / speed_dial.rs /
        // popup.rs / dropdown.rs / context_menu.rs 的 `impl Widget` 块里。

    // ====================  命令式 API ====================

    /// 按 name 查找 Dropdown 的 widget id（供按名 show/hide/toggle 门面使用）
    pub fn find_dropdown_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(dd) = w.as_any().downcast_ref::<crate::component::widget::dropdown::Dropdown>()
                    && dd.name == name {
                        return Some(*id);
                    }
        }
        // 兜底：扫描 ScrollView 内部缓存
        for (id, widget) in &self.overlay_inner_sources {
            if let Ok(w) = widget.lock()
                && let Some(dd) = w.as_any().downcast_ref::<crate::component::widget::dropdown::Dropdown>()
                    && dd.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    /// 显示 Dropdown（展开面板并注册 Overlay）
    pub fn show_dropdown(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>() {
                    // 命令式展开同样要先把视口喂给 panel_rect，否则按名弹出的面板不参与贴屏翻转
                    self.sync_dropdown_viewport(dd);
                    dd.show();
                    if dd.is_expanded {
                        overlay_entry = Some(dd.create_overlay_entry(id));
                    }
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Dropdown（收起面板并注销 Overlay）
    pub fn hide_dropdown(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dd) = w.as_any_mut().downcast_mut::<crate::component::widget::dropdown::Dropdown>()
                    && dd.is_expanded {
                        dd.hide();
                        should_unregister = true;
                        self.dirty_widgets.insert(id);
                    }
        if should_unregister {
            self.unregister_overlay(id);
            self.overlay_inner_sources.remove(&id);
        }
    }

    /// 切换 Dropdown 显隐（当前展开则隐藏，反之显示）
    pub fn toggle_dropdown(&mut self, id: u64) {
        let is_expanded = self.widgets.get(&id).and_then(|widget| {
            widget.lock().ok().and_then(|w| {
                w.as_any().downcast_ref::<crate::component::widget::dropdown::Dropdown>().map(|dd| dd.is_expanded)
            })
        }).unwrap_or(false);
        if is_expanded {
            self.hide_dropdown(id);
        } else {
            self.show_dropdown(id);
        }
    }

    /// 查找第一个 FileDialog 类型的 widget id
    pub fn find_file_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::file_dialog::FileDialog>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 查找第一个 MessageBox 类型的 widget id
    pub fn find_message_box_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::message_dialog::MessageBox>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 查找第一个 ProgressDialog 类型的 widget id
    pub fn find_progress_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::progress_dialog::ProgressDialog>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 查找第一个 AnimalDialog 类型的 widget id
    pub fn find_animal_dialog_id(&self) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && w.as_any().downcast_ref::<crate::component::widget::animal_dialog::AnimalDialog>().is_some() {
                    return Some(*id);
                }
        }
        None
    }

    /// 显示 FileDialog：Open 模式直接调起**系统原生**文件选择面板（四端经
    /// [`crate::platform::request_file_pick`] 异步回投，不再走应用内自绘浮层），结果由
    /// [`Self::handle_file_picked`] 按 token 认领并派发 `@confirm`/`@close`；Save/Directory 模式
    /// 暂未接原生（DSL 现仅用 open），仍保持注册 Overlay 自绘浮层、点击任意处关闭（`@close`）的行为。
    pub fn show_file_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                    use crate::component::widget::file_dialog::FileDialogMode;
                    // Open 模式且存在可用后端：拉原生面板，记录 token 认领，不注册浮层。
                    let is_open = matches!(dlg.mode, FileDialogMode::Open);
                    if is_open && crate::platform::has_file_picker() {
                        // 幂等守卫：已有在途请求（pick_token 未清）时跳过，避免重复发起原生面板。
                        if dlg.pick_token.is_some() {
                            return;
                        }
                        let token = crate::platform::next_pick_token();
                        // DSL filters 形如 "*.txt"/".png"，折成去点扩展名表归入单一过滤组。
                        let exts: Vec<String> = dlg
                            .filters
                            .iter()
                            .map(|f| f.trim().trim_start_matches('*').trim_start_matches('.').to_string())
                            .filter(|e| !e.is_empty())
                            .collect();
                        let title = dlg.title.clone();
                        let ok = if exts.is_empty() {
                            crate::platform::request_file_pick(token, &title, &[], false)
                        } else {
                            let ext_refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
                            crate::platform::request_file_pick(token, &title, &[("文件", &ext_refs)], false)
                        };
                        if ok {
                            dlg.pick_token = Some(token);
                            return;
                        }
                        // 拉起失败（无 sender 等）：回退自绘浮层，保持原有可关闭语义。
                    }
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 FileDialog（注销 Overlay）
    pub fn hide_file_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::file_dialog::FileDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 MessageBox（注册 Overlay）
    pub fn show_message_box(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 MessageBox（注销 Overlay）
    pub fn hide_message_box(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::message_dialog::MessageBox>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 ProgressDialog（注册 Overlay）
    pub fn show_progress_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 ProgressDialog（注销 Overlay）
    pub fn hide_progress_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::progress_dialog::ProgressDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 AnimalDialog（注册 Overlay）
    pub fn show_animal_dialog(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>() {
                    dlg.show();
                    overlay_entry = Some(dlg.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_dialog/show_popup 一致）
        }
    }

    /// 隐藏 AnimalDialog（注销 Overlay）
    pub fn hide_animal_dialog(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(dlg) = w.as_any_mut().downcast_mut::<crate::component::widget::animal_dialog::AnimalDialog>() {
                    dlg.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
            // 注销 Overlay 置 overlay_removed+overlay_changed → render_dirty_window 半增量分支恢复背景擦残留，无需强制全量
        }
    }

    /// 显示 Popup（注册 Overlay）
    pub fn show_popup(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.show();
                    overlay_entry = Some(popup.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 按 name 查找 ContextMenu 的 widget id（上下文菜单需按名定位弹出）
    pub fn find_context_menu_id_by_name(&self, name: &str) -> Option<u64> {
        for (id, widget) in &self.widgets {
            if let Ok(w) = widget.lock()
                && let Some(m) = w.as_any().downcast_ref::<crate::component::widget::context_menu::ContextMenu>()
                    && m.name == name {
                        return Some(*id);
                    }
        }
        None
    }

    /// 在指定窗口坐标弹出命名上下文菜单（名为 `name` 的 ContextMenu，需已声明菜单项）。
    /// 定位到 (x,y)、按项数自适应高度、注册 Overlay 并强制重绘。返回是否命中并弹出。
    pub fn show_context_menu_at(&mut self, name: &str, x: f32, y: f32) -> bool {
        let id = match self.find_context_menu_id_by_name(name) {
            Some(i) => i,
            None => return false,
        };
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(menu) = w.as_any_mut().downcast_mut::<crate::component::widget::context_menu::ContextMenu>() {
                    if menu.items.is_empty() {
                        return false;
                    }
                    menu.show_menu_at(x, y, self.window_width, self.window_height);
                    overlay_entry = Some(menu.create_overlay_entry(id, self.window_width, self.window_height));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
            // 顶层件注册 Overlay 会置 overlay_changed → render_dirty_window 走半增量合成分支，无需强制全量（与 show_popup 一致）
            return true;
        }
        false
    }

    /// 隐藏 Popup（注销 Overlay）
    pub fn hide_popup(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                    popup.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
        }
    }

    /// 显示 Tooltip（注册 Overlay）
    pub fn show_tooltip(&mut self, id: u64) {
        let mut overlay_entry = None;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(tooltip) = w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>() {
                    tooltip.window_width = self.window_width;
                    tooltip.window_height = self.window_height;
                    tooltip.is_visible = true;
                    tooltip.show_timer = Some(crate::common::time_compat::Instant::now());
                    tooltip.fade_in_progress = 0.0;
                    tooltip.is_fading = true;
                    overlay_entry = Some(tooltip.create_overlay_entry(id));
                    self.dirty_widgets.insert(id);
                }
        if let Some(entry) = overlay_entry {
            self.register_overlay(entry);
        }
    }

    /// 隐藏 Tooltip（注销 Overlay）
    pub fn hide_tooltip(&mut self, id: u64) {
        let mut should_unregister = false;
        if let Some(widget) = self.widgets.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(tooltip) = w.as_any_mut().downcast_mut::<crate::component::widget::tooltip::Tooltip>() {
                    tooltip.hide();
                    should_unregister = true;
                    self.dirty_widgets.insert(id);
                }
        if should_unregister {
            self.unregister_overlay(id);
        }
    }

    /// 添加一个全局通知（不依赖 UI 声明的 Notification widget）
    /// 返回通知 ID
    pub fn add_notification(
        &mut self,
        title: String,
        message: String,
        message_type: MessageType,
        duration_ms: u64,
        position: crate::component::widget::notification::NotificationPosition,
    ) -> u64 {
        self.notification_id_counter += 1;
        let id = self.notification_id_counter;
        // 宽度按文案估算自适应（CJK 约 1em、ASCII 约 0.62em），保持最小 340px、
        // 上限 680px：短提示维持原尺寸，长提示不再被省略号截断。
        let text_w = Self::estimate_notification_text_width(&title, 13.5)
            .max(Self::estimate_notification_text_width(&message, 12.0));
        let width = (80.0 + text_w).clamp(340.0, 680.0);
        let notification = NotificationOverlay {
            id,
            title,
            message,
            message_type,
            show_time: crate::common::time_compat::Instant::now(),
            duration_ms,
            fade_out_progress: 0.0,
            is_fading_out: false,
            fade_out_duration_ms: 300,
            position,
            width,
            height: 60.0,
            margin: 16.0,
        };
        self.notification_entries.push(notification);
        self.needs_full_render = true;
        id
    }

    /// 估算通知文案的渲染宽度（与 `draw_notification_shape` 的字号口径一致）。
    fn estimate_notification_text_width(text: &str, font_size: f32) -> f32 {
        text.chars().map(|c| -> f32 {
            if c.is_ascii() {
                if c == ' ' { font_size * 0.32 } else { font_size * 0.62 }
            } else {
                font_size
            }
        }).sum()
    }

    /// 移除指定 ID 的通知
    pub fn remove_notification(&mut self, id: u64) {
        self.notification_entries.retain(|n| n.id != id);
        self.needs_full_render = true;
    }

    /// 更新所有通知的状态（检查自动关闭和淡出动画）
    /// 返回 true 表示有通知状态发生了变化需要重绘
    pub fn update_notifications(&mut self) -> bool {
        let mut changed = false;
        let mut ids_to_remove = Vec::new();

        for notification in &mut self.notification_entries {
            let disappeared = notification.update();

            if disappeared {
                ids_to_remove.push(notification.id);
                changed = true;
            }
        }

        for id in ids_to_remove {
            self.notification_entries.retain(|n| n.id != id);
        }

        if changed {
            // 通知消失后需要全量渲染来清除残留区域
            self.needs_full_render = true;
        }

        changed
    }

    /// 渲染所有通知（在 overlay 层之后渲染，保证最顶层）
    pub fn render_notifications(&self, render: &mut dyn Render) {
        for notification in &self.notification_entries {
            notification.render(render, self.window_width, self.window_height);
        }
    }

    /// 检查是否有活跃的通知
    pub fn has_notifications(&self) -> bool {
        !self.notification_entries.is_empty()
    }

    /// 检查鼠标点击是否命中了某个通知的关闭按钮
    /// 返回命中通知的 ID（如果有）
    pub fn notification_close_hit_test(&self, mx: f32, my: f32) -> Option<u64> {
        for notification in &self.notification_entries {
            let (x, y) = notification.get_display_position(self.window_width, self.window_height);
            let btn_x = x + notification.width - 24.0;
            let btn_y = y + 4.0;
            let btn_size = 20.0;
            if mx >= btn_x && mx <= btn_x + btn_size && my >= btn_y && my <= btn_y + btn_size {
                return Some(notification.id);
            }
        }
        None
    }

    /// 检查鼠标是否在任意通知区域内
    pub fn notification_hit_test(&self, mx: f32, my: f32) -> bool {
        for notification in &self.notification_entries {
            let (x, y) = notification.get_display_position(self.window_width, self.window_height);
            if mx >= x && mx <= x + notification.width && my >= y && my <= y + notification.height {
                return true;
            }
        }
        false
    }
}

impl Default for WidgetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 单个组件处于聚焦态时的软键盘类型（1=单行 2=多行 3=数字 4=密码；非聚焦文本件返 0）。
/// 供各容器组件（ScrollView/Dialog/Drawer/FloatLayout/Tab）的 `ime_mode()` 复用，
/// 与 `has_focused_input` 的聚焦判定口径一致。
pub fn ime_mode_of_widget(w: &dyn Widget) -> u8 {
    if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
        && input.is_focused {
            return if input.is_password { 4 } else if input.is_number { 3 } else { 1 };
        }
    if let Some(ta) = w.as_any().downcast_ref::<crate::component::widget::textarea::TextArea>()
        && ta.is_focused {
            return 2;
        }
    if let Some(rich) = w.as_any().downcast_ref::<crate::component::widget::rich_text::RichEditor>()
        && rich.is_focused {
            return 2;
        }
    0
}

/// 取组件在 DSL 中声明的字符串 `id`（`id: "xxx"`）；未声明或非字符串返回 `None`。
///
/// 供宿主内部件（ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog、Drawer、
/// FloatLayout 内容区）旁挂 id 明细使用：这些子件不进主注册表，无法经
/// [`WidgetRegistry::register_dsl_id`] 寻址，只能由宿主自持「DSL id → 子件」明细，
/// 见 [`Widget::inner_dsl_entries`]。
///
/// 不读组件已回填的 [`Widget::dsl_id`]，直接看模板属性，因此与组件是否有 `id` 字段无关。
pub fn component_dsl_id(component: &Component) -> Option<String> {
    get_attr_string(component, "id")
}

// ========================  `opacity` 运行期态（全仓唯一真源）========================

/// 每个 DSL 节点**自身**的生效透明度（0..=255，换算唯一出口 `locate::normalize_alpha`）。
///
/// 键 = `Component.id`（与主注册表 `widgets`、 `widget_parents`、各宿主内部件明细的
/// `template_id` **同一个 id 空间**）；值 = 该件自己的 alpha，**不含父链**——父链相乘由渲染栈
/// `AlphaStack::push` 完成（见 [`huiyu_gui_graphics::render::Render::push_alpha`]）。
///
/// 为什么做成模块级全局而不是 `WidgetRegistry` 的字段：宿主自绘的内层子件（ScrollView 内容 /
/// Tab 页 / Splitter 面板 / Dialog·Drawer·FloatLayout 内容区 / Badge 包裹件）**不进主注册表**，
/// 由宿主在自己的 render 循环里逐件画出，手里只有 `component id`、拿不到 registry。把表挂在那儿
/// 就等于「顶层件能隐、内层件不隐」——正是本档要消灭的半截语义（覆盖面已由用户拍板「全量覆盖」）。
///
/// 只登记**非 255** 的条目：255 = 不透明 = 默认态 ⇒ 读出缺失即 255。于是表长与页面上「真正透明/
/// 被驱动的件数」同阶，既不随整树重建累积，也不必在 `clear()` 里做批量复位（那会让并存的多份
/// registry 互相抹掉数据，单测并行时尤其危险）。
static ALPHA_OWN: once_cell::sync::Lazy<std::sync::RwLock<HashMap<u64, u8>>> =
    once_cell::sync::Lazy::new(|| std::sync::RwLock::new(HashMap::new()));

/// 写入某件的自身 alpha（255 = **撤销登记**，回落不透明默认）。
///
/// 三条写入腿都走这里 ⇒ `opacity` 的「静态声明 / `{{}}` 绑定 / 动画 / VisualState 覆盖」在顶层件
/// 与宿主内层件上只有一处生效，不存在第二份口径：
/// - [`create_widget`]：建件即按 DSL 声明 seed。整树重建会用 DSL 值自动覆盖运行期写入，与 X/Y
///   动画「重建后回落 DSL」同规格；
/// - `WidgetRegistry::set_widget_attr` 与 `set_inner_attr_penetrating` 的 `"opacity"` 拦截臂
///   （绑定 attr 通道、VisualState 状态过渡、 隐式补间的写回都从这两处过）；
///   ⚠ **伪类块不在此列**：`:hover` / `:clicked` 的属性由工厂在**建期**折进组件的专用字段
///   （`hover_bg_color` 等），运行期没有把任意伪类属性下发成 `set_widget_attr` 的口 ⇒
///   `:hover { opacity: … }` **不生效**（登记为  边界，不是静默漏接）。
/// - `prop_changes` 的 `AnimatableProperty::Opacity` 臂（PropertyAnimation 与 BehaviorAnimation
///   两条腿在此归一）。
pub fn set_widget_alpha_own(id: u64, alpha: u8) {
    let mut map = ALPHA_OWN.write().unwrap();
    if alpha == 255 {
        map.remove(&id);
    } else {
        map.insert(id, alpha);
    }
}

/// 读某件**自身**的 alpha；未登记 = 255（不透明）。
///
/// 锁序：本函数只在「已持有该件 Mutex guard」的渲染路径上调用（读锁 → 已在手的互斥锁），
/// 而所有写入腿都只在**不持任何 widget 锁**时取写锁 ⇒ 不会出现双向等待。
pub fn widget_alpha_own(id: u64) -> u8 {
    ALPHA_OWN
        .read()
        .unwrap()
        .get(&id)
        .copied()
        .unwrap_or(255)
}

/// 宿主自绘内层子件的统一渲染入口：在子件**自身**的透明度作用域里画它。
///
/// 各宿主（ScrollView 内容 / Tab 页 / Splitter 面板 / Dialog·Drawer·FloatLayout 内容区 / Badge
/// 包裹件）的 render 循环都从这里过，好处有二：
/// ① 压弹严格配对——宿主循环里那些 `continue` / 提前 `return` 不会漏 pop（主递归同理，见
/// `widget_factory.rs::render_widgets_recursive` 里 push 被挪到所有 `continue` 之后）；
/// ② 未写 `opacity` 的存量页面连一次栈操作都不多付（255 直接跳过）。
/// 宿主自身的 alpha 已由主递归在调 `widget.render` 前压好，这里压的是**子件自己的**值 ⇒ 两者在
/// `AlphaStack::push` 内相乘 ⇒ 「级联」与「内层件独立生效」同时成立。
#[inline]
pub fn render_child_in_alpha(widget: &dyn Widget, render: &mut dyn Render, id: u64) {
    let own = widget_alpha_own(id);
    if own == 255 {
        widget.render(render);
        return;
    }
    render.push_alpha(own);
    widget.render(render);
    render.pop_alpha();
}

/// 一次「可重推字面属性集」的快照：`(属性名, 下发文本)` 按属性名**升序**排列。
///
/// 为什么必须排序：来源是 `Component.attributes`（`HashMap`），迭代序在两轮之间不稳定。
/// 不排序的话「DSL 一字未改」也会产出不相等的指纹，增量路径的「值没变就跳过」判据当场失效
/// ——而且是随机红/随机重推，比恒定错更难查。
pub type BakedFingerprint = Vec<(String, String)>;

/// 把一条**已烘成字面值**的 `AttrValue` 折成 [`Widget::set_attr`] 能吃的文本；认不出返 `None`。
///
/// 这里的取值口径**逐字对齐**建件侧的私有助手（[`get_attr_string`] / [`get_attr_float`] /
/// [`get_attr_bool`]），因为本函数的产物要经 `Widget::set_attr` 的文本口（内部多用
/// [`crate::ui::attr_parse::parse_f32`]）再解析回来，两条口一旦分叉，「重推一遍」就会把控件
/// 写成与建件期不同的值。最需要警惕的是**单位口径差**：
/// - 建件侧 `get_attr_float` 把 `dp` 折成 `v*96/160`、`pt` 折成 `v*96/72`，裸数与 `px`/`hx`/`%` 原样；
/// - 运行期侧 `attr_parse::parse_f32` 只 `strip_unit` 剥掉 `px`/`hx`/`dp`/`pt`/`xh` 后缀、**不做换算**。
///
/// 所以数值必须在这里就先折成**裸像素文本**（`160dp` ⇒ `"96"`），否则重推会把未折算的大值写进
/// 控件。不变式（有单测 `baked_number_text_matches_buildtime_reader` 钉住）：
/// 对任何 `Number`，`parse_f32(baked_attr_text(v)) == get_attr_float(component, key)`。
///
/// **刻意不折的形态**（一律 `None`，宁可少写也不写歪）：
/// - `Interpolation` / `Expression` / `Template`：绑定形态，归属性绑定重放所有。把字段名
///   （`"name"`）当值写进控件是硬错，且会清空绑定（见 `repeater::bake_attr_value` 的保留契约）；
/// - `Border`：三元组（厚度/样式/颜色），建件侧经 `get_attr_border` 拆成 `set_border(w, c)` 两步，
///   单条文本复刻不了；
/// - `Values`：CSS 简写（`8px 16px`）。建件侧只有个别臂（`Popup.padding`）认它，且只认**布局族**
///   键——而布局族在上面已被 `is_layout_attr` 挡掉，故本口一旦下发就是「建件期不会写、这里却写」。
///   出现条件是 `repeater::coerce_baked_layout_value` 把多值行数据烘进了
///   `is_typed_layout_attr` 但**不在** `is_layout_attr` 的键（`border-radius`/`font-size` 一类），
///   属边角形态；增量批次须把它当**不合规**拦下（见 Roadmap M106·D 闸门条件 5）；
/// - `MatchParent` / `WrapContent`：只出现在几何轴上，同已被布局族挡掉。
fn baked_attr_text(value: &AttrValue) -> Option<String> {
    match value {
        AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Url(s) => Some(s.clone()),
        AttrValue::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        // 折算分支必须与 get_attr_float 逐字同构（连 `_ =>` 兜底一起抄），否则等价性只成立于常见单位。
        AttrValue::Number(v, unit) => Some(match unit.as_deref() {
            Some("dp") => v * 96.0 / 160.0,
            Some("pt") => v * 96.0 / 72.0,
            _ => *v,
        }
        .to_string()),
        _ => None,
    }
}

/// 该属性名是否**不该**由属性通道重推（归布局矩形、事件表、标识或宿主内部标记所有）。
///
/// 四条排除线各自对应一条「已经有别的口子在管」的事实，漏掉任一条都会造成同一属性被写两次
/// 且两次口径不同：
/// - [`WidgetFactory::is_layout_attr`](crate::ui::widget_factory::WidgetFactory::is_layout_attr)：
///   `width/height/x/y/padding/margin/weight/hidden/opacity…` 由 locate 在**建件前**消费，几何结果
///   经 [`apply_widget_rect`] 落件；`opacity` 更是全局表 `ALPHA_OWN` 的私有账（不是任何控件字段），
///   走属性通道必然静默落空。
/// - `@` 前缀：事件回调名，进 `callback_handlers` 表，与控件字段无关。
/// - `id`：DSL 字符串标识，建件侧经 [`Widget::set_dsl_id`] 回填，不走 `set_attr`。
/// - `GRID_CELL_MARKER` / `GRID_ITEM_INDEX_ATTR`（`huiyu_gui_ui::tree::tokenizer`）：GridView 注入单元
///   的几何/下标旁路标记，只有 locate 读它，任何控件都不认得这两个属性名。
///
/// ✅ 曾登记的那条口径缺口已由 M106·X2b 结清（不再是「整页不增量」的条件）：`is_layout_attr` 把
/// `padding` / `padding-*` / `margin` / `space` / `gap` / `opacity` 归为布局族，而 `Button.padding_*`、
/// `Layout.padding` / `Layout.space` 这些**控件字段**也在建件臂里消费前几家、`opacity` 更是 `ALPHA_OWN`
/// 全局表的私有账 ⇒ 模板里按行变化的 `padding-left: {{pad}}` 经本表排除后重推不到，只能靠 locate
/// 重解 + **重建**覆盖。增量档现在的处置是把这批属性划成「样式面」，由 `widget_factory.rs` 的
/// `reconcile_style_churn` 按行比对指纹、只把发生变化的那一行原地重造（其余行照走增量），取代原先
/// 「布局族属性行间变化即整页回落」的登记口径（见 Roadmap M106·X2b）。
fn is_non_attr_channel_key(name: &str) -> bool {
    crate::ui::widget_factory::WidgetFactory::is_layout_attr(name)
        || name.starts_with('@')
        || name == "id"
        || name == huiyu_gui_ui::tree::tokenizer::GRID_CELL_MARKER
        || name == huiyu_gui_ui::tree::tokenizer::GRID_ITEM_INDEX_ATTR
}

/// 收集某组件节点上**可经运行期通道重推**的字面属性集（升序、已折单位、已滤绑定形态）。
///
/// 纯函数，不碰控件、不建件：既能供 [`apply_baked_attrs`] 下发，也能单独拿来当变更指纹。
/// 只遍历 `component.attributes`（根属性表）——`:hover` / `:clicked` / `:pressed` / `:active`
/// 四张伪类表由工厂在建件期一次性折进控件的专用字段，没有对应的运行期属性名，故不在本表内。
pub fn baked_attrs_of(component: &Component) -> BakedFingerprint {
    let mut out: BakedFingerprint = component
        .attributes
        .iter()
        .filter(|(name, _)| !is_non_attr_channel_key(name))
        .filter_map(|(name, value)| Some((name.clone(), baked_attr_text(value)?)))
        .collect();
    out.sort();
    out
}

/// 把布局解算出的矩形原样写进已建控件：增量路径下 survivor 的**几何**更新入口。
///
/// 为什么这是一条独立原语而不是「把 `x/y/width/height` 也当属性推下去」：几何的唯一真源是
/// locate 解出的 [`LayoutResult`]，而 `set_position` / `set_size` 是 [`Widget`] 的**必填方法**
/// （trait 里无默认体），任何控件都必须实现 ⇒ 这条通道对全部内置件无条件成立。走属性通道反而
/// 要靠 `set_attr` 的默认体（只认 `width`/`height` 两个名字、且 `x`/`y` 根本不认）。
///
/// 与建件期的等价性有代码依据：`create_widget_inner` 的每个 tag 臂都是把 `layout.x/y/width/height`
/// 直传构造函数（该函数内 `layout.` 只出现这四种形态、共 93 处，无第五种读法），所以「先按解算
/// 结果建件」与「建完再刷一次同一个矩形」是同一个写操作跑两遍，幂等。
pub fn apply_widget_rect(widget: &mut dyn Widget, layout: &LayoutResult) {
    widget.set_position(layout.x, layout.y);
    widget.set_size(layout.width, layout.height);
}

/// 把组件节点上的字面属性重推给已建控件：增量路径下 survivor 的**非几何属性**更新入口。
///
/// 走的是既有运行期写入口 [`Widget::set_attr`]（49 个覆写 + `widget_common_attr` 公共兜底），
/// 不新建第三条通道。返回值是本次下发的指纹，交给调用方存着与下轮比对（见
/// [`apply_baked_attrs_if_changed`]）。
///
/// **本函数刻意不管的事**（都属于注册表职责，增量批次接线时在 `set_widget_attr` 那一侧补）：
/// - 标脏 / 整帧请求、`attr_value_memo` 同值短路、隐式动画起补、`visible` 触发的 Overlay 开合、
///   DnD 能力位与 `draggable` 之类的注册表拦截 —— 本函数只管把值写进控件实例；
/// - `width` 一类的布局族属性（含 `wrap_content` 派生位，如 `Label::auto_width`）：它们要 locate
///   重解才有正确尺寸，只刷矩形改不掉派生位。survivor 的这类属性若发生变化，须按**重建**处理 ——
///   Repeater 增量档已按此实现（M106·X2b）：`widget_factory.rs` 的 `is_style_axis_attr` 把布局族切成
///   三条互斥的轴，样式面（`padding*`/`margin*`/`space`/`gap`/`weight`/`min_*`/`max_*`/`opacity` 外加四张
///   伪类表）交 `reconcile_style_churn` 整行重造，几何轴（`width`/`height`/`x`/`y`）由 survivor 的矩形
///   重刷承担，可见性轴（`hidden`）归 `reconcile_visibility` 的建 / 摘。⚠ 本函数**不**覆盖几何轴，故行值
///   在 `wrap_content` 与具体数值之间切换时建件期折出的派生位不会跟着改 —— 该残留登记在 Roadmap。
/// - 建件期副作用（如 `Button::apply_size()` 按 `size` 预设反改 `height`）只在建件臂跑一次，
///   `set_attr("size", …)` 那一臂是各控件自己覆写的，覆盖度不等 ⇒ 含这类属性的模板不在首版范围。
pub fn apply_baked_attrs(widget: &mut dyn Widget, component: &Component) -> BakedFingerprint {
    let baked = baked_attrs_of(component);
    for (name, text) in &baked {
        widget.set_attr(name, text);
    }
    baked
}

/// 指纹相同 ⇒ 整轮跳过重推（返回 `(false, 旧指纹)`）；不同 ⇒ 重推并返回新指纹。
///
/// 「值没变就不动控件」是增量路径的主要收益来源，也是安全垫：跳过时控件一个字段都不碰，
/// 自然不可能出现「增量帧与整树帧画得不一样」。`prev` 为 `None` 表示上轮没记过指纹
/// （件是别的途径建的），一律按「可能变过」处理、照常重推一次。
///
/// 只管非几何属性：几何轴按 survivor 的 [`LayoutResult`] 比（见 [`apply_widget_rect`]），
/// 显隐轴（`hidden`）根本不产生命中——它决定件**存不存在**，归增量对账的 created/removed 集。
///
/// ⚠ 增量路径**必须**调本函数而不是 [`apply_baked_attrs`]：部分属性的 setter 是「方法型」的，
/// 同值重推并不幂等——`Image::set_src` 每次都清 `decoded` / `scaled_cache` 并可能起重解码线程，
/// `Button::set_icon` / `Image::set_tint` 同类。无闸门时每轮重放会把已就绪的位图缓存抹掉、
/// 表现成「图片一闪一闪反复重解」。
pub fn apply_baked_attrs_if_changed(
    widget: &mut dyn Widget,
    component: &Component,
    prev: Option<&BakedFingerprint>,
) -> (bool, BakedFingerprint) {
    let current = baked_attrs_of(component);
    if prev == Some(&current) {
        return (false, current);
    }
    for (name, text) in &current {
        widget.set_attr(name, text);
    }
    (true, current)
}


/// 统一对外入口：调用 `create_widget_inner` 构建控件后，把 DSL `id:` 字符串回填到
/// 覆写了 [`Widget::set_dsl_id`] 的组件（当前含 Button/Tree/List/Tab/Table/ScrollView/
/// MenuBar/Canvas/Code/Mask/MouseArea/Surface/SpeedDial/FloatLayout/Scene3D 等带
/// `id: String` 字段的组件）。无 `id` 字段的组件默认 no-op，行为不变。
///
/// 注意回填的目的**已不是**让主注册表组件或宿主内部件按 id 可寻址——前者由
/// [`WidgetRegistry::register_dsl_id`] 索引承担（见 `WidgetFactory::build_widgets_recursive`），
/// 后者由容器的 [`Widget::inner_dsl_entries`] 明细承担，二者均直接读 `id:` 属性，
/// 与组件有没有 `id` 字段无关。此处回填只为让「持有 `id: String` 字段的组件」自己知道
/// 自己的 DSL id（供其内部逻辑/旧调用点使用），无此字段的组件默认 no-op，行为不变。
/// 控件构造签名：控件域包实现具体 tag 的构造逻辑，经 [`register_widget_factory`]
/// 挂到底座；底座 [`create_widget`] 统一查表，从而单文件巨型 `match` 可按域外迁。
pub type WidgetConstructor = fn(&Component, &LayoutResult, f32) -> Option<WidgetPtr>;

/// 全局控件构造表：键为 DSL tag，值为域包提供的构造函数。
/// 已注册项优先于底座内建 `create_widget_inner`，便于逐 tag 灰度迁移与自定义控件覆盖。
static WIDGET_CONSTRUCTORS: std::sync::OnceLock<std::sync::RwLock<HashMap<&'static str, WidgetConstructor>>> =
    std::sync::OnceLock::new();

/// 注册单个 tag 的构造函数（同 tag 后注册者覆盖先注册者）。
///
/// 不合理点 3 收口：本表是**唯一的内置控件构造表面**（四域包经装配层登记），
/// 与 [`crate::ui::custom_widget::register_custom_widget`] 的用户扩展通道边界明确：
/// - 优先级：`register_widget_factory`（域包内置） > `register_custom_widget`（用户源码扩展） > 未知告警；
/// - 用户通道通过 [`register_custom_widget`] 拒绝覆盖本表已登记的 tag；
/// - 本表若覆盖了先前登记的用户通道同名工厂，给出一次告警，避免静默分叉。
pub fn register_widget_factory(tag: &'static str, ctor: WidgetConstructor) {
    if crate::ui::custom_widget::is_registered_custom_widget(tag) {
        tracing::warn!(
            "register_widget_factory('{}') 覆盖了 B 通道已登记的自定义组件工厂，内置构造优先",
            tag
        );
    }
    let table = WIDGET_CONSTRUCTORS.get_or_init(|| std::sync::RwLock::new(HashMap::new()));
    match table.write() {
        Ok(mut map) => { map.insert(tag, ctor); }
        Err(poisoned) => { poisoned.into_inner().insert(tag, ctor); }
    }
}

/// 查询 tag 对应的外置构造函数。
pub fn widget_factory_for(tag: &str) -> Option<WidgetConstructor> {
    let table = WIDGET_CONSTRUCTORS.get()?;
    match table.read() {
        Ok(map) => map.get(tag).copied(),
        Err(poisoned) => poisoned.into_inner().get(tag).copied(),
    }
}

/// 当前已外置注册的 tag 集合（诊断/门禁用）。
pub fn registered_widget_factory_tags() -> Vec<&'static str> {
    let Some(table) = WIDGET_CONSTRUCTORS.get() else { return Vec::new() };
    let map = match table.read() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let mut tags: Vec<&'static str> = map.keys().copied().collect();
    tags.sort_unstable();
    tags
}

pub fn create_widget(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
    // 通用显隐位 `hidden: true`：不创建控件（全局唯一收口点，覆盖主递归与
    // ScrollView/Dialog/Drawer/FloatLayout/Tab/Badge 等所有宿主内部创建）。
    // 布局层已对该节点推零尺寸空占位，故此处直接返回 None 即实现 display:none 语义。
    if huiyu_gui_ui::tree::locate::is_hidden_component(component) {
        return None;
    }
    // （`opacity` 静态声明的唯一 seed 点）：建件即把该件自身声明的 alpha 写进全局表。
    // 选这里而不是选主渲染递归，是因为本函数是**所有**件的唯一创建口——主注册表的顶层件、
    // ScrollView/Tab/Splitter/Dialog/Drawer/FloatLayout/Badge 的内层件都从这里过，一处落笔
    // 就自动覆盖「内层件独立生效」；而渲染递归只看得见顶层件。
    // 每次建件都写 ⇒ 整树重建天然把运行期写入（动画/伪类）覆盖回 DSL 值。
    set_widget_alpha_own(component.id, huiyu_gui_ui::tree::locate::component_alpha(component));
    // 阶段2：core 单测把四域包源码编入 harness，显式触发一次幂等注册保证工厂表就绪。
    #[cfg(test)]
    crate::test_domain_widgets::register_all();
    // 接缝：域包注册的构造函数优先；未命中才走底座 fallback（自定义组件 + 未知告警）。
    let widget = match widget_factory_for(&component.tag) {
        Some(ctor) => ctor(component, layout, dpi),
        None => create_widget_inner(component, layout, dpi),
    };
    if let (Some(ptr), Some(id)) = (&widget, get_attr_string(component, "id"))
        && let Ok(mut w) = ptr.lock() {
            w.set_dsl_id(&id);
        }
    widget
}

fn create_widget_inner(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
    // 部分单测直接调本函数（绕过 create_widget），同样需要四域工厂表就绪。
    #[cfg(test)]
    crate::test_domain_widgets::register_all();
    let tag = component.tag.as_str();
    // 单测直调本函数时也走同一张外置工厂表，避免绕过阶段2域包构造入口。
    if let Some(ctor) = widget_factory_for(tag) {
        return ctor(component, layout, dpi);
    }
    tracing::debug!("Creating widget: {} with layout x={}, y={}, w={}, h={}", 
                    tag, layout.x, layout.y, layout.width, layout.height);
    match tag {
        _ => {
            // 源码通道工厂表命中 → 实例化（与内置臂同一 WidgetPtr 形态）。
            // 外壳 create_widget 已统一收口 `hidden: true` 与 `set_dsl_id` 回填，
            // 自定义组件因此自动获得两者语义；trait upcasting 把 dyn CustomWidget 升为 dyn Widget。
            if let Some(factory) = crate::ui::custom_widget::lookup_custom_widget_factory(tag) {
                let created = factory(component, layout, dpi);
                if let Some(cw) = created {
                    let w: Box<dyn Widget> = cw;
                    return Some(Arc::new(Mutex::new(w)));
                }
                tracing::debug!("Custom widget '{}' factory declined to create, skipping", tag);
                return None;
            }
            // 两通道均未命中（既非内置、也无模板/工厂）——首次告警、去重，
            // 让「写错组件名不再页面空白无处可查」。跳过 `Component`（嵌套定义已在 A1 提取处告警）。
            warn_unknown_tag_once(tag);
            tracing::debug!("Unknown widget type: {}, skipping", tag);
            None
        }
    }
}

/// 未注册自定义 tag 的去重告警表（同一 tag 只在首次出现时 `warn`，避免每帧/每重建刷屏）。
static UNKNOWN_TAGS_WARNED: once_cell::sync::Lazy<std::sync::RwLock<HashSet<String>>> =
    once_cell::sync::Lazy::new(|| std::sync::RwLock::new(HashSet::new()));

/// 若 `tag` 是首次遇到的未知标签则 `warn` 一次。`Component` 为 A1 保留字，跳过（避免重复告警）。
pub fn warn_unknown_tag_once(tag: &str) {
    if tag == "Component" {
        return;
    }
    let need_warn = {
        let mut set = UNKNOWN_TAGS_WARNED.write().unwrap();
        set.insert(tag.to_string())
    };
    if need_warn {
        tracing::warn!(
            "未知组件标签 '{}'（既非内置、也无 DSL 模板/源码工厂注册），已跳过、不创建 widget。\n\
             若为拼写错误请核对组件名；若为 DSL 自定义组件，请确认已在同一 .ui 顶层用 `Component {{ name: \"{}\" }}` 定义；\
             若为源码自定义组件，请确认已调用 register_custom_widget(\"{}\", factory)。",
            tag, tag, tag
        );
    }
}

/// 递归收集 Badge 的子组件树（前序遍历），为每个子组件调用 create_widget
/// 并以 (component.id, WidgetPtr) 形式缓存——Badge 渲染时按序绘制、事件转发时按 id 派发
///
/// `dsl_ids` 与 `out` **按索引对齐**，取子组件模板的 `id:` 属性（未声明的为空串），供 Badge
/// 经 [`Widget::inner_dsl_entries`] 交出「DSL id → 子件」明细。
/// 只在**真的建出件**时同步 push 两份（`hidden: true` 的节点 `create_widget` 返回 `None`），
/// 否则索引错位 ⇒ 按 id 会拿到隔壁那个子件。
pub fn collect_badge_children(component: &Component, layout: &LayoutResult, dpi: f32, out: &mut Vec<(u64, WidgetPtr)>, dsl_ids: &mut Vec<String>) {
    if let Some(widget) = create_widget(component, layout, dpi) {
        out.push((layout.id, widget));
        dsl_ids.push(component_dsl_id(component).unwrap_or_default());
    }
    for (child_component, child_layout) in component.children.iter().zip(layout.children.iter()) {
        collect_badge_children(child_component, child_layout, dpi, out, dsl_ids);
    }
}

/// 递归解析 Dropdown 子节点 DropdownItem 为 ContextMenuItem 数据项。
///
/// 仿 SpeedDial 的 `collect_speed_dial_items` 模式：遍历 component.children，
/// 匹配 tag 为 `DropdownItem` / `dropdown-item` 的子节点，提取 label / command / icon /
/// disabled / separator 属性，构建 ContextMenuItem。
/// 嵌套的 DropdownItem 子节点递归处理（一期不消费级联，但解析不报错）。
///
/// 分割线有两种写法（定名）：
/// - `separator: true`（文档与演示页口径）：**纯分割线节点**，本节点不再产出菜单项，
///   即使误写了 label 也不落成「空 label 可点的空白行」（旧实现读的是 `divided`，
///   于是 `separator: true` 全部落成空 label 项，点击还会以空 command 派发 `@command`）；
/// - `divided: true`（Element-Plus 兼容写法）：在**该项之前**插一条分割线，菜单项照常产出。
pub fn collect_dropdown_items(children: &[Component]) -> Vec<crate::component::widget::context_menu::ContextMenuItem> {
    use crate::component::widget::context_menu::ContextMenuItem;
    let mut items = Vec::new();
    for child in children {
        let tagl = child.tag.to_lowercase();
        if tagl != "dropdownitem" && tagl != "dropdown-item" {
            continue;
        }
        // 纯分割线节点：只画横线、不可点、不派发
        if get_attr_bool(child, "separator").unwrap_or(false) {
            items.push(ContextMenuItem::separator());
            continue;
        }
        let label = get_attr_string(child, "label")
            .or_else(|| get_attr_string(child, "text"))
            .unwrap_or_default();
        let command = get_attr_string(child, "command")
            .unwrap_or_else(|| label.clone());
        let icon = get_attr_string(child, "icon");
        let disabled = get_attr_bool(child, "disabled").unwrap_or(false);
        let divided = get_attr_bool(child, "divided").unwrap_or(false);

        // `divided: true` ⇒ 在该项之前插入一条分割线
        if divided {
            items.push(ContextMenuItem::separator());
        }

        let mut item = ContextMenuItem::leaf(&label);
        item.command = Some(command);
        item.enabled = !disabled;
        if let Some(ic) = icon {
            item = item.with_icon(ic);
        }
        items.push(item);
    }
    items
}

pub fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        _ => None,
    }
}

/// 把任意 AttrValue 折成文本（供组件 set_attr/apply_attr 统一入口）。
pub fn attr_to_text(v: Option<&AttrValue>) -> Option<String> {
    match v? {
        AttrValue::Number(n, _) => Some(format!("{}", n)),
        AttrValue::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        AttrValue::String(s) | AttrValue::Color(s) | AttrValue::Url(s) => Some(s.clone()),
        _ => None,
    }
}

/// 读一条布局/样式数属性并折算到逻辑像素（`dp`/`pt`/`px`/`%` 各有口径）。
///
/// `pub(crate)` 是给 [`ScrollView::wrap_content_template`] 用的（M106·X1）：内容模板的 `space` 必须
/// 在建件腿与增量落地腿拿到**同一个数**，而 `WidgetFactory::get_attr_float` 不看单位，两者不等价。
///
/// [`ScrollView::wrap_content_template`]: crate::component::widget::scrollview::ScrollView::wrap_content_template
pub fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, unit)) => {
            match unit {
                Some(u) if u == "hx" => Some(*v),
                Some(u) if u == "dp" => Some(*v * 96.0 / 160.0),
                Some(u) if u == "pt" => Some(*v * 96.0 / 72.0),
                Some(u) if u == "px" => Some(*v),
                _ => Some(*v),
            }
        }
        _ => None,
    }
}

pub fn get_attr_url(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 建件期布尔属性读取：兼容 DSL 布尔 `hover-enabled: true` 与字符串 `hover-enabled: "true"`
/// 两种写法（与 [`video_stream_attr`] / `MouseArea::set_attr` 同口径）。
/// 静态属性只认 `AttrValue::Bool` 会让字符串写法在建件期静默失效（实测启动中心卡片
/// 悬停信号从不触发），故此处统一收口。
pub fn get_attr_bool(component: &Component, key: &str) -> Option<bool> {
    match component.attributes.get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
        Some(AttrValue::String(s)) => match s.trim().to_ascii_lowercase().as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// A3：Video 的 `stream` 建件期声明，兼容 DSL 布尔 `stream: true` 与字符串 `stream: "true"`
/// 两种写法（与 Surface 同口径）。抽成纯函数以便不起窗单测钉住「双写法都生效」，
/// 避免重蹈「静态属性只认 Bool、字符串写法静默失效」的覆辙。
pub fn video_stream_attr(component: &Component) -> Option<bool> {
    match component.attributes.get("stream") {
        Some(AttrValue::Bool(b)) => Some(*b),
        Some(AttrValue::String(s)) => Some(s.trim().eq_ignore_ascii_case("true")),
        _ => None,
    }
}

/// DSL `Surface` 上**必须在建件期就到达**的两项流层声明（`advice §4.3` / `§6.3` 前置）。
///
/// 为什么单列成纯函数：静态字面属性**只**由本文件的工厂臂消费（`Surface::set_attr` 的
/// `fit` / `stream` 两条臂服务的是运行期绑定重放），漏读的后果是**静默失效**——
/// `Surface { fit: "cover" stream: "true" }` 看着像生效、实际整页仍走 CPU 双缓冲，
/// 而「转隐藏自动回收层」也失去可依赖的声明源。抽出来后可在不起窗的前提下用常驻单测
/// 钉住「键名 + 取值形态」，防止再被漏读一次。
///
/// 返回 `(合法的 fit 原文, 是否声明要挂流层)`：
/// - `fit` 只认 `contain` / `cover` / `fill` / `none`（大小写与首尾空白容错），
///   非法值 `warn` 后按缺省 `contain` 处理——写错属性名不该毫无动静；
/// - `stream` 同时接受 DSL 布尔 `stream: true` 与字符串 `stream: "true"`（写法两可）。
pub fn surface_static_stream_attrs(component: &Component) -> (Option<String>, bool) {
    let fit = get_attr_string(component, "fit").and_then(|raw| {
        if crate::component::widget::surface::SurfaceFit::parse(&raw).is_some() {
            Some(raw)
        } else {
            tracing::warn!(
                "Surface 的 `fit: \"{raw}\"` 不是合法取值（contain / cover / fill / none），已按默认 contain 处理"
            );
            None
        }
    });
    let stream = match component.attributes.get("stream") {
        Some(AttrValue::Bool(b)) => *b,
        Some(AttrValue::String(s)) => s.trim().eq_ignore_ascii_case("true"),
        _ => false,
    };
    (fit, stream)
}

pub fn get_attr_color(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color::Color> {
    
    
    match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => parse_color(c),
        Some(AttrValue::String(s)) => parse_color(s.as_str()),
        _ => None,
    }
}

/// 获取组件属性的颜色样式（同时支持纯色与 `linear-gradient(...)` 渐变）。
/// 属性缺失或无法识别时返回 `None`，调用方自行选择主题兜底。
pub fn get_attr_color_style(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color_style::ColorStyle> {
    let raw: Option<&String> = match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => Some(c),
        Some(AttrValue::String(s)) => Some(s),
        _ => None,
    };
    raw.and_then(|s| crate::ui::gradient_util::parse_color_style(s))
}

/// 解析单个组件节点的「可继承纯色底色」，用于构建期沿祖先链为无显式底色的 Label 播种继承源。
///
/// 返回值语义：
/// - `background-color` 为（半）透明以外的纯色 → `Some(Explicit(c))`，可作为子树的继承底色；
/// - `background-color` 完全透明（alpha=0）→ `None`：视为透明容器，子组件继续向上穿透继承；
/// - 带图片/渐变背景（`background: url(...)` 或 `background-image`）→ `Some(ThemeSurface)`：
///   中断祖先链并退化为主题 surface 兜底，避免把祖父纯色铺在图片之上（也不劣于旧「白框」语义）；
/// - 无任何背景属性 → `None`：透明容器，子组件穿透继承父链底色。
pub(crate) fn node_solid_bg(component: &Component) -> Option<crate::component::widget::label::BgSource> {
    use crate::component::widget::label::BgSource;
    // 渐变背景视为「非纯色」：中断祖先链并退化为主题 surface 兜底——渐变端点需按图形
    // 包围盒计算，不能把祖父纯色铺在渐变之下，也不把渐变透传给子件继承。
    let bg_raw: Option<&String> = match component.attributes.get("background-color") {
        Some(AttrValue::Color(c)) => Some(c),
        Some(AttrValue::String(s)) => Some(s),
        _ => None,
    };
    if let Some(s) = bg_raw
        && crate::ui::gradient_util::is_gradient_str(s) {
            return Some(BgSource::ThemeSurface);
        }
    if let Some(c) = get_attr_color(component, "background-color") {
        if c.alpha == 0 {
            return None;
        }
        return Some(BgSource::Explicit(c));
    }
    let has_image_bg = matches!(component.attributes.get("background"), Some(AttrValue::Url(_)))
        || component.attributes.contains_key("background-image");
    if has_image_bg {
        return Some(BgSource::ThemeSurface);
    }
    None
}

/// 构建期沿祖先链计算每个组件的「继承底色来源」，产出 `component.id → BgSource` 映射。
///
/// 语义：`out[c.id] = c 的祖先（不含 c 自身）解析出的有效纯色`，供 Label 在 render 时
/// 无显式 background-color 时以此铺底。自身纯色会打断父链（自身即子树的祖先色）；
/// `Window` 无自身底色时以 `ThemeBackground` 兜底播种，使整页 Label 跟随主题背景色。
/// 纯计算，一次 O(n) 遍历组件树，不改动任何组件，也不依赖运行时父子指针。
pub(crate) fn compute_inherited_bg_map(
    components: &[Component],
    parent_ctx: Option<crate::component::widget::label::BgSource>,
    out: &mut HashMap<u64, crate::component::widget::label::BgSource>,
) {
    use crate::component::widget::label::BgSource;
    for c in components {
        // 本节点从祖先继承到的底色（Label 自身消费此值，与自身 background-color 无关）
        if let Some(bgs) = parent_ctx {
            out.insert(c.id, bgs);
        }
        // 自身纯色优先于继承（打断父链）；Window 无底色时以主题背景兜底播种
        let own = node_solid_bg(c).or(if c.tag == "Window" { Some(BgSource::ThemeBackground) } else { None });
        let child_ctx = own.or(parent_ctx);
        compute_inherited_bg_map(&c.children, child_ctx, out);
    }
}

/// 把继承底色注入刚创建的 Label/Text 控件：仅当该控件无显式 background-color 时生效。
/// 非 Label/Text、或该 id 无继承来源、或已有显式底色时均为无操作。
/// 供各构建路径在 `create_widget` 返回后统一调用，避免为 `create_widget` 增加父上下文参数
/// 而波及全部 40+ 组件的调用点。
///
/// 特例 `CheckBox`：它同样只画小方框与文字、不自铺整块背景，而增量重绘不替控件清底，
/// 故需要同一份继承底色来"同色擦除"上一帧字形（否则勾选/取消勾选后文字逐帧叠印变粗）。
///
/// 特例 `Button`：它总是画一块自身矩形填充，但状态底色可以解析成
/// 「不画」（`background-color: transparent`，或 `:active {}` 空块被工厂缺省注入 `transparent`），
/// 于是增量帧里上一帧的选中底色擦不掉，表现为「两个标签同时高亮」。同样注入本份继承底色，
/// 由 `Button::render` 仅在「本帧不画任何底色」时用它铺底（全量帧下该处本就是祖先色，逐像素不变）。
///
/// 特例 `Badge`：其内容子件（Label）由工厂内部创建、不进 registry，主树注入够不到，
/// 故这里下转 Badge 并把 `bg_map` 转交 [`Badge::inject_inherited_bg`]，沿完整祖先链为其子 Label 播种继承色。
/// Badge 自身不铺底：标记是覆盖层，增量擦除交回整帧重合成（见 `dirty_badge_needs_full_render`）。
pub(crate) fn apply_inherited_bg(
    widget: &WidgetPtr,
    component: &Component,
    bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
) {
    apply_inherited_bg_for_id(widget, &component.tag, component.id, bg_map);
}

/// 按 `(tag, template_id)` 注入继承底色，与 [`apply_inherited_bg`] 同源。
///抽出本入口供换肤时刷新宿主自持内部件（它们不在主注册表、没有 `Component` 句柄可传，
/// 但缓存里保留了建件期的 `tag` 与 `template_id`）。
pub(crate) fn apply_inherited_bg_for_id(
    widget: &WidgetPtr,
    tag: &str,
    id: u64,
    bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
) {
    if tag == "Badge" {
        if let Ok(mut w) = widget.lock()
            && let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                badge.inject_inherited_bg(bg_map);
            }
        return;
    }
    // Loading 的透明/无背景擦除色与 Label 同源：继承纯色 > 主题面兜底，
    // 使「父级深色容器里的无背景 Loading」不压一块主题色块。
    if tag == "Loading" {
        if let Some(&bgs) = bg_map.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                    loading.inherited_bg = Some(bgs);
                }
        return;
    }
    if tag == "CheckBox" {
        if let Some(&bgs) = bg_map.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    checkbox.set_inherited_bg(Some(bgs));
                }
        return;
    }
    if tag == "Button" {
        if let Some(&bgs) = bg_map.get(&id)
            && let Ok(mut w) = widget.lock()
                && let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    button.set_inherited_bg(Some(bgs));
                }
        return;
    }
    if tag != "Label" && tag != "Text" {
        return;
    }
    if let Some(&bgs) = bg_map.get(&id)
        && let Ok(mut w) = widget.lock()
            && let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>()
                && label.background_color.is_none() {
                    label.set_inherited_bg(Some(bgs));
                }
}

/// 按具体 widget 类型注入继承底色（不依赖 `Component` / tag 快照）。
/// 供 Tab `content_widgets` 等只保留 `WidgetPtr` 与 template_id 的宿主自持子件换肤重刷。
pub(crate) fn apply_inherited_bg_for_widget(
    widget: &WidgetPtr,
    id: u64,
    bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
) {
    if let Ok(mut w) = widget.lock() {
        if let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
            badge.inject_inherited_bg(bg_map);
            return;
        }
        let Some(&bgs) = bg_map.get(&id) else {
            return;
        };
        if let Some(loading) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
            loading.inherited_bg = Some(bgs);
        } else if let Some(cb) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
            cb.set_inherited_bg(Some(bgs));
        } else if let Some(b) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
            b.set_inherited_bg(Some(bgs));
        } else if let Some(l) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>()
            && l.background_color.is_none() {
                l.set_inherited_bg(Some(bgs));
            }
    }
}

/// 样式 token 重放后刷新已建控件的「继承底色」。
///
/// 建件时 [`compute_inherited_bg_map`] 把祖先纯色烘成 `BgSource::Explicit`；
/// 换肤会改写 `var(--token)` 解析出的祖先底色（如 `.skin-bar` 的 `--bar-bg`），
/// 透明 Button/Label/CheckBox/Loading 在 render 时拿这份烘焙色铺底/擦除，
/// 不刷新就会在顶栏等位置留下旧皮肤色的条纹块（真机换肤「换不干净」的根因）。
pub(crate) fn refresh_inherited_bg(registry: &WidgetRegistry, components: &[Component]) {
    let mut bg_map = HashMap::new();
    compute_inherited_bg_map(components, None, &mut bg_map);
    fn visit(
        components: &[Component],
        registry: &WidgetRegistry,
        bg_map: &HashMap<u64, crate::component::widget::label::BgSource>,
    ) {
        for c in components {
            if let Some(widget) = registry.get(c.id) {
                if bg_map.contains_key(&c.id) {
                    apply_inherited_bg(&widget, c, bg_map);
                } else {
                    clear_inherited_bg(&widget, c);
                }
            }
            visit(&c.children, registry, bg_map);
        }
    }
    visit(components, registry, &bg_map);
    // advice #60/#63：Tab / ScrollView 的自持内部件不进主注册表，主树 visit 扫不到它们。
    // 它们建件时把当时皮肤色烘成 BgSource::Explicit，若不在此按同一份新 bg_map 重刷，
    // 换肤后页内留白、表头等处会永久残留旧皮肤底色（文字却已切到新色板）。
    //
    // #63：宿主可多层嵌套（Tab → ScrollView → VLayout → HLayout → Label），
    // #60 的「Tab/ScrollView 单层刷新」碰不到「Tab 页内 ScrollView 的 cached_widgets」：
    // 内层 Label 的 inherited_bg 永久停在旧皮肤，换肤后表头 24px 文字带残留旧浅色条。
    // 沿 `child_widget_entries` 逐层下钻（与 locate_inner_widget 全递归兜底同源），
    // 深度上限 8 与 `widgets_including_host_inner` 一致。
    let mut frontier: Vec<(u64, WidgetPtr)> = registry
        .widgets
        .iter()
        .map(|(&id, ptr)| (id, ptr.clone()))
        .collect();
    for _depth in 0..=8 {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for (_id, ptr) in frontier {
            let Ok(w) = ptr.lock() else { continue; };
            if let Some(tab) = w.as_any().downcast_ref::<crate::component::widget::tab::TabControl>() {
                tab.refresh_inner_inherited_bg(&bg_map);
            } else if let Some(scroll) = w.as_any().downcast_ref::<crate::component::widget::scrollview::ScrollView>() {
                scroll.refresh_inner_inherited_bg(&bg_map);
            }
            for (cid, child) in w.child_widget_entries() {
                if bg_map.contains_key(&cid) {
                    apply_inherited_bg_for_widget(&child, cid, &bg_map);
                }
                next.push((cid, child));
            }
        }
        frontier = next;
    }
}

/// 祖先不再有可继承纯色时清掉构建期烘焙的旧底色，避免换肤后残留色块。
fn clear_inherited_bg(widget: &WidgetPtr, component: &Component) {
    if component.tag == "Badge" {
        if let Ok(mut w) = widget.lock()
            && let Some(badge) = w.as_any_mut().downcast_mut::<crate::component::widget::badge::Badge>() {
                badge.clear_inherited_bg();
            }
        return;
    }
    if let Ok(mut w) = widget.lock() {
        if component.tag == "Button" {
            if let Some(b) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                b.set_inherited_bg(None);
            }
        } else if component.tag == "CheckBox" {
            if let Some(b) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                b.set_inherited_bg(None);
            }
        } else if component.tag == "Loading" {
            if let Some(l) = w.as_any_mut().downcast_mut::<crate::component::widget::loading::Loading>() {
                l.inherited_bg = None;
            }
        } else if (component.tag == "Label" || component.tag == "Text")
            && let Some(l) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>()
                && l.background_color.is_none() {
                    l.set_inherited_bg(None);
                }
    }
}

/// 浮层宿主（`Dialog` / `Drawer` / `FloatLayout`）内容子树的继承底色映射。
///
/// 这三类组件的子件不走主递归（子件不参与主布局引擎、不进 registry），而在宿主自己的
/// `build_content_children → emit_* → create_and_push` 里裸调 `create_widget` —— 那条链历史上
/// 从不碰 [`apply_inherited_bg`]，继承链在浮层门口直接断开，于是「灰底弹窗里每条 Label 自带一块白底」。
/// ScrollView / Tab 内层早就接好了（先算 map 再逐项注入），本函数就是那个两步的共享出口，
/// 不引入新机制。
///
/// seed 的取值口径必须与宿主本体那笔填充同源：宿主声明了纯色就用它（`node_solid_bg`，透明/渐变
/// 沿用既有「穿透 / 断链」语义），没声明则用 [`BgSource::ThemeDialogBg`] —— 三处面板绘制的兜底都是
/// `bg_opt.unwrap_or(theme.dialog_bg_color)`（`dialog.rs` / `drawer.rs` / `float_layout.rs`），
/// 而 Label 自己的兜底是 `theme.surface_color`，两个常量的差值就是那块白底。
/// 传枚举变体而非烘死色值⇒ 运行期换主题仍跟得上。
pub(crate) fn overlay_content_bg_map(
    host: &Component,
) -> HashMap<u64, crate::component::widget::label::BgSource> {
    use crate::component::widget::label::BgSource;
    let seed = node_solid_bg(host).or(Some(BgSource::ThemeDialogBg));
    let mut map = HashMap::new();
    compute_inherited_bg_map(&host.children, seed, &mut map);
    map
}


/// 从伪类属性 map（`:hover`/`:clicked`）中取出颜色字符串。
/// 兼容两种解析形态：`#rrggbb` 会被 tokenizer 解析为 [AttrValue::Color]，
/// 而命名颜色或带引号的值解析为 [AttrValue::String]。返回原始字符串，
/// 交由各 widget 的 `parse_color` 在使用时再解析。
pub fn pseudo_color(attrs: &HashMap<String, AttrValue>, key: &str) -> Option<String> {
    match attrs.get(key) {
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// 该 Button 是否「声明了选中语义却整条没写 `:active` 块」。
///
/// 选中语义 = `active: true` 或 `active-group`（两者任缺其一都不会出现选中态样式）；
/// `:active` 块只要写了任何东西（哪怕只写 `color`）就不算缺。
///
/// 判据与告警输出**解耦成纯函数**：调用点是 `create_widget_inner`（每次整树重建都跑），
/// 把日志捕获引进单测不划算，而这条判据本身（伪类块落在 `active_attributes`、不在 `attributes`）
/// 正是历史上最容易看错的地方，必须可测。
pub fn lacks_active_block(component: &Component) -> bool {
    let has_active_semantics = get_attr_bool(component, "active").unwrap_or(false)
        || get_attr_string(component, "active-group").is_some();
    has_active_semantics && component.active_attributes.is_empty()
}

/// 「同一 DSL 位置只报一次」的去重登记（见 [`lacks_active_block`]）；`true` = 本位首次、应当输出。
pub fn should_warn_missing_active(key: &str) -> bool {
    static WARNED: std::sync::OnceLock<Mutex<HashSet<String>>> = std::sync::OnceLock::new();
    let set = WARNED.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
    guard.insert(key.to_string())
}

pub fn get_attr_border(component: &Component) -> Option<(f32, huiyu_gui_ui::style::color::Color)> {
    
    
    match component.attributes.get("border") {
        Some(AttrValue::Border(width, _style, color)) => {
            let w = match **width {
                AttrValue::Number(n, _) => n,
                _ => return None,
            };
            let c = match &**color {
                AttrValue::Color(c) => parse_color(c),
                AttrValue::String(s) => parse_color(s.as_str()),
                _ => None,
            }?;
            Some((w, c))
        }
        _ => None,
    }
}

/// 解析布局容器盒阴影简写 `box-shadow: "偏移X 偏移Y [模糊] [扩散] [颜色]"`（值为带引号字符串）。
/// - 前导数值 token（可带 `px` 后缀）依次取 offset-x / offset-y / blur / spread，缺省 0；
/// - 首个非数值 token 起为颜色串（`#rgb`/`#rrggbb`/`#rrggbbaa`/`rgb()`/`rgba()`/命名色），缺省半透黑。
///   未声明 `box-shadow`、或颜色串无法解析 → `None`（零回归：不画阴影、不占用绘制成本）。
pub fn get_attr_box_shadow(
    component: &Component,
) -> Option<crate::component::widget::layout::BoxShadow> {
    let raw = get_attr_string(component, "box-shadow")?;
    parse_box_shadow_str(&raw)
}

/// [`get_attr_box_shadow`] 的**纯字符串**内核：构建期工厂与运行期 `set_attr`
/// （`{{}}` 绑定 / VisualState 覆盖 / 隐式动画）共用同一份解析口径，避免两条路径观感不一致。
pub(crate) fn parse_box_shadow_str(
    raw: &str,
) -> Option<crate::component::widget::layout::BoxShadow> {
    let raw = raw.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("none") {
        return None;
    }
    // 逐个取出前导数值 token，遇首个非数值 token 停手，其余整体作颜色串。
    let mut nums: Vec<f32> = Vec::new();
    let mut color_start: Option<usize> = None;
    for (idx, tok) in raw.split_whitespace().enumerate() {
        let numeric = tok
            .strip_suffix("px")
            .or_else(|| tok.strip_suffix("PX"))
            .unwrap_or(tok)
            .parse::<f32>()
            .is_ok();
        if numeric {
            let cleaned = tok
                .strip_suffix("px")
                .or_else(|| tok.strip_suffix("PX"))
                .unwrap_or(tok);
            nums.push(cleaned.parse::<f32>().unwrap_or(0.0));
        } else {
            color_start = Some(idx);
            break;
        }
    }
    let color_str = match color_start {
        Some(idx) => {
            let mut it = raw.split_whitespace().skip(idx);
            let head = it.next().unwrap_or("");
            let rest = it.collect::<Vec<_>>().join(" ");
            if rest.is_empty() {
                head.to_string()
            } else {
                format!("{} {}", head, rest)
            }
        }
        None => String::new(),
    };
    let color = if color_str.is_empty() {
        huiyu_gui_ui::style::color::Color::rgba(0, 0, 0, 64)
    } else {
        parse_color(&color_str)?
    };
    let get = |i: usize| nums.get(i).copied().unwrap_or(0.0);
    Some(crate::component::widget::layout::BoxShadow {
        offset_x: get(0),
        offset_y: get(1),
        blur: get(2),
        spread: get(3),
        color,
    })
}

// 全仓库唯一的颜色解析实现是 builder::parse_color；此处仅做再导出（re-export），
// 让各 widget 的 `use crate::component::widget::widget_trait::parse_color` 直接复用同一函数，
// 不再另写一份包装函数体。
pub(crate) use crate::ui::builder::parse_color;

// ========== 行模板（List/Tree/Tab）自绘文本的度量与水平对齐 ==========
//
// 这三处的行内文字不走 `Button`/`Label` 组件的排版，而是各自 `render_*_at` 直接摆位置。
// 旧实现用 `text.len() as f32 * font_size * 0.6` 估算字宽：`len()` 是 **UTF-8 字节数**，
// 一个汉字算 3 字节，两个汉字（"查看"）被估成 6×字号×0.6 ≈ 50px，而真实字宽仅约 2×字号，
// 于是居中偏左近 12px、右对齐越界；同一个按钮在通用 `Button` 组件里却是用实测字宽居中的，
// 两条路径观感不一致（"Tree 居中、List 不居中"的错觉即源于此）。

/// 行模板自绘文本的实测宽度（逻辑像素）。
///
/// 优先用渲染器实测 advance（带缓存，与 [`Widget`] 内 `Button` 的
/// `render.get_text_width` 同口径）；渲染器未实现测量（返回 0/非有限值）时回落到
/// 按字符数估算：CJK 按 1.0 字宽、其余按 0.6，与 `List::estimate_child_width` 同口径。
pub(crate) fn row_text_width(render: &dyn Render, text: &str, font_size: f32) -> f32 {
    let measured = render.get_text_width(text, font_size);
    if measured.is_finite() && measured > 0.0 {
        return measured;
    }
    let cjk = text.chars().filter(|c| (*c as u32) > 0x2e80).count() as f32;
    let other = text.chars().count() as f32 - cjk;
    other * font_size * 0.6 + cjk * font_size
}

/// 行模板内 `Label` 文本的水平起点：`center` 按实测字宽在槽内居中、`right` 贴右内缘
/// （留 5px）、其余（含未声明/`left`）左内缩 10px——与旧实现逐像素一致，仅把字宽换成实测值。
pub(crate) fn row_label_text_x(text_width: f32, x: f32, width: f32, h_align: Option<&str>) -> f32 {
    match h_align.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("center") => x + (width - text_width) / 2.0,
        Some("right") => (x + width - text_width - 5.0).max(x),
        _ => x + 10.0,
    }
}

/// 行模板内 `Button` 文本的水平起点：默认居中（与通用 `Button` 一致），
/// 显式 `h-align: left`/`right` 时贴内缘并留 8px 呼吸（同 `Button` 的 `inner_pad`）。
pub(crate) fn row_button_text_x(text_width: f32, x: f32, width: f32, h_align: Option<&str>) -> f32 {
    match h_align.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("left") => x + 8.0,
        Some("right") => (x + width - text_width - 8.0).max(x),
        _ => x + (width - text_width) / 2.0,
    }
}










/// Switch 外部标签切换防残影的行为验证：
/// 外部标签（active-text/inactive-text、active-image/inactive-image）绘于胶囊 bounds 之外、
/// 随开/关换侧，增量重绘只刷新 Switch 自身区域无法清除另一侧旧标签像素。故带标签的开关在
/// 点击切换时须置 `needs_full_render`，走整帧 clear + 父背景重绘消除残影；无标签开关仍走
/// 增量渲染（track+knob 不透明自覆盖，无残影），不应触发全量重绘。
#[cfg(all(test, feature = "tiny-skia"))]
mod switch_toggle_render_tests {
    use super::*;
    use crate::component::widget::switch::Switch;

    fn click_center(reg: &mut WidgetRegistry, id: u64) {
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(300, 200);
        reg.handle_mouse_click(30.0, 16.0, &mut render);
        let _ = id;
    }

    #[test]
    fn labeled_switch_toggle_requests_full_render() {
        let mut reg = WidgetRegistry::new();
        let mut sw = Switch::new(0.0, 0.0, 96.0, 32.0);
        sw.set_active_text("开");
        sw.set_inactive_text("关");
        reg.insert(1, Arc::new(Mutex::new(Box::new(sw) as Box<dyn Widget>)));
        assert!(!reg.needs_full_render, "初始不应为全量渲染");

        click_center(&mut reg, 1);

        let w = reg.get(1).expect("Switch 应在注册表");
        assert!(
            w.lock().unwrap().as_any().downcast_ref::<Switch>().unwrap().checked,
            "点击应切换 checked"
        );
        assert!(reg.needs_full_render, "带外部标签的开关切换须强制全量渲染以清除旧标签残影");
    }

    #[test]
    fn plain_switch_toggle_stays_incremental() {
        let mut reg = WidgetRegistry::new();
        let sw = Switch::new(0.0, 0.0, 60.0, 32.0);
        reg.insert(2, Arc::new(Mutex::new(Box::new(sw) as Box<dyn Widget>)));

        click_center(&mut reg, 2);

        let w = reg.get(2).expect("Switch 应在注册表");
        assert!(
            w.lock().unwrap().as_any().downcast_ref::<Switch>().unwrap().checked,
            "点击应切换 checked"
        );
        assert!(!reg.needs_full_render, "无标签开关走增量渲染，不应触发全量重绘");
    }
}

///  拖拽幽灵**真实像素快照**的验证（只有 CPU 软渲后端能回读画面，故随 `tiny-skia` 特性编译）。
///
/// 锁两件事：① [`Render::peek_region`] 是只读回读——区域按 `scale_factor` 折算成物理像素、越界夹进
/// 画布、零面积与完全离屏取不到；② 起拖带渲染器时幽灵确实拿到快照并按逻辑尺寸还原（HiDPI 下 1:1
/// 不模糊），取不到时自动退成卡片形态。
#[cfg(all(test, feature = "tiny-skia"))]
mod drag_ghost_snapshot_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::color_style::ColorStyle;

    fn registry_draggable_label(win_w: f32, win_h: f32) -> WidgetRegistry {
        let mut reg = WidgetRegistry::new();
        reg.set_window_size(win_w, win_h);
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(0.0, 0.0, ""));
        boxed.set_size(50.0, 50.0);
        reg.insert(1, Arc::new(Mutex::new(boxed)));
        reg.set_drag_caps(1, true, false);
        reg
    }

    /// 在画布 (0,0,50,50) 填一块纯红并落盘到 pixmap，返回该渲染器。
    fn red_frame() -> huiyu_gui_render_tiny_skia::TinySkiaRender {
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(200, 100);
        render.clear();
        let attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 0, 0))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(0, 0, 50, 50), attr)));
        render.flush_shapes();
        render
    }

    #[test]
    fn peek_region_reads_rasterized_pixels() {
        let render = red_frame();
        let sf = render.get_scale_factor();
        let (w, h, px) = render.peek_region(0.0, 0.0, 50.0, 50.0).expect("画布内区域应能回读");
        assert_eq!((w, h), ((50.0 * sf) as u32, (50.0 * sf) as u32), "返回的应是物理像素尺寸");
        assert_eq!(px.len(), (w as usize) * (h as usize) * 4);
        // 取中心取样，避开边缘抗锯齿；tiny-skia 的 pixmap 即预乘 RGBA8。
        let cx = (w / 2) as usize;
        let cy = (h / 2) as usize;
        let i = (cy * w as usize + cx) * 4;
        assert_eq!(&px[i..i + 4], &[255, 0, 0, 255], "回读到的像素须与画面一致");
    }

    #[test]
    fn peek_region_clamps_and_rejects_degenerate() {
        let render = red_frame();
        // 越界：夹进画布而非 panic，且仍能取到有效区域。
        let (w, h, _) = render.peek_region(190.0, 95.0, 50.0, 50.0).expect("越界应被夹到画布内");
        assert!(w > 0 && h > 0);
        assert!(render.peek_region(10.0, 10.0, 0.0, 20.0).is_none(), "零宽取不到");
        assert!(render.peek_region(10.0, 10.0, 20.0, -5.0).is_none(), "负高取不到");
        assert!(render.peek_region(5000.0, 5000.0, 20.0, 20.0).is_none(), "完全离屏取不到");
        assert!(render.peek_region(f32::NAN, 0.0, 20.0, 20.0).is_none(), "非有限坐标取不到");
    }

    #[test]
    fn drag_begin_with_render_captures_snapshot() {
        let mut reg = registry_draggable_label(200.0, 100.0);
        let render = red_frame();
        reg.drag_begin_at_with_render(25.0, 25.0, &render);
        let ghost = reg.drag_ghost.as_ref().expect("应建幽灵");
        let snap = ghost.snapshot.as_ref().expect("有 CPU 渲染器时起拖应取到真实像素快照");
        assert_eq!(snap.scale, render.get_scale_factor());
        // 快照显示尺寸按「物理 / 伸缩因子」还原成被拖项的逻辑尺寸，HiDPI 下即 1:1 不模糊。
        let (w, h) = ghost.size();
        assert!((w - 50.0).abs() < 1.5 && (h - 50.0).abs() < 1.5, "显示尺寸应还原为逻辑 50x50，got {w}x{h}");

        // 无渲染器的入口（单测/离屏）必须回落卡片形态而不是丢掉影像。
        let mut plain = registry_draggable_label(200.0, 100.0);
        plain.drag_begin_at(25.0, 25.0);
        let g = plain.drag_ghost.as_ref().expect("无渲染器也应建幽灵");
        assert!(g.snapshot.is_none(), "无渲染器时不该有快照（退卡片）");
        assert!(g.size().0 > 0.0 && g.size().1 > 0.0, "卡片形态仍须有可见面积");
    }

    /// 结果表在「列右缘调宽热区」起拖时不得退化为整块 Table 快照幽灵
    ///（实测该幽灵会把整张结果表放大叠在左栏与操作栏上）；表头本体列序拖拽不受影响。
    #[test]
    fn draggable_table_resize_hotzone_does_not_build_whole_table_ghost() {
        use crate::component::widget::table::{Table, TableColumn};
        let mut reg = WidgetRegistry::new();
        reg.set_window_size(400.0, 300.0);
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("name", "NAME", 100.0));
        t.push_column(TableColumn::new("kind", "KIND", 100.0));
        t.set_data(vec!["devices".to_string(), "readings".to_string()]);
        reg.insert(9, Arc::new(Mutex::new(Box::new(t) as Box<dyn Widget>)));
        reg.set_drag_caps(9, true, true);
        let render = red_frame();

        reg.drag_begin_at_with_render(100.0, 10.0, &render);
        assert!(reg.drag_ghost.is_none(), "调宽热区不应产生整表快照幽灵");
        assert_eq!(reg.drag_source(), None, "调宽热区不应进入待拖");

        reg.drag_begin_at_with_render(50.0, 10.0, &render);
        assert!(reg.drag_ghost.is_some(), "表头本体仍应正常起列序拖拽");
    }

    /// 影像是否真的随光标落到新位置：先把源抠成快照，再把光标挪到别处，
    /// `render_overlays` 后那一格必须由背景变成被拖项的真实像素。
    /// （取样也借 `peek_region`——它是 pixmap 的纯读口，读自己刚写的内容没有循环论证问题。）
    #[test]
    fn ghost_snapshot_blits_following_the_cursor() {
        let mut reg = registry_draggable_label(200.0, 100.0);
        let mut render = red_frame();
        reg.drag_begin_at_with_render(25.0, 25.0, &render);
        let _ = reg.drag_move_events(150.0, 60.0);
        let (gx, gy, gw, gh) = reg.drag_ghost.as_ref().expect("幽灵应在").rect(200.0, 100.0);
        let (sx, sy) = (gx + gw / 2.0, gy + gh / 2.0);
        let sample = |r: &huiyu_gui_render_tiny_skia::TinySkiaRender| {
            r.peek_region(sx, sy, 1.0, 1.0).map(|(_, _, p)| [p[0], p[1], p[2], p[3]])
        };

        let before = sample(&render).expect("取样点应在画布内");
        reg.render_overlays(&mut render);
        render.flush_shapes();
        let after = sample(&render).expect("取样点应在画布内");

        assert_ne!(before, after, "render_overlays 须把影像 blit 到光标处");
        assert_eq!(after, [255, 0, 0, 255], "blit 的应是被拖项的真实像素（起拖处那块红）");
    }
}



















/// **C8 主腿（`set_widget_attr` 主表命中臂）的常驻回归**：文本变化不再一律打全量帧，
/// 但「必须标脏」与「越界仍全量」两条底线不得松。
///
/// 为什么不只测 label.rs：判据在 Label 里、接入在注册表里。只测前者挡得住「判据写错」，
/// 挡不住「接入腿漏标脏」那种**静默失效**（画面停在旧值、日志里什么都没有）。
#[cfg(all(test, feature = "tiny-skia"))]
mod label_text_incr_leg_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use huiyu_gui_graphics::render::Render;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;
    use huiyu_gui_ui::style::color::Color;

    /// 建一个「已真实渲染过一帧」（三项记账就位、底色不透明）的多行 Label 并登记进注册表。
    /// 刻意走真渲染而不是手改字段：接入腿测的是「渲染过的件改文本」这个真实剖面。
    fn registry_with_painted_label(id: u64) -> (WidgetRegistry, WidgetPtr) {
        let mut label = Label::with_size(4.0, 6.0, 220.0, 64.0, "初始的一长段动态文本内容");
        label.multiline = true;
        label.set_font_size(14.0);
        label.set_background(Color::rgb(250, 250, 252));
        let boxed: WidgetPtr = Arc::new(Mutex::new(Box::new(label) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.insert(id, Arc::clone(&boxed));
        let mut render = TinySkiaRender::new(240, 80);
        render.set_scale_factor(1.0);
        render.clear();
        boxed.lock().unwrap().render(&mut render);
        (reg, boxed)
    }

    #[test]
    fn in_box_text_change_marks_dirty_without_forcing_full_frame() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);
        let id = 790_001_u64;
        let (mut reg, boxed) = registry_with_painted_label(id);
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();

        reg.set_widget_attr(id, "text", "短文本");

        assert!(!reg.needs_full_render, "C8 主腿：盒内文本变化不得再把增量帧打成全量帧");
        assert!(reg.dirty_widgets.contains(&id), "但必须标脏，否则本件根本不会重画");
        assert_eq!(
            boxed.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().text,
            "短文本",
            "值要真的下发到控件"
        );

        // 回退档：同一实例、同一记账下 `=0` 必须又要求全量（同进程 A/B 的另一半）。
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();
        knob.set(false);
        reg.set_widget_attr(id, "text", "又一段短文本");
        assert!(reg.needs_full_render, "HYGUI_LABEL_TEXT_INCR=0 应逐位回到改造前语义");
        assert!(reg.dirty_widgets.contains(&id), "回退档同样要标脏");
        knob.set(true);
    }

    /// 未渲染过 / 新文本越界的改动仍必须整帧：这条钉住「放行」不等于「一律放行」。
    #[test]
    fn out_of_box_text_change_still_forces_full_frame() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);

        // 未渲染：判据第①条命中（无从判断上一帧足迹）。
        let mut reg = WidgetRegistry::new();
        reg.insert(
            790_002,
            Arc::new(Mutex::new(
                Box::new(Label::with_size(4.0, 6.0, 220.0, 64.0, "旧")) as Box<dyn Widget>
            )),
        );
        reg.needs_full_render = false;
        reg.set_widget_attr(790_002, "text", "新");
        assert!(reg.needs_full_render, "没渲染过 ⇒ 保守全量，不得拿空记账当「盒内」证据");

        // 已渲染且为定高多行：新文本行数再多也被自身盒裁剪，新足迹 = 旧足迹 ⇒ 放行增量；
        // （有 z-order 更后的兄弟件与足迹相交时由 `label_footprint_hits_later_sibling` 另行撤回全量，
        // 见下方 `label_footprint_hitting_later_sibling_forces_full_frame`。）
        let (mut reg2, _) = registry_with_painted_label(790_003);
        reg2.needs_full_render = false;
        reg2.dirty_widgets.clear();
        reg2.set_widget_attr(790_003, "text", &"很".repeat(200));
        assert!(!reg2.needs_full_render, "定高多行文本再长也裁在自身盒内 ⇒ 放行增量");
        assert!(reg2.dirty_widgets.contains(&790_003));
    }

    /// C8 兄弟守卫：新足迹与 z-order 更后的兄弟件相交 ⇒ 增量只重画本件会盖住兄弟，必须整帧；
    /// 与更早（更低 z-order）的兄弟相交不触发（本件后画，盖住它们是全量帧本来也会做的事）。
    #[test]
    fn label_footprint_hitting_later_sibling_forces_full_frame() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);
        let id = 790_005_u64;
        let (mut reg, _) = registry_with_painted_label(id);

        // 更早的兄弟（id 更小）与足迹重叠：不触发整帧。
        reg.insert(
            790_004,
            Arc::new(Mutex::new(
                Box::new(Label::with_size(100.0, 30.0, 60.0, 20.0, "早兄弟")) as Box<dyn Widget>,
            )),
        );
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();
        reg.set_widget_attr(id, "text", "短文本");
        assert!(!reg.needs_full_render, "与 z-order 更早的兄弟重叠不得触发整帧");

        // 更后的兄弟（id 更大）与足迹重叠：必须整帧。
        reg.insert(
            790_006,
            Arc::new(Mutex::new(
                Box::new(Label::with_size(100.0, 30.0, 60.0, 20.0, "晚兄弟")) as Box<dyn Widget>,
            )),
        );
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();
        reg.set_widget_attr(id, "text", "又短文本");
        assert!(reg.needs_full_render, "新足迹压到 z-order 更后的兄弟 ⇒ 必须整帧重合成");
        assert!(reg.dirty_widgets.contains(&id));

        // 与更后的兄弟分离时恢复放行增量。
        reg.insert(
            790_006,
            Arc::new(Mutex::new(
                Box::new(Label::with_size(500.0, 500.0, 60.0, 20.0, "远处兄弟")) as Box<dyn Widget>,
            )),
        );
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();
        reg.set_widget_attr(id, "text", "再短文本");
        assert!(!reg.needs_full_render, "与更后兄弟不相交 ⇒ 仍放行增量");
    }

    /// 静默失效守卫：`attr_value_memo` 已记同值（别的写入路径直改过 `l.text`）时
    /// `attr_unchanged` 为真，但控件文本确实变了 ⇒ 必须补标脏。
    #[test]
    fn memo_says_unchanged_but_text_differs_still_marks_dirty() {
        let knob = Label::label_text_incr_knob();
        knob.set(true);
        let id = 790_004_u64;
        let (mut reg, _) = registry_with_painted_label(id);
        reg.attr_value_memo.entry(id).or_default().insert("text".to_string(), "短文本".to_string());
        reg.needs_full_render = false;
        reg.dirty_widgets.clear();

        reg.set_widget_attr(id, "text", "短文本");

        assert!(
            reg.dirty_widgets.contains(&id),
            "memo 判「未变」但控件真变了 ⇒ 必须补标脏（否则画面停在旧值且不报错）"
        );
    }
}

#[cfg(all(test, feature = "tiny-skia"))]
mod m43_tab_popup_tests {
    use super::*;
    use crate::component::widget::{tab::TabControl, dropdown::Dropdown};
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn tab_child(dsl: &str) -> (WidgetRegistry, WidgetPtr, u64) {
        let template = parse_layout(dsl).remove(0);
        let cid = template.id;
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("直接页内件", template);
        let child = tab.find_widget_by_id(cid).unwrap();
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(900001, Arc::new(Mutex::new(Box::new(tab))));
        (reg, child, cid)
    }

    #[test]
    fn m43_direct_tab_dropdown_registers_overlay_and_dispatches_command() {
        let (mut reg, child, cid) = tab_child(r#"Dropdown {
            width: 140px height: 32px label: "操作"
            DropdownItem { label: "保存" command: "save" }
        }"#);
        let (x, y) = child.lock().unwrap().get_position();
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
        reg.handle_mouse_click(x + 10.0, y + 12.0, &mut render);
        assert!(reg.overlay_entries.iter().any(|e| e.source_id == cid));
        assert!(reg.overlay_inner_sources.contains_key(&cid));
        let (px, py, _, _) = {
            let g = child.lock().unwrap();
            g.as_any().downcast_ref::<Dropdown>().unwrap().panel_rect()
        };
        let events = reg.handle_mouse_click(px + 12.0, py + 16.0, &mut render);
        assert!(events.iter().any(|e| e.widget_id == cid && e.event_type == EventType::Command && e.text() == "save"));
        assert!(!reg.overlay_entries.iter().any(|e| e.source_id == cid));
        assert!(!reg.overlay_inner_sources.contains_key(&cid));
    }

    #[test]
    fn m43_direct_tab_select_and_datepicker_have_overlay_channel() {
        for dsl in [
            r#"Select { width: 160px height: 32px options: "A,B" }"#,
            r#"DatePicker { width: 180px height: 32px }"#,
        ] {
            let (mut reg, child, cid) = tab_child(dsl);
            let (x, y) = child.lock().unwrap().get_position();
            let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);
            reg.handle_mouse_click(x + 10.0, y + 12.0, &mut render);
            assert!(reg.overlay_entries.iter().any(|e| e.source_id == cid), "页内浮层未注册: {dsl}");
            reg.handle_mouse_click(750.0, 550.0, &mut render);
            assert!(!reg.overlay_entries.iter().any(|e| e.source_id == cid), "外点后应注销: {dsl}");
        }
    }
}


/// P0-3 拖拽手势会话生命周期：窗口失焦 / 视图切换等失配场景补发一次 `@mouseup` 收尾，
/// 且正常「按下→抬起」仍只派发一次（不双发）。
#[cfg(all(test, feature = "tiny-skia"))]
mod p0_3_gesture_lifecycle_tests {
    use super::*;
    use crate::component::widget::mouse_area::MouseArea;
    use crate::event::event::EventType;
    use std::sync::{Arc, Mutex};

    fn registry_with_mouse_area(id: u64) -> (WidgetRegistry, WidgetPtr) {
        let area = MouseArea::new(100.0, 100.0, 200.0, 150.0);
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(area) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        reg.insert(id, ptr.clone());
        (reg, ptr)
    }

    fn mouse_up_events(events: &[Event]) -> Vec<&Event> {
        events.iter().filter(|e| e.event_type == EventType::MouseUp).collect()
    }

    #[test]
    fn press_then_lost_release_is_finalized_once() {
        const AREA_ID: u64 = 11;
        let (mut reg, area) = registry_with_mouse_area(AREA_ID);
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        // 按下 → 拖拽（模拟拖拽中窗口失焦/视图切换，mouseup 永不抵达）。
        let press = reg.handle_mouse_click(120.0, 130.0, &mut render);
        assert!(press.iter().any(|e| e.event_type == EventType::MouseDown && e.widget_id == AREA_ID));
        assert!(area.lock().unwrap().as_any().downcast_ref::<MouseArea>().unwrap().is_pressed);
        let (dragging, _) = reg.handle_mouse_drag(140.0, 150.0, &mut render);
        assert!(dragging, "按下后的拖拽应进入拖拽态");
        assert!(area.lock().unwrap().as_any().downcast_ref::<MouseArea>().unwrap().is_dragging);

        // 失配收尾：补发恰好一次 @mouseup，坐标取最后已知指针位置（140,150 → 局部 40,50）。
        let fin = reg.finish_dangling_mouse_gesture();
        let ups = mouse_up_events(&fin);
        assert_eq!(ups.len(), 1, "失配补发必须恰好一次 @mouseup");
        assert_eq!(ups[0].widget_id, AREA_ID);
        assert_eq!(ups[0].text(), "40.0,50.0", "补发坐标应为最后已知指针位置的区域局部坐标");
        assert!(fin.iter().all(|e| e.event_type != EventType::Click), "失配收尾不得补发 @click");
        {
            let a = area.lock().unwrap();
            let a = a.as_any().downcast_ref::<MouseArea>().unwrap();
            assert!(!a.is_pressed && !a.is_dragging, "补发收尾后必须清空按下/拖拽态");
        }

        // 幂等：重复调用不再补发（不会双发）。
        assert!(reg.finish_dangling_mouse_gesture().is_empty(), "重复收尾不得再次补发");
    }

    #[test]
    fn normal_press_release_dispatches_once_and_finish_does_not_duplicate() {
        const AREA_ID: u64 = 12;
        let (mut reg, area) = registry_with_mouse_area(AREA_ID);
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        let press = reg.handle_mouse_click(120.0, 130.0, &mut render);
        assert!(press.iter().any(|e| e.event_type == EventType::MouseDown && e.widget_id == AREA_ID));

        // 正常抬起：@mouseup + @click 各一次。
        let rel = reg.handle_mouse_release(125.0, 135.0, &mut render);
        assert_eq!(mouse_up_events(&rel).len(), 1, "正常抬起只派发一次 @mouseup");
        assert_eq!(rel.iter().filter(|e| e.event_type == EventType::Click).count(), 1);
        {
            let a = area.lock().unwrap();
            let a = a.as_any().downcast_ref::<MouseArea>().unwrap();
            assert!(!a.is_pressed && !a.is_dragging, "正常抬起后按下/拖拽态已复位");
        }

        // 正常抬起后即使再触发失配收尾（如随后切视图/失焦）也不得重复补发。
        assert!(reg.finish_dangling_mouse_gesture().is_empty(), "正常抬起后不得再补发 @mouseup");
    }
}

#[cfg(all(test, feature = "tiny-skia"))]
mod p1_4_patch_widget_attrs_tests {
    use super::*;
    use crate::component::widget::layout::{Layout, LayoutType};
    use crate::component::widget::mouse_area::MouseArea;
    use std::sync::{Arc, Mutex};

    fn mouse_area_ptr(x: f32, y: f32, w: f32, h: f32) -> WidgetPtr {
        Arc::new(Mutex::new(Box::new(MouseArea::new(x, y, w, h)) as Box<dyn Widget>))
    }

    fn area_rect(ptr: &WidgetPtr) -> (f32, f32, f32, f32) {
        let w = ptr.lock().unwrap();
        let a = w.as_any().downcast_ref::<MouseArea>().unwrap();
        (a.x, a.y, a.width, a.height)
    }

    /// P1-4：几何类属性直接落到活体控件字段，并标脏 + 置全帧（旧像素需整帧擦除）。
    #[test]
    fn patch_geometry_updates_fields_and_marks_dirty() {
        let mut reg = WidgetRegistry::new();
        let ptr = mouse_area_ptr(10.0, 20.0, 100.0, 50.0);
        reg.insert(21, ptr.clone());
        assert!(
            reg.patch_widget_attrs(21, &[("x", "120"), ("y", "64"), ("width", "240"), ("height", "80")]),
            "合法几何 patch 应成功"
        );
        assert_eq!(area_rect(&ptr), (120.0, 64.0, 240.0, 80.0), "几何字段应就地更新");
        assert!(reg.dirty_widgets.contains(&21), "patch 后该件应进脏集合");
        assert!(reg.needs_full_render, "移动/缩放需整帧擦除旧像素");
    }

    /// P1-4：无效 id / 不支持属性 / 非法值一律整体拒绝且不改树（供调用方回退整篇重建）。
    #[test]
    fn patch_rejects_invalid_id_unsupported_attr_and_bad_value() {
        let mut reg = WidgetRegistry::new();
        let ptr = mouse_area_ptr(10.0, 20.0, 100.0, 50.0);
        reg.insert(21, ptr.clone());
        reg.dirty_widgets.clear();

        assert!(!reg.patch_widget_attrs(999, &[("x", "1")]), "无效 id 应返回 false");
        assert!(!reg.patch_widget_attrs(21, &[("color", "#fff")]), "不支持属性应返回 false");
        assert!(!reg.patch_widget_attrs(21, &[("x", "abc")]), "非法数值应返回 false");
        assert!(
            !reg.patch_widget_attrs(21, &[("x", "55"), ("color", "red")]),
            "混合不支持属性应整体拒绝"
        );
        assert!(!reg.patch_widget_attrs(21, &[("visible", "maybe")]), "非法 visible 应返回 false");
        assert_eq!(area_rect(&ptr), (10.0, 20.0, 100.0, 50.0), "被拒绝的 patch 不得留下半更新");
        assert!(reg.dirty_widgets.is_empty(), "被拒绝的 patch 不得标脏");
    }

    /// P1-4：父容器是布局容器时改尺寸 → 标记父布局 `layout_dirty` 与父容器脏位。
    #[test]
    fn patch_size_on_layout_child_marks_parent_layout_dirty() {
        let mut reg = WidgetRegistry::new();
        let parent: WidgetPtr = Arc::new(Mutex::new(
            Box::new(Layout::new(LayoutType::VLayout, 0.0, 0.0, 400.0, 300.0)) as Box<dyn Widget>,
        ));
        let child = mouse_area_ptr(0.0, 0.0, 50.0, 20.0);
        reg.insert(30, parent.clone());
        reg.insert(31, child.clone());
        reg.set_parent(31, 30);
        reg.dirty_widgets.clear();

        assert!(reg.patch_widget_attrs(31, &[("width", "80")]));
        {
            let p = parent.lock().unwrap();
            let l = p.as_any().downcast_ref::<Layout>().unwrap();
            assert!(l.layout_dirty, "改尺寸应标记父布局处于待重排态");
        }
        assert!(reg.dirty_widgets.contains(&30), "父容器应登记脏位");
        assert_eq!(area_rect(&child), (0.0, 0.0, 80.0, 20.0));
    }

    /// P1-4：`visible` false/true 切换运行期隐藏集合（渲染递归跳过/恢复）。
    #[test]
    fn patch_visible_toggles_runtime_hidden_set() {
        let mut reg = WidgetRegistry::new();
        let ptr = mouse_area_ptr(0.0, 0.0, 10.0, 10.0);
        reg.insert(21, ptr.clone());
        assert!(reg.patch_widget_attrs(21, &[("visible", "false")]));
        assert!(reg.is_widget_hidden(21), "visible:false 应登记运行期隐藏");
        assert!(reg.needs_full_render);
        assert!(reg.patch_widget_attrs(21, &[("visible", "true")]));
        assert!(!reg.is_widget_hidden(21), "visible:true 应恢复显示");
    }

    /// P1-4：`opacity` 走既有透明度作用域通道（ALPHA_OWN）并置全帧。
    #[test]
    fn patch_opacity_writes_alpha_scope() {
        let mut reg = WidgetRegistry::new();
        let ptr = mouse_area_ptr(0.0, 0.0, 10.0, 10.0);
        reg.insert(21, ptr);
        assert!(reg.patch_widget_attrs(21, &[("opacity", "0.5")]));
        assert_ne!(widget_alpha_own(21), 255, "opacity 写入应改变全局透明度真源");
        assert!(reg.needs_full_render, "透明度变化需整帧合成");
    }
}

/// P1-6 拖放语义增强 + 指示线 Overlay 原语无头单测：
/// 嵌套布局中 `@drop` 语义字段计算、指示层显示/清除与不吞事件。
#[cfg(all(test, feature = "tiny-skia"))]
mod p1_6_drop_semantics_and_indicator_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use crate::component::widget::mouse_area::MouseArea;
    use std::sync::{Arc, Mutex};

    fn place_label(reg: &mut WidgetRegistry, id: u64, x: f32, y: f32, w: f32, h: f32) {
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(x, y, ""));
        boxed.set_size(w, h);
        reg.insert(id, Arc::new(Mutex::new(boxed)));
    }

    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 嵌套布局 `root(VLayout 100) > sub(VLayout 101) > [Label 201, Label 202]`：
    /// 落点在 202 上时 Drop 事件携带容器 id / 路径 / 布局 tag / 命中子下标 / 候选矩形。
    #[test]
    fn drop_event_carries_layout_semantics_in_nested_container() {
        let mut reg = WidgetRegistry::new();
        // 源（可拖拽）
        place_label(&mut reg, 1, 300.0, 300.0, 40.0, 40.0);
        reg.set_drag_caps(1, true, false);
        // 嵌套落点容器（VLayout）及其两个子件
        place_label(&mut reg, 101, 0.0, 0.0, 200.0, 200.0);
        reg.set_drag_caps(101, false, true);
        place_label(&mut reg, 201, 10.0, 10.0, 80.0, 40.0);
        place_label(&mut reg, 202, 10.0, 60.0, 80.0, 40.0);
        // 源树快照（布局树）：100 > 101 > [201, 202]
        let mut sub = comp("VLayout", 101);
        sub.children.push(comp("Label", 201));
        sub.children.push(comp("Label", 202));
        let mut root = comp("VLayout", 100);
        root.children.push(sub);
        reg.set_focus_source(&[root]);

        reg.drag_begin_at(320.0, 320.0);
        assert_eq!(reg.drag_source(), Some(1));
        // 越阈值移到 202 中心 (50,80)
        let _ = reg.drag_move_events(50.0, 80.0);
        let _ = reg.drag_move_events(50.0, 80.0);
        let evs = reg.drag_release_events(50.0, 80.0);
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("drop");
        assert_eq!(drop.widget_id, 101);
        assert_eq!(drop.drop_container_id, Some(101), "容器 id 应为落点容器");
        assert_eq!(drop.drop_layout.as_deref(), Some("VLayout"), "布局类型应取容器 tag");
        assert_eq!(drop.drop_container_path.as_deref(), Some("100/101"), "容器路径为源树根到容器的 id 串");
        assert_eq!(drop.drop_child_index, Some(1), "落点命中第二个子件（下标 1）");
        assert_eq!(
            drop.drop_candidate_rect,
            Some((10.0, 60.0, 80.0, 40.0)),
            "候选矩形应取命中子件矩形"
        );
    }

    /// 无行级插入位与无子件命中时，候选矩形退化到容器自身矩形；非主树件按父链给路径。
    #[test]
    fn drop_semantics_fallback_to_container_rect_and_parent_chain() {
        let mut reg = WidgetRegistry::new();
        place_label(&mut reg, 301, 0.0, 0.0, 120.0, 90.0);
        let mut root = comp("VLayout", 100);
        let mut sub = comp("HLayout", 101);
        sub.children.push(comp("Label", 301));
        root.children.push(sub);
        reg.set_focus_source(&[root]);

        // 命中容器空白处（无子件命中、无行级插入位）→ 候选矩形 = 容器自身矩形。
        let sem = reg.drop_semantics_for(301, 500.0, 500.0);
        assert_eq!(sem.container_id, Some(301));
        assert_eq!(sem.layout.as_deref(), Some("Label"));
        assert_eq!(sem.container_path.as_deref(), Some("100/101/301"));
        assert_eq!(sem.child_index, None);
        assert_eq!(sem.candidate_rect, Some((0.0, 0.0, 120.0, 90.0)));

        // 非主树件（302 不在 focus_source）：路径退化为 widget_parents 父链。
        place_label(&mut reg, 302, 10.0, 10.0, 30.0, 30.0);
        reg.set_parent(302, 301);
        let sem2 = reg.drop_semantics_for(302, 15.0, 15.0);
        assert_eq!(sem2.container_id, Some(302));
        assert_eq!(sem2.layout, None, "非源树件无 tag");
        assert_eq!(sem2.container_path.as_deref(), Some("301/302"));
        assert_eq!(sem2.candidate_rect, Some((10.0, 10.0, 30.0, 30.0)));
    }

    /// 指示层：设置/更新/清除状态正确，且对点击/命中/遮挡全部透明（不吞事件）。
    #[test]
    fn drop_indicator_shows_clears_and_never_blocks_input() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let area: WidgetPtr = Arc::new(Mutex::new(Box::new(MouseArea::new(100.0, 100.0, 100.0, 100.0)) as Box<dyn Widget>));
        reg.insert(41, area);
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        // 设置指示层（覆盖 MouseArea 区域）
        reg.set_drop_indicator(Some((120.0, 120.0, 60.0, 60.0)), DropIndicatorStyle::default());
        assert_eq!(reg.drop_indicator_bounds(), Some((120.0, 120.0, 60.0, 60.0)));
        assert!(reg.has_overlay(), "指示层应为 Overlay 条目");
        assert!(!reg.has_blocking_overlay(), "指示层不得按阻塞型 Overlay 处理");
        assert!(reg.overlay_hit_test(130.0, 130.0).is_none(), "指示层不得参与 Overlay 命中");
        // 渲染不 panic
        reg.render_overlays(&mut render);

        // 指示层覆盖区域内点击仍落到基础层 MouseArea
        let evs = reg.handle_mouse_click(150.0, 150.0, &mut render);
        assert!(
            evs.iter().any(|e| e.event_type == EventType::MouseDown && e.widget_id == 41),
            "指示层覆盖区域的点击不得被吞，应落到下层组件"
        );

        // 更新到新矩形
        reg.set_drop_indicator(Some((0.0, 0.0, 10.0, 2.0)), DropIndicatorStyle { ghost: true, color: None });
        assert_eq!(reg.drop_indicator_bounds(), Some((0.0, 0.0, 10.0, 2.0)));
        // 传 None 清除
        reg.set_drop_indicator(None, DropIndicatorStyle::default());
        assert_eq!(reg.drop_indicator_bounds(), None);
        assert!(!reg.has_overlay(), "清除后不应残留指示层条目");
    }

    /// 拖拽松手/取消自动清除指示层（无需应用手工清）。
    #[test]
    fn drop_indicator_auto_cleared_on_drag_release_and_cancel() {
        // 松手路径
        let mut reg = WidgetRegistry::new();
        place_label(&mut reg, 1, 0.0, 0.0, 40.0, 40.0);
        place_label(&mut reg, 2, 200.0, 0.0, 80.0, 80.0);
        reg.set_drag_caps(1, true, false);
        reg.set_drag_caps(2, false, true);
        reg.drag_begin_at(20.0, 20.0);
        let _ = reg.drag_move_events(240.0, 40.0);
        reg.set_drop_indicator(Some((200.0, 0.0, 80.0, 2.0)), DropIndicatorStyle::default());
        assert!(reg.drop_indicator_bounds().is_some());
        let evs = reg.drag_release_events(240.0, 40.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop));
        assert_eq!(reg.drop_indicator_bounds(), None, "松手后指示层应自动清除");

        // 取消路径
        reg.drag_begin_at(20.0, 20.0);
        let _ = reg.drag_move_events(240.0, 40.0);
        reg.set_drop_indicator(Some((200.0, 0.0, 80.0, 2.0)), DropIndicatorStyle::default());
        let _ = reg.drag_cancel_events();
        assert_eq!(reg.drop_indicator_bounds(), None, "取消拖拽后指示层应自动清除");
    }
}

/// P2-8 辅助线 Overlay 原语无头单测：设置/更新/清空状态正确，且对点击/命中/遮挡透明。
#[cfg(all(test, feature = "tiny-skia"))]
mod p2_8_guide_lines_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use crate::component::widget::mouse_area::MouseArea;
    use std::sync::{Arc, Mutex};

    fn place_label(reg: &mut WidgetRegistry, id: u64, x: f32, y: f32, w: f32, h: f32) {
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(x, y, ""));
        boxed.set_size(w, h);
        reg.insert(id, Arc::new(Mutex::new(boxed)));
    }

    /// 辅助线：设置/同态更新/清空状态正确，且不拦截点击/悬停/Overlay 命中。
    #[test]
    fn guide_lines_show_update_clear_and_never_block_input() {
        let mut reg = WidgetRegistry::new();
        reg.window_width = 800.0;
        reg.window_height = 600.0;
        let area: WidgetPtr =
            Arc::new(Mutex::new(Box::new(MouseArea::new(100.0, 100.0, 100.0, 100.0)) as Box<dyn Widget>));
        reg.insert(41, area);
        let mut render = huiyu_gui_render_tiny_skia::TinySkiaRender::new(800, 600);

        // 设置一竖一横两条辅助线（显式视口）
        let vp = (10.0, 20.0, 500.0, 400.0);
        let lines = [(GuideAxis::Vertical, 150.0), (GuideAxis::Horizontal, 180.0)];
        reg.set_guide_lines(&lines, Some(vp), GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), Some(vp));
        assert!(reg.has_overlay(), "辅助线应为 Overlay 条目");
        assert!(!reg.has_blocking_overlay(), "辅助线不得按阻塞型 Overlay 处理");
        assert!(reg.overlay_hit_test(150.0, 180.0).is_none(), "辅助线不得参与 Overlay 命中");
        // 渲染不 panic
        reg.render_overlays(&mut render);

        // 辅助线覆盖区域内点击仍落到基础层 MouseArea
        let evs = reg.handle_mouse_click(150.0, 150.0, &mut render);
        assert!(
            evs.iter().any(|e| e.event_type == EventType::MouseDown && e.widget_id == 41),
            "辅助线覆盖区域的点击不得被吞，应落到下层组件"
        );

        // 同状态重复设置：不重复注册、bounds 不变
        reg.set_guide_lines(&lines, Some(vp), GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), Some(vp));

        // 更新到新坐标
        reg.set_guide_lines(&[(GuideAxis::Vertical, 300.0)], Some(vp), GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), Some(vp));

        // viewport=None 取整窗
        reg.set_guide_lines(&[(GuideAxis::Vertical, 50.0)], None, GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), Some((0.0, 0.0, 800.0, 600.0)));

        // 非有限值被剔除 → 等价清空
        reg.set_guide_lines(&[(GuideAxis::Vertical, f32::NAN)], Some(vp), GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), None);
        assert!(!reg.has_overlay(), "清空后不应残留辅助线条目");

        // 显式再设后用空列表清空
        reg.set_guide_lines(&lines, Some(vp), GuideLineStyle::default());
        assert!(reg.guide_lines_bounds().is_some());
        reg.set_guide_lines(&[], Some(vp), GuideLineStyle::default());
        assert_eq!(reg.guide_lines_bounds(), None);

        // clear_guide_lines 幂等
        reg.clear_guide_lines();
        assert_eq!(reg.guide_lines_bounds(), None);
    }

    /// 拖拽松手/取消自动清除辅助线（无需应用手工清）。
    #[test]
    fn guide_lines_auto_cleared_on_drag_release_and_cancel() {
        let vp = (0.0, 0.0, 400.0, 300.0);
        // 松手路径
        let mut reg = WidgetRegistry::new();
        place_label(&mut reg, 1, 0.0, 0.0, 40.0, 40.0);
        place_label(&mut reg, 2, 200.0, 0.0, 80.0, 80.0);
        reg.set_drag_caps(1, true, false);
        reg.set_drag_caps(2, false, true);
        reg.drag_begin_at(20.0, 20.0);
        let _ = reg.drag_move_events(240.0, 40.0);
        reg.set_guide_lines(&[(GuideAxis::Vertical, 100.0)], Some(vp), GuideLineStyle::default());
        assert!(reg.guide_lines_bounds().is_some());
        let evs = reg.drag_release_events(240.0, 40.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop));
        assert_eq!(reg.guide_lines_bounds(), None, "松手后辅助线应自动清除");

        // 取消路径
        reg.drag_begin_at(20.0, 20.0);
        let _ = reg.drag_move_events(240.0, 40.0);
        reg.set_guide_lines(&[(GuideAxis::Horizontal, 50.0)], Some(vp), GuideLineStyle::default());
        let _ = reg.drag_cancel_events();
        assert_eq!(reg.guide_lines_bounds(), None, "取消拖拽后辅助线应自动清除");
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/widget_trait.rs");
