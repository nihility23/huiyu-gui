//! 徽标控件模块
//! 提供参照 Element UI Badge 实现的徽标组件：
//! 包裹任意内容（子组件），并在内容右上角显示标记（数字/文字/小圆点）。
//!
//! 徽标内部自行渲染子组件（子组件不进入全局 WidgetRegistry），
//! 以此保证"先画内容、后画徽标"的 z-order（registry 为 HashMap 迭代，顺序不可靠）。
//! 子组件的鼠标交互（Button 按下/hover/释放、Label hover）通过 Badge 的
//! handle_content_* 方法转发，事件以子组件自身 id 派发。

use std::cell::{Cell, RefCell};

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::widget_trait::{Clickable, ClickCallback, Widget, WidgetPtr, render_child_in_alpha};

/// 徽标控件结构体
/// 包裹内容并在角上显示标记，支持数字溢出（max+）、小圆点（is-dot）、
/// 前后缀文本、自定义文字/描边配色、四角定位与偏移等自定义能力
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Badge {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 徽标显示内容（字符串或数字文本）
    pub value: String,
    /// 最大值，value 为数字且超过该值时显示 "{max}+"（Element 默认 99）
    pub max: Option<i64>,
    /// 是否以小圆点形式显示徽标
    pub is_dot: bool,
    /// 是否隐藏徽标（内容仍正常显示）
    pub hidden: bool,
    /// 主题类型：primary / success / warning / error(danger) / info（默认 error 红色）
    #[bind("type")]
    pub badge_type: String,
    /// value 为数字 0 时的标记策略：true → 隐藏徽标标记（子组件照常显示）；
    /// false（默认）→ 即使 value 为 0 仍显示标记。
    pub show_zero: bool,
    /// 自定义徽标背景色（覆盖 type 主题色）
    pub color: Option<Color>,
    /// 徽标文字字号
    pub font_size: f32,
    /// 徽标标记内容前缀文本（拼在计数/值前面，如 "共"）
    pub prefix: String,
    /// 徽标标记内容后缀文本（拼在计数/值后面，如 "条"）
    pub suffix: String,
    /// 徽标文字颜色（覆盖默认白色）
    pub text_color: Option<Color>,
    /// 徽标描边颜色（设置后启用描边）
    pub border_color: Option<Color>,
    /// 徽标描边宽度（像素，默认 0 无描边；设了 border-color 时至少 1）
    pub border_width: f32,
    /// 徽标标记定位角：top-right（默认）/ top-left / bottom-right / bottom-left
    pub corner: String,
    /// 标记相对默认锚点的水平偏移（正数向右，像素）
    pub offset_x: f32,
    /// 标记相对默认锚点的垂直偏移（正数向下，像素）
    pub offset_y: f32,
    /// 背景色（用于增量重绘时清除自身区域残影，可选）
    pub background_color: Option<ColorStyle>,
    /// 上一帧实际绘制的标记矩形（屏幕坐标）。标记隐藏、移动或尺寸变化时，
    /// 增量帧不再自行擦除，改由整帧 clear + 重合成恢复被覆盖的内容。
    #[bind(skip)]
    last_mark_rect: Cell<Option<(f32, f32, f32, f32)>>,
    /// 当前是否处于增量渲染帧（由注册表在脏件渲染前注入）。
    #[bind(skip)]
    render_incremental: Cell<bool>,
    /// 布局空间里的徽标原点（构建期由布局引擎给出），用于算出「当前渲染原点相对布局原点的位移」。
    ///
    /// 内容子件的坐标由布局引擎按此原点算出，而滚动容器（ScrollView）每帧只平移徽标本身
    /// （`set_position` → `render` → 复位），不会递归平移宿主内部持有的子件。故渲染时须按
    /// 位移把子件搬到屏幕坐标，否则滚动后只有标记跟着走、包裹的文字/图片钉在布局绝对位置。
    #[bind(skip)]
    base_x: f32,
    #[bind(skip)]
    base_y: f32,
    /// 包裹的子组件（id 为子组件的 component.id，事件转发时作为事件 widget_id）
    /// 其坐标持久保存在布局空间（与徽标 `base_x/base_y` 同源），渲染期平移后立即复位，
    /// 这样 ScrollView 以「内容坐标」（`鼠标 y + scroll_offset`）做的命中判定仍然成立。
    content_widgets: RefCell<Vec<(u64, WidgetPtr)>>,
    /// 与 `content_widgets` **按索引对齐**的 DSL `id:` 明细（未写 `id:` 的位置为空串）。
    ///
    /// 内容子件由工厂在 Badge 内部创建、**不进主注册表**，既写不进
    /// 构建期的 `dsl_index`，也没有 [`Widget::dsl_id`] 可比对（Label 一类 tag 根本不覆写它）——
    /// 于是「按 id 取值」的通道过去只能命中 Badge 本身、穿不进它的子件。改由本明细旁挂 id，
    /// 经 [`Widget::inner_dsl_entries`] 交出，与 ScrollView 内容 / Tab 页 / Splitter 面板同一出口。
    content_dsl_ids: RefCell<Vec<String>>,
    /// 点击回调（满足 Clickable trait 接口，徽标本身不直接响应点击）
    click_callback: Option<ClickCallback>,
}

