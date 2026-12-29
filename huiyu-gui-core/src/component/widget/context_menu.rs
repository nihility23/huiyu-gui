//! 上下文菜单（右键菜单）模块
//! 独立的浮层组件：通过 Overlay 层渲染一棵可级联的菜单树，支持图标 / 快捷键提示 /
//! 禁用置灰 / 分割线 / 任意深度子菜单。与通用文本面板 [`super::popup::Popup`] 解耦——
//! Popup 只负责「单面板文本弹出」，本组件专注「多级菜单项」的展开、悬停与命中派发。

use crate::component::widget::widget_trait::{Widget, Clickable, OverlayEntry, OverlayRenderFn, OverlayClickFn};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{Font, FontWeight};
use std::sync::Arc;
use std::sync::Mutex;

/// 菜单每项高度（逻辑像素）
pub const MENU_ITEM_H: f32 = 32.0;
/// 菜单分割线行高度（逻辑像素，较普通项更矮）
pub const MENU_SEP_H: f32 = 9.0;

/// 上下文菜单项节点（可递归）。
///
/// - `separator == true`：分割线行，不可悬停、不可点击派发；
/// - `children` 非空：该项为**子菜单（级联）**分支，悬停时在其右侧展开子面板；
/// - 否则为叶子项，点击派发 `@select`。
#[derive(Clone)]
pub struct ContextMenuItem {
    pub label: String,
    pub separator: bool,
    pub children: Vec<ContextMenuItem>,
    /// 左侧图标：文本/符号/emoji，或以 `.svg` / `.png` / `.jpg` / `.webp` 结尾的资源路径
    /// （走 `asset_image::load_rgba` 光栅化，advice §26）；`None` 不占图标列。
    pub icon: Option<String>,
    /// 右侧快捷键提示文本（右对齐、次要色）；`None` 不显示。
    pub shortcut: Option<String>,
    /// 命令标识，与快捷键提示独立；Dropdown 点击时优先派发此值。
    pub command: Option<String>,
    /// 是否可用；`false` 置灰、不悬停高亮、不可点击派发、不展开子菜单。
    pub enabled: bool,
    /// 文本颜色覆盖（图标/标签/箭头）；`None` 跟随主题（正常/禁用色）。
    pub color: Option<Color>,
    /// 该项行底色覆盖（常态背景，悬停高亮仍覆盖其上）；`None` 无额外底色。支持纯色与渐变。
    pub background_color: Option<ColorStyle>,
    /// 字号覆盖（默认 13.0）；`None` 用默认。
    pub font_size: Option<f32>,
    /// 字体族覆盖（默认跟随主题）；`None` 用主题字体。
    pub font_family: Option<String>,
    /// 是否加粗。
    pub bold: bool,
}