impl Badge {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            value: String::new(),
            max: None,
            is_dot: false,
            hidden: false,
            badge_type: String::new(),
            show_zero: false,
            color: None,
            font_size: 12.0,
            prefix: String::new(),
            suffix: String::new(),
            text_color: None,
            border_color: None,
            border_width: 0.0,
            corner: String::new(),
            offset_x: 0.0,
            offset_y: 0.0,
            background_color: None,
            last_mark_rect: Cell::new(None),
            render_incremental: Cell::new(false),
            base_x: x,
            base_y: y,
            content_widgets: RefCell::new(Vec::new()),
            content_dsl_ids: RefCell::new(Vec::new()),
            click_callback: None,
        }
    }

    /// 设置包裹的子组件列表（由工厂在创建 Badge 时注入）。
    ///
    /// `dsl_ids` 与 `children` **按索引对齐**，取自各子组件模板的 `id:` 属性（未声明的为空串），
    /// 供 [`Widget::inner_dsl_entries`] 交出「DSL id → 子件」明细；长度不足一律按「该位置无 id」
    /// 处理（不影响渲染与事件转发，只影响能否按 id 寻址）。
    pub fn set_children(&mut self, children: Vec<(u64, WidgetPtr)>, dsl_ids: Vec<String>) {
        *self.content_dsl_ids.borrow_mut() = dsl_ids;
        *self.content_widgets.borrow_mut() = children;
    }

    /// 包裹的子组件数量（日志用）
    pub fn content_count(&self) -> usize {
        self.content_widgets.borrow().len()
    }

    /// 沿祖先链为内部**无显式底色**的子 Label 注入继承底色（构建期调用）。
    ///
    /// Badge 的内容子件由工厂内部创建、不进全局 registry，故主树注入够不到它们；
    /// 这里按 `bg_map[component.id]` 命中后下转 Label 并写入 `inherited_bg`。
    /// 该 `bg_map` 由 `compute_inherited_bg_map` 沿完整组件树（含 Badge 后代）算出，
    /// 因而子 Label 能正确继承 Badge 所在容器的底色，而非恒铺主题 surface（浅色＝白框）。
    /// Badge 自身不铺底色：标记是覆盖层，擦除旧足迹必须交回整帧重合成
    /// （见 [`crate::component::widget::widget_trait::WidgetRegistry::dirty_badge_needs_full_render`]）。
    pub fn inject_inherited_bg(
        &mut self,
        bg_map: &std::collections::HashMap<u64, crate::component::widget::label::BgSource>,
    ) {
        use crate::component::widget::label::Label;
        for (id, widget) in self.content_widgets.borrow().iter() {
            if let Some(&bgs) = bg_map.get(id)
                && let Ok(mut w) = widget.lock()
                    && let Some(label) = w.as_any_mut().downcast_mut::<Label>()
                        && label.background_color.is_none() {
                            label.set_inherited_bg(Some(bgs));
                        }
        }
    }

    /// 清掉内容子 Label 的继承底色（祖先不再有可继承纯色时调用，避免换肤后残留旧色块）。
    pub fn clear_inherited_bg(&mut self) {
        use crate::component::widget::label::Label;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock()
                && let Some(label) = w.as_any_mut().downcast_mut::<Label>()
                    && label.background_color.is_none() {
                        label.set_inherited_bg(None);
                    }
        }
    }

    /// 按 component.id 查找内部子组件并设置属性（供 {{}} 绑定推送），命中返回 true
    pub fn set_child_attr(&mut self, child_id: u64, attr_name: &str, value: &str) -> bool {
        for (id, widget) in self.content_widgets.borrow().iter() {
            if *id == child_id
                && let Ok(mut w) = widget.lock() {
                    crate::component::widget::widget_trait::set_widget_attr_with_common(&mut **w, attr_name, value);
                    return true;
                }
        }
        false
    }

    /// 主题类型对应的徽标背景色（Element 色板）
    /// `error` 与历史别名 `danger` 同色（红）；空/未知值回退红色（默认）。
    fn theme_color(&self) -> Color {
        if let Some(c) = self.color {
            return c;
        }
        match self.badge_type.trim().to_lowercase().as_str() {
            "primary" => Color::rgb(64, 158, 255),   // #409EFF
            "success" => Color::rgb(103, 194, 58),   // #67C23A
            "warning" => Color::rgb(230, 162, 60),   // #E6A23C
            "info" => Color::rgb(144, 147, 153),     // #909399
            // error 为主名，danger 为兼容别名，二者同为红色，亦为未指定 type 时的默认色
            _ => Color::rgb(245, 108, 108), // #F56C6C
        }
    }

    /// 是否需要显示徽标标记
    fn is_mark_visible(&self) -> bool {
        if self.hidden {
            return false;
        }
        if self.is_dot {
            return true;
        }
        // 值与前后缀文本全为空时无内容可显示
        if self.value.trim().is_empty() && self.prefix.is_empty() && self.suffix.is_empty() {
            return false;
        }
        // show-zero 为 true 且 value 是数字 0 时隐藏标记（子组件仍照常渲染）
        if self.show_zero
            && let Ok(v) = self.value.trim().parse::<f64>()
                && v == 0.0 {
                    return false;
                }
        true
    }

    /// 徽标核心显示文本（处理 max 溢出：数字超过 max 显示 "{max}+"；未设 max 则原样显示）
    fn core_text(&self) -> String {
        if let Some(max) = self.max
            && let Ok(v) = self.value.trim().parse::<i64>()
                && v > max {
                    return format!("{}+", max);
                }
        self.value.clone()
    }

    /// 徽标最终显示文本 = 前缀 + 核心 + 后缀（供自定义展示，如 "共 3 条"）
    fn display_text(&self) -> String {
        let core = self.core_text();
        if self.prefix.is_empty() && self.suffix.is_empty() {
            core
        } else {
            format!("{}{}{}", self.prefix, core, self.suffix)
        }
    }

    /// 标记中心锚点（依 corner 取组件四角之一，再叠加 offset）
    fn mark_anchor(&self) -> (f32, f32) {
        let corner = self.corner.trim().to_lowercase().replace('_', "-");
        let (mut cx, mut cy) = match corner.as_str() {
            "top-left" | "left-top" => (self.x, self.y),
            "bottom-left" | "left-bottom" => (self.x, self.y + self.height),
            "bottom-right" | "right-bottom" => (self.x + self.width, self.y + self.height),
            // 默认 top-right（Element 风格：中心对齐内容右上角）
            _ => (self.x + self.width, self.y),
        };
        cx += self.offset_x;
        cy += self.offset_y;
        (cx, cy)
    }

    /// 计算标记（小圆点或数字胶囊）的包围盒
    fn mark_rect(&self, render: &dyn Render) -> (f32, f32, f32, f32) {
        // 标记中心对齐所选角（默认右上角，各溢出半个尺寸，Element 风格）
        let (cx, cy) = self.mark_anchor();
        if self.is_dot {
            let s = 8.0f32;
            (cx - s / 2.0, cy - s / 2.0, s, s)
        } else {
            let text = self.display_text();
            let tw = render.get_text_width(&text, self.font_size);
            let h = self.font_size + 6.0;
            let w = (tw + 12.0).max(h);
            (cx - w / 2.0, cy - h / 2.0, w, h)
        }
    }

    /// 标记的实际像素足迹：在绘制矩形外再包含居中描边的半个线宽。
    /// 局部擦除与裁剪扩展都必须使用这一范围，避免留下描边残影。
    fn mark_footprint(&self, render: &dyn Render) -> (f32, f32, f32, f32) {
        self.expanded_mark_rect(self.mark_rect(render))
    }

    fn expanded_mark_rect(&self, rect: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
        let (mx, my, mw, mh) = rect;
        let bw = if self.border_color.is_some() { self.border_width.max(1.0) } else { self.border_width };
        let bleed = (bw.max(0.0) / 2.0).ceil();
        (mx - bleed, my - bleed, mw + bleed * 2.0, mh + bleed * 2.0)
    }

    /// `dirty_region_hint` 没有渲染上下文，用「每个字符最多 1em」估算新标记宽度。
    /// 这是保守上界，只扩大局部脏区，不会漏画新标记。
    fn estimated_mark_footprint(&self) -> Option<(f32, f32, f32, f32)> {
        if !self.is_mark_visible() {
            return None;
        }
        let (cx, cy) = self.mark_anchor();
        let rect = if self.is_dot {
            let s = 8.0f32;
            (cx - s / 2.0, cy - s / 2.0, s, s)
        } else {
            let tw = self.display_text().chars().count() as f32 * self.font_size.max(0.0);
            let h = self.font_size + 6.0;
            let w = (tw + 12.0).max(h);
            (cx - w / 2.0, cy - h / 2.0, w, h)
        };
        Some(self.expanded_mark_rect(rect))
    }

    /// 标记相对组件矩形的溢出包围盒（供父容器局部重绘时扩展裁剪区）。
    /// 标记中心对齐组件右上角，会向上/向右溢出组件边界；若容器把重绘
    /// 裁剪在组件矩形内，增量重绘后标记顶部会被裁掉（表现为数字上半缺失）。
    /// 返回值为绝对坐标；无可见标记或未溢出时返回 None。
    pub fn overflow_rect(&self, render: &dyn Render) -> Option<(f32, f32, f32, f32)> {
        if !self.is_mark_visible() {
            return None;
        }
        let (mx, my, mw, mh) = self.mark_footprint(render);
        let x1 = mx.min(self.x);
        let y1 = my.min(self.y);
        let x2 = (mx + mw).max(self.x + self.width);
        let y2 = (my + mh).max(self.y + self.height);
        if x1 < self.x || y1 < self.y || x2 > self.x + self.width || y2 > self.y + self.height {
            Some((x1, y1, x2 - x1, y2 - y1))
        } else {
            None
        }
    }

    /// 丢弃上一帧标记的盒外足迹记录（**不再画任何擦除底色**）。
    ///
    /// 标记浮在包裹内容、父容器与兄弟件之上，属覆盖层：增量帧里没有「透明补底」能恢复
    /// 被它遮住的像素——普通透明绘制是 no-op，`punch_transparent` 只打洞露出窗口/3D 下层，
    /// 而旧实现用祖先底色铺一块不透明矩形，父容器（蓝色顶栏）或兄弟件（选中灰底按钮）
    /// 与它不同色时就留下白框。真正擦除由整帧 `clear()` + 按声明顺序重合成完成：
    /// 注册表把「脏集合里有 Badge」折算为 `needs_full_render`（`dirty_badge_needs_full_render`），
    /// 渲染入口因此走全量分支，本方法在 `render_incremental=false` 时不会被调用。
    fn erase_last_mark(&self, _render: &mut dyn Render) {
        self.last_mark_rect.set(None);
    }

    pub fn render(&self, render: &mut dyn Render) {
        // 0. 增量帧只清掉上一帧标记的盒外足迹记账，不画任何擦除底色。
        // 真要擦掉旧标记一律走整帧重合成（dirty_badge_needs_full_render），否则必然在
        // 父容器/兄弟件上留下一块与它们不同色的「白框」。
        if self.render_incremental.get() {
            self.erase_last_mark(render);
        }

        // 1. 可选背景填充整个"内容区 ∪ 标记区"，清除增量重绘残影
        if let Some(bg) = self.background_color.clone() {
            let (mx, my, mw, mh) = self.mark_rect(render);
            let fx = self.x.min(mx);
            let fy = self.y.min(my);
            let fw = (self.x + self.width).max(mx + mw) - fx;
            let fh = (self.y + self.height).max(my + mh) - fy;
            let bg_rect = Rectangle::new(fx as i32, fy as i32, fw as i32, fh as i32);
            let bg_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(bg));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_attr)));
        }

        // 2. 渲染包裹的子组件内容。
        // 子件坐标是「布局空间」的绝对坐标（按构建期徽标原点算出），而滚动容器只平移徽标本身：
        // ScrollView 每帧 `set_position` → `render` → 复位，不会递归平移宿主内部子件。故这里
        // 先按「当前原点 - 布局原点」的位移把子件搬到屏幕坐标，画完立即复位——复位是必需的，
        // 容器的事件命中仍以内容坐标（鼠标坐标 + scroll_offset）与子件布局坐标比对。
        let (dx, dy) = (self.x - self.base_x, self.y - self.base_y);
        let shifted = dx.abs() > f32::EPSILON || dy.abs() > f32::EPSILON;
        for (cid, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                // 内层子件各自的 `opacity` 独立生效（宿主 Badge 自身的声明由主渲染递归压栈）
                if !shifted {
                    render_child_in_alpha(&**w, render, *cid);
                    continue;
                }
                let (ox, oy) = w.get_position();
                w.set_position(ox + dx, oy + dy);
                render_child_in_alpha(&**w, render, *cid);
                w.set_position(ox, oy);
            }
        }

        // 3. 在内容之上绘制徽标标记（抽出为 render_mark，供整页末尾统一合成复用）。
        self.render_mark(render);
    }

    /// 仅绘制徽标标记（数字胶囊 / 小圆点 + 文字），不含背景铺底与包裹内容。
    ///
    /// 从 [`Badge::render`] 的步骤3 抽出：通用渲染在整页基础层末尾（常驻层 rail 叠加之后、
    /// flush/save_background/render_overlays 之前）对**主树**徽标补调本方法，让溢出到 rail
    /// 条带的标记重新压在内容与 rail 之上（原型 Element Badge 的 z-order：标记恒在最上）。
    /// [`Badge::render`] 内仍内联调用它，故各渲染路径的首次绘制行为逐字节不变。
    pub fn render_mark(&self, render: &mut dyn Render) {
        if !self.is_mark_visible() {
            // 整帧重绘已由清屏移除旧标记；增量帧若直接调用本方法，也只清掉盒外足迹记账。
            if self.render_incremental.get() {
                self.erase_last_mark(render);
            }
            self.last_mark_rect.set(None);
            return;
        }
        let (mx, my, mw, mh) = self.mark_rect(render);
        let mark_color = self.theme_color();
        let radius = Radius::new_with_same(Unit::Px((mh / 2.0) as i32));
        let mark_rect = Rectangle::new_with_radius(mx as i32, my as i32, mw as i32, mh as i32, radius);
        let mut mark_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(mark_color)));
        // 描边：设了 border-color 时至少 1px；仅设 border-width 也可启用（缺色回退白色）
        let bw = if self.border_color.is_some() { self.border_width.max(1.0) } else { self.border_width };
        if bw > 0.0 {
            let bc = self.border_color.unwrap_or(Color::rgb(255, 255, 255));
            mark_attr = mark_attr
                .stroke_attr(StrokeAttr::new().line_width(bw as u32).color_style(ColorStyle::Color(bc)));
        }
        render.draw_shape(Shape::Rectangle(ShapeAttr(mark_rect, mark_attr)));

        if !self.is_dot {
            let text = self.display_text();
            let tw = render.get_text_width(&text, self.font_size);
            let tx = mx + (mw - tw) / 2.0;
            let ty = my + (mh - self.font_size) / 2.0;
            let mark_text = Text::new(tx as i32, ty as i32, text)
                .with_font(Font::new(crate::theme::get_theme().font_family.clone(), self.font_size));
            let text_color = self.text_color.unwrap_or(Color::rgb(255, 255, 255));
            let text_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(mark_text, text_attr)));
        }
        self.last_mark_rect.set(Some(self.mark_footprint(render)));
    }

    // ===== 子组件事件转发 =====

    /// 转发点击到内部子组件：命中可点击的 Button 时置为按下态，返回该子组件 id
    pub fn handle_content_click(&mut self, mx: f32, my: f32) -> Option<u64> {
        for (id, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock()
                && let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.handle_press(mx, my) {
                        return Some(*id);
                    }
        }
        None
    }

    /// 转发鼠标移动到内部子组件（Button/Label hover），状态变化返回 true
    pub fn handle_content_mouse_move(&mut self, mx: f32, my: f32) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let old = btn.is_hovered;
                    btn.handle_hover(mx, my);
                    if old != btn.is_hovered {
                        changed = true;
                    }
                } else if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    let old = label.is_hovered;
                    let hit = mx >= label.x && mx <= label.x + label.width
                        && my >= label.y && my <= label.y + label.height;
                    if old != hit {
                        label.is_hovered = hit;
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// 转发鼠标释放：复位内部 Button 按下态，有复位动作返回 true
    pub fn handle_content_mouse_release(&mut self) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock()
                && let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.is_pressed {
                        btn.handle_release();
                        changed = true;
                    }
        }
        changed
    }

    /// 清除内部子组件的 hover/按下状态（overlay 拦截等场景），有变化返回 true
    pub fn clear_content_interaction(&mut self) -> bool {
        let mut changed = false;
        for (_, widget) in self.content_widgets.borrow().iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>()
                    && btn.is_hovered {
                        btn.is_hovered = false;
                        changed = true;
                    }
                if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>()
                    && label.is_hovered {
                        label.is_hovered = false;
                        changed = true;
                    }
            }
        }
        changed
    }
}