impl ContextMenuItem {
    pub fn leaf(label: impl Into<String>) -> Self {
        Self { label: label.into(), separator: false, children: Vec::new(), icon: None, shortcut: None, command: None, enabled: true,
            color: None, background_color: None, font_size: None, font_family: None, bold: false }
    }
    pub fn separator() -> Self {
        Self { label: String::new(), separator: true, children: Vec::new(), icon: None, shortcut: None, command: None, enabled: false,
            color: None, background_color: None, font_size: None, font_family: None, bold: false }
    }
    pub fn branch(label: impl Into<String>, children: Vec<ContextMenuItem>) -> Self {
        Self { label: label.into(), separator: false, children, icon: None, shortcut: None, command: None, enabled: true,
            color: None, background_color: None, font_size: None, font_family: None, bold: false }
    }
    #[inline]
    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }
    /// 链式设置左侧图标字形。
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self { self.icon = Some(icon.into()); self }
    /// 链式设置右侧快捷键提示。
    pub fn with_shortcut(mut self, sc: impl Into<String>) -> Self { self.shortcut = Some(sc.into()); self }
    /// 链式设置命令标识。
    pub fn with_command(mut self, command: impl Into<String>) -> Self { self.command = Some(command.into()); self }
    /// 链式设置可用状态。
    pub fn with_enabled(mut self, enabled: bool) -> Self { self.enabled = enabled; self }
    /// 链式设置文本颜色。
    pub fn with_color(mut self, color: Color) -> Self { self.color = Some(color); self }
    /// 链式设置行底色。
    pub fn with_background_color(mut self, color: Color) -> Self { self.background_color = Some(ColorStyle::Color(color)); self }
    /// 链式设置字号。
    pub fn with_font_size(mut self, size: f32) -> Self { self.font_size = Some(size); self }
    /// 链式设置字体族。
    pub fn with_font_family(mut self, family: impl Into<String>) -> Self { self.font_family = Some(family.into()); self }
    /// 链式设置加粗。
    pub fn with_bold(mut self, bold: bool) -> Self { self.bold = bold; self }
    /// 有效字号（默认 13.0）。
    #[inline]
    pub fn eff_font_size(&self) -> f32 { self.font_size.unwrap_or(13.0) }
    /// 有效字体族（跟随主题，可被覆盖）。
    pub fn eff_font_family(&self) -> String {
        self.font_family.clone().unwrap_or_else(|| crate::theme::get_theme().font_family.clone())
    }
    /// 有效字重。
    #[inline]
    pub fn eff_weight(&self) -> FontWeight { if self.bold { FontWeight::Bold } else { FontWeight::Normal } }
    #[inline]
    fn row_h(&self) -> f32 {
        if self.separator { MENU_SEP_H } else { MENU_ITEM_H }
    }
}

/// 单个菜单面板的矩形（面板 = 一层菜单）。
#[derive(Clone, Copy)]
struct MenuPanelRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl MenuPanelRect {
    #[inline]
    fn contains(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.w && my >= self.y && my <= self.y + self.h
    }
}

/// 一层面板的高度：普通项 `MENU_ITEM_H`，分割线行 `MENU_SEP_H`。
fn panel_height(items: &[ContextMenuItem]) -> f32 {
    items.iter().map(|it| it.row_h()).sum()
}

/// 第 `idx` 行的顶部相对偏移（累加上方各行高度）。
fn row_top_within(items: &[ContextMenuItem], idx: i32) -> f32 {
    if idx <= 0 {
        return 0.0;
    }
    items[..(idx as usize).min(items.len())].iter().map(|it| it.row_h()).sum()
}

/// 相对 `rel`（距面板顶部）落在哪一行；越界返回 -1。命中行可能是叶子/分支/分割线。
fn row_index_within(items: &[ContextMenuItem], rel: f32) -> i32 {
    let mut top = 0.0f32;
    for (i, it) in items.iter().enumerate() {
        let h = it.row_h();
        if rel < top + h {
            return i as i32;
        }
        top += h;
    }
    -1
}