impl Widget for Badge {
    /// 交出内容子件的 DSL `id:` 明细并逐子件**继续下钻**，使
    /// `with_widget_by_id::<Label>("user_label")` 能穿进 Badge 包住的具名子件（过去只有
    /// Badge 本身可命中，常驻层里的用户名 Label 只能永远显示 `.ui` 静态文案）。
    /// 子件重建（整树重建 / `hidden` 切换）时 `set_children` 整体替换两份明细 ⇒ 旧 id 自动失效。
    fn inner_dsl_entries(&self) -> Vec<(String, WidgetPtr)> {
        // 先取指针并释放 RefCell borrow，再逐个下钻（下钻可能重入其他容器的缓存）。
        let (named, all): (Vec<(String, WidgetPtr)>, Vec<WidgetPtr>) = {
            let children = self.content_widgets.borrow();
            let dsl_ids = self.content_dsl_ids.borrow();
            let named = children
                .iter()
                .enumerate()
                .filter_map(|(i, (_, w))| {
                    dsl_ids
                        .get(i)
                        .filter(|d| !d.is_empty())
                        .map(|d| (d.clone(), w.clone()))
                })
                .collect();
            let all = children.iter().map(|(_, w)| w.clone()).collect();
            (named, all)
        };
        let mut entries = named;
        for w in all {
            if let Ok(cw) = w.lock() {
                entries.extend(cw.inner_dsl_entries());
            }
        }
        entries
    }

    /// 按 id 取包裹子组件，供拖拽总线寻址 Badge 内容里声明了 `draggable`/`drop-target`
    /// 的组件（子件由工厂内部创建并注入、不进主注册表）。无滚动，折算量 `(0,0)`。
    fn dnd_inner_find(&self, id: u64) -> Option<(WidgetPtr, (f32, f32))> {
        let children = self.content_widgets.borrow();
        if let Some((_, widget)) = children.iter().find(|(cid, _)| *cid == id) {
            return Some((widget.clone(), (0.0, 0.0)));
        }
        for (_, widget) in children.iter() {
            if let Ok(cw) = widget.lock()
                && let Some(found) = cw.dnd_inner_find(id) {
                    return Some(found);
                }
        }
        None
    }

    fn render(&self, render: &mut dyn Render) {
        Badge::render(self, render);
    }

    fn set_render_incremental(&mut self, incremental: bool) {
        self.render_incremental.set(incremental);
    }

    /// 把增量脏区从控件盒扩展到「旧标记足迹 ∪ 新标记足迹」。
    /// 注册表只在这一局部窗口内裁剪/提交，既不会裁掉盒外徽标，也不牵连整页。
    fn dirty_region_hint(&self) -> Option<Vec<(f32, f32, f32, f32)>> {
        if !self.render_incremental.get() {
            return None;
        }
        let mut region = (self.x, self.y, self.width, self.height);
        let mut extend = |r: (f32, f32, f32, f32)| {
            let x1 = region.0.min(r.0);
            let y1 = region.1.min(r.1);
            let x2 = (region.0 + region.2).max(r.0 + r.2);
            let y2 = (region.1 + region.3).max(r.1 + r.3);
            region = (x1, y1, x2 - x1, y2 - y1);
        };
        if let Some(old) = self.last_mark_rect.get() {
            extend(old);
        }
        if let Some(new) = self.estimated_mark_footprint() {
            extend(new);
        }
        Some(vec![region])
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

    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // value/max/is-dot/hidden/show-zero/type 等可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

impl Clickable for Badge {
    fn on_click(&mut self) {
        if let Some(callback) = &mut self.click_callback {
            callback();
        }
    }

    fn set_click_callback(&mut self, callback: ClickCallback) {
        self.click_callback = Some(callback);
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/badge.rs");