/// 沿悬停路径 `path` 展开各级面板，对每一层调用 `f(items_slice, panel_rect, hovered_index)`。
///
/// `path[k]` 为第 `k` 层的悬停行索引；当该行是分支（`children` 非空）时展开下一层子面板。
/// 子面板默认贴父面板右缘，超出窗口宽度时翻转到左缘；纵向贴该行顶部，超出窗口底部时上移夹取。
#[allow(clippy::too_many_arguments)] // 递归遍历几何与回调参数天然平铺，泛型 where 子句不宜封装
fn walk_menus<'a, F>(
    root: &'a [ContextMenuItem],
    rx: f32,
    ry: f32,
    rw: f32,
    path: &[i32],
    win_w: f32,
    win_h: f32,
    mut f: F,
) where
    F: FnMut(&'a [ContextMenuItem], MenuPanelRect, i32),
{
    let root_rect = MenuPanelRect { x: rx, y: ry, w: rw, h: panel_height(root) };
    f(root, root_rect, path.first().copied().unwrap_or(-1));

    let mut items: &'a [ContextMenuItem] = root;
    let mut px = rx;
    let mut py = ry;
    let mut k = 0usize;
    loop {
        let idx = match path.get(k) {
            Some(&v) if v >= 0 => v as usize,
            _ => break,
        };
        let node = match items.get(idx) {
            Some(n) => n,
            None => break,
        };
        // 分支项为空或禁用时不展开子面板（禁用项不可级联）
        if node.children.is_empty() || !node.enabled {
            break;
        }
        let child_h = panel_height(&node.children);
        let row_top = row_top_within(items, idx as i32);
        let mut cx = px + rw;
        if win_w > 0.0 && cx + rw > win_w {
            cx = (px - rw).max(4.0);
        }
        let mut cy = py + row_top;
        if win_h > 0.0 && cy + child_h > win_h {
            cy = (win_h - child_h - 4.0).max(4.0);
        }
        let rect = MenuPanelRect { x: cx, y: cy, w: rw, h: child_h };
        let hov = path.get(k + 1).copied().unwrap_or(-1);
        f(&node.children, rect, hov);
        items = &node.children;
        px = cx;
        py = cy;
        k += 1;
    }
}

/// 计算悬停路径所展开面板的并集矩形（用于 Overlay bounds）。
fn compute_bounds(
    root: &[ContextMenuItem],
    rx: f32,
    ry: f32,
    rw: f32,
    path: &[i32],
    win_w: f32,
    win_h: f32,
) -> (f32, f32, f32, f32) {
    let mut min_x = rx;
    let mut min_y = ry;
    let mut max_x = rx + rw;
    let mut max_y = ry + panel_height(root);
    walk_menus(root, rx, ry, rw, path, win_w, win_h, |_it, pl, _h| {
        min_x = min_x.min(pl.x);
        min_y = min_y.min(pl.y);
        max_x = max_x.max(pl.x + pl.w);
        max_y = max_y.max(pl.y + pl.h);
    });
    (min_x, min_y, max_x - min_x, max_y - min_y)
}

/// 悬停路径 `cur` 中第 `di` 层面板对应的项切片（沿分支下行 `di` 次）。
fn items_at<'a>(root: &'a [ContextMenuItem], cur: &[i32], di: usize) -> &'a [ContextMenuItem] {
    let mut items = root;
    for j in 0..di {
        let idx = match cur.get(j) {
            Some(&v) if v >= 0 => v as usize,
            _ => return items,
        };
        match items.get(idx) {
            Some(n) => items = &n.children,
            None => return items,
        }
    }
    items
}

/// 上下文菜单点击结果。
#[derive(Debug)]
pub enum MenuClickAction {
    /// 命中叶子项：派发 `@select`（value=标签，item_index=根层序号），调用方随后关闭整个菜单。
    /// `command`：逐项 `@select` / `command` 声明的回调名；`None` 时走菜单级 `@select` 路由。
    Select { label: String, index: i32, command: Option<String> },
    /// 命中分支/分割线/面板留白：保持菜单展开（不关闭、不派发）。
    Branch,
    /// 点击落在所有已展开面板之外：关闭整个菜单。
    Close,
}

/// 上下文菜单（右键菜单）组件。
///
/// 作为浮层组件（不参与常规布局，`is_floating_component` 认定），通过 Overlay 层渲染。
/// 由 `WidgetFactory::show_context_menu(name, x, y)` 在光标处弹出：定位、自适应高度、
/// 注册 Overlay、悬停展开级联、点击叶子派发 `@select` 并关闭。
pub struct ContextMenu {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// 组件名（供按名定位弹出，如 "ctx_menu"）
    pub name: String,
    /// 是否可见（弹出状态）
    pub is_visible: bool,
    /// 是否点击外部关闭
    pub close_on_click_outside: bool,
    /// 菜单树（根层各项）。叶子项点击派发 `@select`、分支项悬停展开级联子菜单、分割线不可交互。
    pub items: Vec<ContextMenuItem>,
    /// 当前展开/悬停路径：`hover_path[k]` 为第 k 层面板的悬停行索引（-1 无）。
    /// 用共享 Mutex&lt;Vec&gt; 以便 Overlay 渲染闭包读到实时值而无需重注册数据（bounds 变化时才重注册）。
    pub hover_path: Arc<Mutex<Vec<i32>>>,
}

impl ContextMenu {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            name: String::new(),
            is_visible: false,
            close_on_click_outside: true,
            items: Vec::new(),
            hover_path: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// 设置菜单树。
    pub fn set_items(&mut self, items: Vec<ContextMenuItem>) {
        self.items = items;
    }

    /// 菜单根层自适应高度。
    pub fn menu_height(&self) -> f32 {
        panel_height(&self.items)
    }

    /// 重置悬停/展开路径（关闭全部级联、清除高亮）。
    pub fn reset_hover(&self) {
        if let Ok(mut g) = self.hover_path.lock() {
            g.clear();
        }
    }

    fn hover_snapshot(&self) -> Vec<i32> {
        self.hover_path.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// 点/光标是否落在某个已展开面板内。
    pub fn menu_contains_point(&self, mx: f32, my: f32, win_w: f32, win_h: f32) -> bool {
        let cur = self.hover_snapshot();
        let mut hit = false;
        walk_menus(&self.items, self.x, self.y, self.width, &cur, win_w, win_h, |_it, pl, _h| {
            if pl.contains(mx, my) {
                hit = true;
            }
        });
        hit
    }

    /// 在指定坐标弹出菜单：定位到 (x,y)、按根层自适应高度、重置悬停。
    /// 超出窗口右下角时自动向左/上翻转（best-effort，窗口尺寸由调用方传入）。
    pub fn show_menu_at(&mut self, x: f32, y: f32, win_w: f32, win_h: f32) {
        let h = self.menu_height().max(self.height);
        self.height = h;
        let mut nx = x;
        let mut ny = y;
        if win_w > 0.0 && nx + self.width > win_w {
            nx = (win_w - self.width - 4.0).max(4.0);
        }
        if win_h > 0.0 && ny + h > win_h {
            ny = (win_h - h - 4.0).max(4.0);
        }
        self.x = nx;
        self.y = ny;
        self.reset_hover();
        self.is_visible = true;
    }

    /// 依据光标更新悬停/展开路径；返回路径是否变化（供调用方重注册 Overlay 以刷新 bounds）。
    pub fn update_menu_hover(&self, mx: f32, my: f32, win_w: f32, win_h: f32) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let cur = self.hover_snapshot();
        // 收集当前各层面板矩形
        let mut rects: Vec<MenuPanelRect> = Vec::new();
        walk_menus(&self.items, self.x, self.y, self.width, &cur, win_w, win_h, |_it, pl, _h| {
            rects.push(pl);
        });
        // 最深（右侧）优先命中：光标在子面板时其父面板矩形并不包含它
        let mut di: Option<usize> = None;
        for i in (0..rects.len()).rev() {
            if rects[i].contains(mx, my) {
                di = Some(i);
                break;
            }
        }
        let new_path = match di {
            None => Vec::new(),
            Some(di) => {
                let items = items_at(&self.items, &cur, di);
                let idx = row_index_within(items, my - rects[di].y);
                let mut np: Vec<i32> = cur[..di.min(cur.len())].to_vec();
                np.push(idx);
                np
            }
        };
        let mut g = match self.hover_path.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        if *g != new_path {
            *g = new_path;
            true
        } else {
            false
        }
    }

    /// 处理菜单点击，返回点击动作（叶子选中 / 分支保持 / 外部关闭）。
    pub fn menu_click(&self, mx: f32, my: f32, win_w: f32, win_h: f32) -> MenuClickAction {
        let cur = self.hover_snapshot();
        let mut rects: Vec<MenuPanelRect> = Vec::new();
        walk_menus(&self.items, self.x, self.y, self.width, &cur, win_w, win_h, |_it, pl, _h| {
            rects.push(pl);
        });
        let mut di: Option<usize> = None;
        for i in (0..rects.len()).rev() {
            if rects[i].contains(mx, my) {
                di = Some(i);
                break;
            }
        }
        let di = match di {
            Some(d) => d,
            None => return MenuClickAction::Close,
        };
        let items = items_at(&self.items, &cur, di);
        let idx = row_index_within(items, my - rects[di].y) as usize;
        let node = match items.get(idx) {
            Some(n) => n,
            None => return MenuClickAction::Branch, // 面板留白：保持
        };
        if node.separator || node.is_branch() || !node.enabled {
            return MenuClickAction::Branch;
        }
        // 叶子选中：item_index 取根层序号（兼容既有回调），根层以下取根首索引
        let root_index = if di == 0 { idx as i32 } else { cur.first().copied().unwrap_or(-1) };
        MenuClickAction::Select {
            label: node.label.clone(),
            index: root_index,
            // 逐项回调名：取该项显式声明的 `command`（DSL 逐项 `@select` 烘到这里）。
            // 没有则派发处不设 child_handler，回落到菜单级 `@select` 路由。
            command: node.command.clone(),
        }
    }

    pub fn show(&mut self) {
        self.is_visible = true;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.reset_hover();
    }

    /// 创建 Overlay 条目。`win_w`/`win_h` 用于级联子面板的翻转夹取与 bounds 并集计算。
    pub fn create_overlay_entry(&self, source_id: u64, win_w: f32, win_h: f32) -> OverlayEntry {
        let x = self.x;
        let y = self.y;
        let width = self.width;
        let bounds = compute_bounds(&self.items, x, y, width, &self.hover_snapshot(), win_w, win_h);

        // render 闭包：持有根菜单与 hover_path 的实时句柄
        let render_root = self.items.clone();
        let hover_render = Arc::clone(&self.hover_path);
        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn Render| {
            let theme = crate::theme::get_theme();
            // 逐层绘制（根 + 展开的级联子面板）。
            let path = hover_render.lock().map(|g| g.clone()).unwrap_or_default();
            walk_menus(&render_root, x, y, width, &path, win_w, win_h, |items, pl, hov| {
                // 面板背景
                let bg = Rectangle::new(pl.x as i32, pl.y as i32, pl.w as i32, pl.h as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bg,
                    DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.surface_color))))));
                // 边框（四边 1px）
                let bc = theme.border_color;
                let bw = 1.0_f32;
                let edges = [
                    Rectangle::new(pl.x as i32, pl.y as i32, pl.w as i32, bw as i32),
                    Rectangle::new(pl.x as i32, (pl.y + pl.h - bw) as i32, pl.w as i32, bw as i32),
                    Rectangle::new(pl.x as i32, pl.y as i32, bw as i32, pl.h as i32),
                    Rectangle::new((pl.x + pl.w - bw) as i32, pl.y as i32, bw as i32, pl.h as i32),
                ];
                for e in edges {
                    render.draw_shape(Shape::Rectangle(ShapeAttr(e,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bc))))));
                }
                // 逐行：图标列 / 标签 / 快捷键提示（右对齐）/ 子菜单箭头 / 禁用置灰
                let has_icon = items.iter().any(|it| it.icon.is_some());
                let label_x = pl.x + if has_icon { 34.0 } else { 14.0 };
                let mut iy = pl.y;
                for (i, item) in items.iter().enumerate() {
                    if item.separator {
                        let line_y = iy + MENU_SEP_H / 2.0;
                        let lr = Rectangle::new(
                            (pl.x + 8.0) as i32,
                            line_y as i32,
                            (pl.w - 16.0).max(0.0) as i32,
                            1,
                        );
                        render.draw_shape(Shape::Rectangle(ShapeAttr(lr,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.border_color))))));
                        iy += MENU_SEP_H;
                        continue;
                    }
                    // 单项样式：有效字号/字体族/字重/文本色（可被 item 覆盖，否则跟随主题）
                    let fsize = item.eff_font_size();
                    let mut item_font = Font::new(item.eff_font_family(), fsize);
                    item_font.weight = item.eff_weight();
                    let text_color = item.color.unwrap_or(if item.enabled { theme.on_surface_color } else { theme.input_fg_disabled });
                    // 行底色（常态背景，绘制于悬停高亮之下）
                    if let Some(bg_style) = item.background_color.clone() {
                        let bgr = Rectangle::new(pl.x as i32, iy as i32, pl.w as i32, MENU_ITEM_H as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(bgr,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(bg_style)))));
                    }
                    let ty = iy + (MENU_ITEM_H - fsize) / 2.0;
                    if hov == i as i32 && item.enabled {
                        let hr = Rectangle::new(pl.x as i32, iy as i32, pl.w as i32, MENU_ITEM_H as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(hr,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(theme.select_option_bg_hover))))));
                    }
                    // 图标（本面板存在图标列时对齐绘制）：资源路径走 SVG/位图管线，其余按字形绘制。
                    if has_icon
                        && let Some(ic) = &item.icon {
                            let path = ic.trim();
                            let lower = path.to_ascii_lowercase();
                            let is_image_icon = [".svg", ".png", ".jpg", ".jpeg", ".webp"]
                                .iter().any(|ext| lower.ends_with(ext));
                            if is_image_icon
                                && let Some(img) = crate::common::asset_image::load_rgba(path)
                                && img.width > 0 && img.height > 0 {
                                    let box_size = 16.0_f32;
                                    let scale = (box_size / img.width as f32).min(box_size / img.height as f32);
                                    let (dw, dh) = (img.width as f32 * scale, img.height as f32 * scale);
                                    let data = ImageData::new(
                                        img.data, img.width, img.height,
                                        pl.x + 8.0, iy + (MENU_ITEM_H - dh) / 2.0, dw, dh,
                                    );
                                    render.draw_shape(Shape::Image(data));
                                } else if !is_image_icon {
                                    let it = Text::new((pl.x + 12.0) as i32, ty as i32, ic.clone())
                                        .with_font(item_font.clone());
                                    render.draw_shape(Shape::Text(ShapeAttr(it,
                                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                                }
                        }
                    // 标签
                    let t = Text::new(label_x as i32, ty as i32, item.label.clone())
                        .with_font(item_font.clone());
                    render.draw_shape(Shape::Text(ShapeAttr(t,
                        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                    // 快捷键提示（右对齐，次要色；有箭头时让位于箭头左侧）
                    if let Some(sc) = &item.shortcut {
                        let fs = 12.0;
                        let sw = render.get_text_width(sc, fs);
                        let right_edge = pl.x + pl.w - if item.is_branch() { 28.0 } else { 14.0 };
                        let st = Text::new((right_edge - sw) as i32, (iy + (MENU_ITEM_H - fs) / 2.0) as i32, sc.clone())
                            .with_font(Font::new(item.eff_font_family(), fs));
                        let sc_color = if item.enabled { theme.input_placeholder_color } else { theme.input_fg_disabled };
                        render.draw_shape(Shape::Text(ShapeAttr(st,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(sc_color))))));
                    }
                    // 子菜单分支：右侧绘制箭头指示
                    if item.is_branch() {
                        let arrow = Text::new(
                            (pl.x + pl.w - 18.0) as i32,
                            (iy + (MENU_ITEM_H - fsize) / 2.0) as i32,
                            "›".to_string(),
                        ).with_font(Font::new(item.eff_font_family(), (fsize + 1.0).max(14.0)));
                        render.draw_shape(Shape::Text(ShapeAttr(arrow,
                            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color))))));
                    }
                    iy += MENU_ITEM_H;
                }
            });
        });

        // click 闭包：命中判定覆盖所有已展开面板
        let click_root = self.items.clone();
        let hover_click = Arc::clone(&self.hover_path);
        let click_fn: OverlayClickFn = Box::new(move |mx: f32, my: f32| -> bool {
            let path = hover_click.lock().map(|g| g.clone()).unwrap_or_default();
            let mut hit = false;
            walk_menus(&click_root, x, y, width, &path, win_w, win_h, |_it, pl, _h| {
                if pl.contains(mx, my) {
                    hit = true;
                }
            });
            hit
        });

        OverlayEntry {
            source_id,
            render_fn,
            click_fn,
            bounds,
        }
    }
}

impl Widget for ContextMenu {
    fn render(&self, _render: &mut dyn Render) {
        // 上下文菜单主体不渲染，全部通过 Overlay 层渲染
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
        None
    }

    // ===== 浮层宿主统一钩子 =====
    //
    // 上下文菜单的 x/y 由 show_menu_at 按点击坐标 + 窗口钳制算出后登记，重建回注原样还原。

    fn overlay_host_state(&self) -> Option<crate::component::widget::widget_trait::OverlayHostState> {
        Some(crate::component::widget::widget_trait::OverlayHostState {
            kind: "ContextMenu",
            is_visible: self.is_visible,
            x: self.x,
            y: self.y,
            dragged: false,
        })
    }

    fn apply_overlay_host_state(&mut self, state: &crate::component::widget::widget_trait::OverlayHostState) {
        self.x = state.x;
        self.y = state.y;
        self.is_visible = state.is_visible;
    }

    fn show_host_create_overlay(&mut self, id: u64, win_w: f32, win_h: f32) -> Option<OverlayEntry> {
        self.show();
        Some(self.create_overlay_entry(id, win_w, win_h))
    }

    fn hide_host(&mut self) -> bool {
        self.hide();
        true
    }

    fn runtime_state_snapshot(
        &self,
        bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // `visible` 已声明 `{{}}` 绑定的不认领（同款判据，详见 dialog.rs 同名覆写）
        if bound_attrs.iter().any(|a| a == "visible") {
            return None;
        }
        self.overlay_host_state()
            .map(|s| Box::new(s) as crate::component::widget::widget_trait::RuntimeState)
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        if let Some(h) = state.downcast_ref::<crate::component::widget::widget_trait::OverlayHostState>() {
            self.apply_overlay_host_state(h);
        }
    }
}

#[cfg(test)]
mod item_select_tests {
    use super::*;

    fn menu_with(items: Vec<ContextMenuItem>) -> ContextMenu {
        let mut m = ContextMenu::new(0.0, 0.0, 160.0, MENU_ITEM_H * items.len() as f32);
        m.set_items(items);
        m.show();
        m
    }

    #[test]
    fn leaf_command_is_carried_in_select_action() {
        // 逐项 @select 烘进 command：命中叶子时应随 Select 动作带出，供 child_handler 直投。
        let m = menu_with(vec![
            ContextMenuItem::leaf("复制").with_command("on_copy"),
            ContextMenuItem::leaf("粘贴").with_command("on_paste"),
        ]);
        match m.menu_click(10.0, MENU_ITEM_H + 4.0, 800.0, 600.0) {
            MenuClickAction::Select { label, index, command } => {
                assert_eq!(label, "粘贴");
                assert_eq!(index, 1);
                assert_eq!(command.as_deref(), Some("on_paste"));
            }
            other => panic!("应命中叶子项，实得 {other:?}"),
        }
    }

    #[test]
    fn leaf_without_command_falls_back_to_menu_level() {
        // 未声明逐项 @select：command=None，派发处不设 child_handler → 回落菜单级路由。
        let m = menu_with(vec![ContextMenuItem::leaf("仅菜单级")]);
        match m.menu_click(10.0, 4.0, 800.0, 600.0) {
            MenuClickAction::Select { command, .. } => assert!(command.is_none()),
            other => panic!("应命中叶子项，实得 {other:?}"),
        }
    }

    #[test]
    fn branch_click_does_not_select_even_with_command() {
        // 分支项即使带了 command 也不派发（保持展开），command 只在叶子命中时带出。
        let m = menu_with(vec![ContextMenuItem::branch(
            "更多",
            vec![ContextMenuItem::leaf("子项").with_command("on_child")],
        )]);
        match m.menu_click(10.0, 4.0, 800.0, 600.0) {
            MenuClickAction::Branch => {}
            other => panic!("分支项点击应保持展开，实得 {other:?}"),
        }
    }
}
