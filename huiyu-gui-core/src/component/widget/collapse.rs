//! 折叠面板控件模块
//! 提供可折叠/展开的面板列表组件，类似手风琴效果

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 折叠面板项
#[derive(Clone)]
pub struct CollapseItem {
    /// 面板标题
    pub title: String,
    /// 面板内容文本
    pub content: String,
    /// 是否展开
    pub is_expanded: bool,
    /// 是否禁用（禁用后不可折叠/展开）
    pub disabled: bool,
}

impl CollapseItem {
    pub fn new(title: &str, content: &str) -> Self {
        Self {
            title: title.to_string(),
            content: content.to_string(),
            is_expanded: false,
            disabled: false,
        }
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.is_expanded = expanded;
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// 折叠模式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CollapseMode {
    /// 可同时展开多个面板
    Multiple,
    /// 手风琴模式，同时只能展开一个面板
    Accordion,
}

impl CollapseMode {
    /// 解析 DSL / `{{}}` 绑定的模式字符串：`accordion`（含别名 `single`）→ 手风琴，
    /// 其余（含 `multiple`）→ 多开。缺省与旧行为一致，落在多开模式。
    pub fn from_str(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "accordion" | "single" => CollapseMode::Accordion,
            _ => CollapseMode::Multiple,
        }
    }
}

/// 折叠面板控件结构体
/// 提供可折叠/展开的面板列表，支持手风琴模式
pub struct Collapse {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 面板项列表
    pub items: Vec<CollapseItem>,
    /// 折叠模式
    pub mode: CollapseMode,
    /// 面板头部高度
    pub header_height: f32,
    /// 面板内容行高
    pub content_line_height: f32,
    /// 面板内容内边距
    pub content_padding: f32,
    /// 头部背景颜色
    pub header_bg_color: Color,
    /// 头部悬停背景颜色
    pub header_hover_bg_color: Color,
    /// 头部禁用背景颜色
    pub header_disabled_bg_color: Color,
    /// 头部文字颜色
    pub header_text_color: Color,
    /// 头部悬停文字颜色
    pub header_hover_text_color: Color,
    /// 头部禁用文字颜色
    pub header_disabled_text_color: Color,
    /// 内容区域背景颜色
    pub content_bg_color: Color,
    /// 内容区域文字颜色
    pub content_text_color: Color,
    /// 分割线颜色
    pub border_color: Color,
    /// 展开箭头颜色
    pub arrow_color: Color,
    /// 悬停的面板索引
    pub hovered_header: Option<usize>,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 整体底色（面板以外区域的填充色）
    pub bg_color: Color,
}

impl Collapse {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            items: Vec::new(),
            mode: CollapseMode::Multiple,
            header_height: 40.0,
            content_line_height: 22.0,
            content_padding: 16.0,
            header_bg_color: Color::rgb(55, 55, 65),
            header_hover_bg_color: Color::rgb(65, 65, 78),
            header_disabled_bg_color: Color::rgb(45, 45, 52),
            header_text_color: Color::rgb(220, 220, 230),
            header_hover_text_color: Color::rgb(240, 240, 250),
            header_disabled_text_color: Color::rgb(100, 100, 110),
            content_bg_color: Color::rgb(42, 42, 50),
            content_text_color: Color::rgb(180, 180, 195),
            border_color: Color::rgb(70, 70, 82),
            arrow_color: Color::rgb(160, 160, 175),
            hovered_header: None,
            border_radius: 0.0,
            bg_color: Color::rgb(38, 38, 46),
        }
    }

    /// 添加面板项
    pub fn add_item(&mut self, title: &str, content: &str) {
        self.items.push(CollapseItem::new(title, content));
    }

    /// 添加面板项（带展开状态）
    pub fn add_item_with_expanded(&mut self, title: &str, content: &str, expanded: bool) {
        self.items.push(CollapseItem::new(title, content).with_expanded(expanded));
    }

    /// 设置展开模式。切入手风琴时立即收敛为「最多一个展开」：
    /// 保留声明顺序上的第一个已展开面板，其余收起（多开模式的既有状态不会带进手风琴）。
    pub fn set_mode(&mut self, mode: CollapseMode) {
        self.mode = mode;
        if mode == CollapseMode::Accordion {
            let mut kept = false;
            for item in &mut self.items {
                if !item.is_expanded {
                    continue;
                }
                if kept {
                    item.is_expanded = false;
                } else {
                    kept = true;
                }
            }
        }
    }

    /// 面板头高度（`header-height`）：非正值钳到 1，避免整块压成负高。
    pub fn set_header_height(&mut self, height: f32) {
        self.header_height = height.max(1.0);
    }

    /// 内容行高（`content-line-height`）：同时参与 `content_height` 与布局侧高度测算。
    pub fn set_content_line_height(&mut self, height: f32) {
        self.content_line_height = height.max(1.0);
    }

    /// 内容内边距（`content-padding`）：展开面板的上下留白，负值钳到 0。
    pub fn set_content_padding(&mut self, padding: f32) {
        self.content_padding = padding.max(0.0);
    }

    /// 切换指定面板的展开/折叠状态
    pub fn toggle(&mut self, index: usize) {
        if index >= self.items.len() || self.items[index].disabled {
            return;
        }

        if self.mode == CollapseMode::Accordion {
            // 手风琴模式：先折叠所有面板，再展开当前面板
            let should_expand = !self.items[index].is_expanded;
            for item in &mut self.items {
                item.is_expanded = false;
            }
            self.items[index].is_expanded = should_expand;
        } else {
            self.items[index].is_expanded = !self.items[index].is_expanded;
        }
    }

    /// 展开指定面板
    pub fn expand(&mut self, index: usize) {
        if index >= self.items.len() || self.items[index].disabled {
            return;
        }
        if self.mode == CollapseMode::Accordion {
            for item in &mut self.items {
                item.is_expanded = false;
            }
        }
        self.items[index].is_expanded = true;
    }

    /// 折叠指定面板
    pub fn collapse(&mut self, index: usize) {
        if index < self.items.len() {
            self.items[index].is_expanded = false;
        }
    }

    /// 展开所有面板
    pub fn expand_all(&mut self) {
        if self.mode == CollapseMode::Accordion {
            // 手风琴模式下只展开第一个非禁用面板
            if let Some(idx) = self.items.iter().position(|i| !i.disabled) {
                self.expand(idx);
            }
        } else {
            for item in &mut self.items {
                if !item.disabled {
                    item.is_expanded = true;
                }
            }
        }
    }

    /// 折叠所有面板
    pub fn collapse_all(&mut self) {
        for item in &mut self.items {
            item.is_expanded = false;
        }
    }

    /// 计算指定面板内容区域的高度
    fn content_height(&self, item: &CollapseItem) -> f32 {
        if !item.is_expanded {
            return 0.0;
        }
        // 根据内容文本行数计算高度
        let line_count = self.content_line_count(&item.content);
        let text_height = line_count as f32 * self.content_line_height;
        text_height + self.content_padding * 2.0
    }

    /// 估算文本行数
    fn content_line_count(&self, text: &str) -> usize {
        let lines = text.lines().count();
        if lines == 0 { 1 } else { lines }
    }

    /// 计算所有面板的总高度
    pub fn total_height(&self) -> f32 {
        let mut total = 0.0;
        for item in &self.items {
            total += self.header_height;
            total += self.content_height(item);
        }
        total
    }

    /// 检测点击位置对应的面板索引
    /// 返回 Some(index) 表示点击了第 index 个面板的头部
    pub fn hit_test_header(&self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y {
            return None;
        }

        let mut current_y = self.y;
        for (i, item) in self.items.iter().enumerate() {
            let header_top = current_y;
            let header_bottom = current_y + self.header_height;

            if my >= header_top && my < header_bottom {
                return Some(i);
            }

            current_y = header_bottom + self.content_height(item);
        }

        None
    }

    /// 处理鼠标点击，切换面板展开/折叠
    /// 返回被切换的面板索引
    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        let index = self.hit_test_header(mx, my)?;
        self.toggle(index);
        Some(index)
    }

    /// 处理鼠标移动，更新悬停状态
    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.hovered_header = self.hit_test_header(mx, my);
    }
}

impl Collapse {
    pub fn render(&self, render: &mut dyn Render) {
        if self.items.is_empty() {
            return;
        }

        // 整体背景
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let mut current_y = self.y;

        for (i, item) in self.items.iter().enumerate() {
            let is_hovered = self.hovered_header == Some(i);

            // ===== 渲染面板头部 =====
            let header_bg = if item.disabled {
                self.header_disabled_bg_color
            } else if is_hovered {
                self.header_hover_bg_color
            } else {
                self.header_bg_color
            };

            let header_rect = Rectangle::new(
                self.x as i32,
                current_y as i32,
                self.width as i32,
                self.header_height as i32,
            );
            let header_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(header_bg)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(header_rect, header_draw_attr)));

            // 渲染展开/折叠箭头
            let arrow_text = if item.is_expanded { "v" } else { ">" };
            let arrow_color = if item.disabled {
                self.header_disabled_text_color
            } else {
                self.arrow_color
            };
            let arrow_font_size = 12.0;
            let arrow_shape = Text::new(
                (self.x + 12.0) as i32,
                (current_y + (self.header_height - arrow_font_size) / 2.0) as i32,
                arrow_text.to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), arrow_font_size));
            let arrow_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(arrow_color)));
            render.draw_shape(Shape::Text(ShapeAttr(arrow_shape, arrow_draw_attr)));

            // 渲染标题文字
            let title_color = if item.disabled {
                self.header_disabled_text_color
            } else if is_hovered {
                self.header_hover_text_color
            } else {
                self.header_text_color
            };
            let title_font_size = 14.0;
            let title_shape = Text::new(
                (self.x + 32.0) as i32,
                (current_y + (self.header_height - title_font_size) / 2.0) as i32,
                item.title.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), title_font_size));
            let title_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color)));
            render.draw_shape(Shape::Text(ShapeAttr(title_shape, title_draw_attr)));

            // 头部分割线
            let line_rect = Rectangle::new(
                self.x as i32,
                (current_y + self.header_height - 1.0) as i32,
                self.width as i32,
                1,
            );
            let line_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.border_color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(line_rect, line_draw_attr.clone())));

            current_y += self.header_height;

            // ===== 渲染面板内容 =====
            if item.is_expanded {
                let content_h = self.content_height(item);

                // 内容区域背景
                let content_rect = Rectangle::new(
                    self.x as i32,
                    current_y as i32,
                    self.width as i32,
                    content_h as i32,
                );
                let content_draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.content_bg_color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(content_rect, content_draw_attr)));

                // 内容文字
                let text_x = self.x + self.content_padding;
                let mut text_y = current_y + self.content_padding;

                for line in item.content.lines() {
                    let line_shape = Text::new(
                        text_x as i32,
                        text_y as i32,
                        line.to_string(),
                    ).with_font(Font::new("Microsoft YaHei".to_string(), 13.0));
                    let text_draw_attr = DrawAttr::new()
                        .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.content_text_color)));
                    render.draw_shape(Shape::Text(ShapeAttr(line_shape, text_draw_attr)));
                    text_y += self.content_line_height;
                }

                // 内容底部分割线
                let bottom_line = Rectangle::new(
                    self.x as i32,
                    (current_y + content_h - 1.0) as i32,
                    self.width as i32,
                    1,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, line_draw_attr)));

                current_y += content_h;
            }
        }

        // 外边框
        let border_draw_attr = DrawAttr::new()
            .stroke_attr(huiyu_gui_graphics::attr::StrokeAttr::new()
                .line_width(1)
                .color_style(ColorStyle::Color(self.border_color)));
        let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, border_draw_attr)));
    }
}

/// M41·R1：Collapse 的运行期态快照载荷。
///
/// `items` 是 `Vec<CollapseItem>`，绑定宏的类型白名单不认（`Collapse` 连 `BindableWidget`
/// 都没 derive）⇒ 展开态**没有任何 `{{}}` 通道**，不搬则点开展开后一次 resize 就全部收起。
pub struct CollapseRuntimeState {
    /// 逐项展开态（下标与 DSL 声明顺序对齐）
    pub expanded: Vec<bool>,
}

impl Widget for Collapse {
    fn runtime_state_snapshot(
        &self,
        _bound_attrs: &[String],
    ) -> Option<crate::component::widget::widget_trait::RuntimeState> {
        // 全收起 = DSL 初值本身，无需搬运。
        if self.items.iter().all(|i| !i.is_expanded) {
            return None;
        }
        Some(Box::new(CollapseRuntimeState {
            expanded: self.items.iter().map(|i| i.is_expanded).collect(),
        }))
    }

    fn restore_runtime_state(&mut self, state: crate::component::widget::widget_trait::RuntimeState) {
        let Ok(st) = state.downcast::<CollapseRuntimeState>() else { return };
        // 取交集：面板数变了只搬到哪里算哪里。手风琴模式额外保证「最多一项展开」，
        // 否则旧快照（旧模式为多开时留下的）会把整组同时拉开，与 `set_mode` 的收敛口径不一致。
        for (i, item) in self.items.iter_mut().enumerate() {
            item.is_expanded = st.expanded.get(i).copied().unwrap_or(false);
        }
        if self.mode == CollapseMode::Accordion {
            let mut kept = false;
            for item in &mut self.items {
                if item.is_expanded && kept {
                    item.is_expanded = false;
                } else if item.is_expanded {
                    kept = true;
                }
            }
        }
    }
    fn render(&self, render: &mut dyn Render) {
        Collapse::render(self, render);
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

    /// 声明为可点击组件：注册表基座点击路径以 `as_clickable().is_some()` 作为门禁，
    /// 未实现 Clickable 时 Collapse 的标题点击分支（handle_click → toggle + 派发事件）
    /// 永远不会被执行。返回 Some(self) 方能解锁展开/收起及 @click/@change 回调。
    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    /// 运行时属性回填（DSL `{{}}` 绑定 / 设计器实时编辑）：与 create_widget 工厂臂口径一致，
    /// Collapse 无 BindableWidget 派生宏，故手写强类型分支，未识别项交公共几何兜底。
    ///
    /// 重点覆盖 `mode`：构建期写在 `.ui` 里只能决定初始模式，而「多开 / 手风琴」属于
    /// 用户偏好，需要随模型实时切换（`mode: {{collapseMode}}`），故必须走 set_attr。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "mode" => self.set_mode(CollapseMode::from_str(value)),
            "header-height" | "header_height" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_header_height(v);
                }
            }
            "content-line-height" | "content_line_height" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_content_line_height(v);
                }
            }
            "content-padding" | "content_padding" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_content_padding(v);
                }
            }
            "background-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.bg_color = c;
                }
            }
            "header-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_bg_color = c;
                }
            }
            "header-text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_text_color = c;
                }
            }
            "content-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.content_bg_color = c;
                }
            }
            "text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.content_text_color = c;
                }
            }
            "border-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.border_color = c;
                }
            }
            "arrow-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.arrow_color = c;
                }
            }
            // 悬停 / 禁用两态配色：与工厂臂同口径，绑定下发时也能整套换色。
            // 箭头在禁用态取 `header-disabled-text-color`，无需单独的禁用箭头色。
            "header-hover-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_hover_bg_color = c;
                }
            }
            "header-hover-text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_hover_text_color = c;
                }
            }
            "header-disabled-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_disabled_bg_color = c;
                }
            }
            "header-disabled-text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.header_disabled_text_color = c;
                }
            }
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }
}

/// Collapse 实现 Clickable 仅为满足 `as_clickable` 门禁所需（点击展开/收起与事件
/// 派发在注册表 handle_mouse_click 的 Collapse 分支内以 handle_click 具体处理）。
/// on_click/set_click_callback 在此不承载逻辑：面板切换依赖点击命中的具体索引，
/// DSL 的 @click/@change 回调由注册表 callback_handlers 按事件类型分发，二者皆无需在此实现。
impl crate::component::widget::widget_trait::Clickable for Collapse {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 三个等长内容面板、头高 40（默认）的样本：all-collapsed 总高 = 3 × 40 = 120。
    fn sample(mode: CollapseMode) -> Collapse {
        let mut c = Collapse::new(0.0, 0.0, 300.0, 120.0);
        c.set_mode(mode);
        c.items = vec![
            CollapseItem::new("P1", "line1"),
            CollapseItem::new("P2", "line2"),
            CollapseItem::new("P3", "line3"),
        ];
        c
    }

    fn expanded_count(c: &Collapse) -> usize {
        c.items.iter().filter(|i| i.is_expanded).count()
    }

    /// `total_height` 必须与布局侧估算（locate / ScrollView 自然高度）算出同一个值：
    /// 头高 × 项数 + 展开内容（行数 × 行高 + 上下内边距）。两者口径一旦分叉，
    /// 外边框就会落在最后一个面板头内部（末条分割线跑到框外）。
    #[test]
    fn total_height_matches_header_plus_expanded_content() {
        let mut c = sample(CollapseMode::Multiple);
        assert_eq!(c.total_height(), 120.0, "全收起 = 3 × 40");
        c.items[0].is_expanded = true;
        // 1 行内容：22 × 1 + 16 × 2 = 54
        assert_eq!(c.total_height(), 174.0);
        c.items[1].is_expanded = true;
        assert_eq!(c.total_height(), 228.0);
    }

    /// 多开模式：多个面板可同时展开。
    #[test]
    fn multiple_mode_allows_several_panels_expanded() {
        let mut c = sample(CollapseMode::Multiple);
        c.toggle(0);
        c.toggle(1);
        assert_eq!(expanded_count(&c), 2);
        c.toggle(0);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[1].is_expanded);
    }

    /// 手风琴模式：展开任一面板都会先收起其它面板；再点已展开项则整体收起（不会自动跳到别人）。
    #[test]
    fn accordion_mode_keeps_at_most_one_panel_expanded() {
        let mut c = sample(CollapseMode::Accordion);
        c.toggle(1);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[1].is_expanded);
        c.toggle(2);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[2].is_expanded, "新点击项展开，旧项收起");
        assert!(!c.items[1].is_expanded);
        c.toggle(2);
        assert_eq!(expanded_count(&c), 0, "点击已展开项 → 全部收起");
    }

    /// 从多开切到手风琴：立即收敛为最多一个展开（保留声明顺序上的第一个展开项）。
    #[test]
    fn switching_to_accordion_collapses_extra_panels() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        assert_eq!(expanded_count(&c), 3);
        c.set_attr("mode", "accordion");
        assert_eq!(c.mode, CollapseMode::Accordion);
        assert_eq!(expanded_count(&c), 1);
        assert!(c.items[0].is_expanded);
        // 切回多开：既有状态不再被强行收敛
        c.set_attr("mode", "multiple");
        c.expand_all();
        assert_eq!(expanded_count(&c), 3);
    }

    /// `mode` 由 `{{}}` 绑定运行时下发（`mode: {{collapseMode}}`），大小写/空白均容忍。
    #[test]
    fn set_attr_routes_mode_and_content_geometry() {
        let mut c = sample(CollapseMode::Multiple);
        c.set_attr("mode", " ACCORDION ");
        assert_eq!(c.mode, CollapseMode::Accordion);
        c.set_attr("mode", "single");
        assert_eq!(c.mode, CollapseMode::Accordion);
        c.set_attr("header-height", "50px");
        assert_eq!(c.header_height, 50.0);
        c.set_attr("content-line-height", "24");
        assert_eq!(c.content_line_height, 24.0);
        c.set_attr("content-padding", "8");
        assert_eq!(c.content_padding, 8.0);
        assert_eq!(c.total_height(), 3.0 * 50.0, "几何改动即时反映到总高");
        // 未识别属性回落到公共几何兜底
        c.set_attr("width", "320");
        assert_eq!(c.width, 320.0);
    }

    #[test]
    fn geometry_setters_never_collapse_to_zero() {
        let mut c = sample(CollapseMode::Multiple);
        c.set_header_height(0.0);
        assert_eq!(c.header_height, 1.0);
        c.set_content_line_height(0.0);
        assert_eq!(c.content_line_height, 1.0);
        c.set_content_padding(-8.0);
        assert_eq!(c.content_padding, 0.0);
    }

    /// 面板头命中按「头高 + 展开内容」累加，和渲染同源：全收起时三格等分。
    #[test]
    fn hit_test_header_follows_collapsed_layout() {
        let c = sample(CollapseMode::Multiple);
        assert_eq!(c.hit_test_header(100.0, 10.0), Some(0));
        assert_eq!(c.hit_test_header(100.0, 50.0), Some(1));
        assert_eq!(c.hit_test_header(100.0, 100.0), Some(2));
        assert_eq!(c.hit_test_header(100.0, 130.0), None, "超出总高不命中");
    }

    /// 11 处配色必须两条通道同口径：DSL 静态写法经 `create_widget` 工厂臂落字段，
    /// `{{}}` 绑定与设计器实时编辑走 `Widget::set_attr`。少接一处就会出现
    /// 「常态能换色、鼠标一移上去跳回内置深色常量」，浅色主题面板尤其刺眼。
    #[test]
    fn dsl_color_attrs_reach_fields_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Collapse {
            mode: accordion
            background-color: #ffffff
            header-color: #f0f0f0
            header-text-color: #303030
            header-hover-color: #00ff00
            header-hover-text-color: #0000ff
            header-disabled-color: #ff00ff
            header-disabled-text-color: #808080
            content-color: #eeeeee
            text-color: #606060
            border-color: #d0d0d0
            arrow-color: #a0a0a0
            CollapseItem { title: "T1" content: "c1" disabled: true }
        }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Collapse 应创建成功");

        {
            let guard = ptr.lock().unwrap();
            let c = guard.as_any().downcast_ref::<Collapse>().expect("应为 Collapse");
            assert_eq!(c.mode, CollapseMode::Accordion);
            assert_eq!(c.bg_color, Color::rgb(255, 255, 255));
            assert_eq!(c.header_bg_color, Color::rgb(240, 240, 240));
            assert_eq!(c.header_text_color, Color::rgb(48, 48, 48));
            assert_eq!(c.header_hover_bg_color, Color::rgb(0, 255, 0));
            assert_eq!(c.header_hover_text_color, Color::rgb(0, 0, 255));
            assert_eq!(c.header_disabled_bg_color, Color::rgb(255, 0, 255));
            assert_eq!(c.header_disabled_text_color, Color::rgb(128, 128, 128));
            assert_eq!(c.content_bg_color, Color::rgb(238, 238, 238));
            assert_eq!(c.content_text_color, Color::rgb(96, 96, 96));
            assert_eq!(c.border_color, Color::rgb(208, 208, 208));
            assert_eq!(c.arrow_color, Color::rgb(160, 160, 160));
            assert_eq!(c.items.len(), 1);
            assert!(c.items[0].disabled, "子节点 disabled 应透传");
        }

        // 运行期下发（绑定 / 实时编辑）与工厂臂同一份字段，两态色不可漏。
        let mut guard = ptr.lock().unwrap();
        guard.set_attr("header-hover-color", "#ffcc00");
        guard.set_attr("header-hover-text-color", "#112233");
        guard.set_attr("header-disabled-color", "#001122");
        guard.set_attr("header-disabled-text-color", "#334455");
        let c = guard.as_any().downcast_ref::<Collapse>().unwrap();
        assert_eq!(c.header_hover_bg_color, Color::rgb(255, 204, 0));
        assert_eq!(c.header_hover_text_color, Color::rgb(17, 34, 51));
        assert_eq!(c.header_disabled_bg_color, Color::rgb(0, 17, 34));
        assert_eq!(c.header_disabled_text_color, Color::rgb(51, 68, 85));
    }

    /// M41·R1：展开态没有任何 `{{}}` 通道（`items` 是 `Vec<CollapseItem>`，绑定宏的
    /// 类型白名单不认），整树重建必须由运行期态钩子搬运，否则点开的面板会被
    /// 任何一次属性变更（改标题、resize）全部收回。
    #[test]
    fn expanded_state_survives_snapshot_restore_roundtrip() {
        let mut c = sample(CollapseMode::Multiple);
        assert!(c.runtime_state_snapshot(&[]).is_none(), "全收起 = DSL 初值，不交载荷");
        c.toggle(0);
        c.toggle(2);
        let st = c.runtime_state_snapshot(&[]).expect("有展开项应交出载荷");
        let mut fresh = sample(CollapseMode::Multiple);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 2);
        assert!(fresh.items[0].is_expanded && fresh.items[2].is_expanded);
        assert!(!fresh.items[1].is_expanded, "未展开项不应被顺带拉开");
    }

    /// 面板数变化（热重载增删面板）时取交集钳制，多余项直接丢弃不越界。
    #[test]
    fn restore_truncates_to_new_panel_count() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        let st = c.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = sample(CollapseMode::Multiple);
        fresh.items.truncate(1);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 1, "只搬到新面板数为止");
        assert!(fresh.items[0].is_expanded);
    }

    /// 旧快照取自多开模式、重建后 DSL 改成手风琴：回注须收敛为最多一项，
    /// 否则整组面板会同时拉开，与 `set_mode` 的口径分叉。
    #[test]
    fn restore_converges_multi_payload_into_accordion() {
        let mut c = sample(CollapseMode::Multiple);
        c.expand_all();
        let st = c.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = sample(CollapseMode::Accordion);
        fresh.restore_runtime_state(st);
        assert_eq!(expanded_count(&fresh), 1);
        assert!(fresh.items[0].is_expanded, "保留声明顺序上的第一项");
    }
}

/// 像素级回归：**全部收起时必须每格等高**。
///
/// 旧实现的根因是布局侧按 36/64 估算（108）把组件高度压得比真实内容（120）矮，
/// 外边框画在 108 —— 正好横切第 3 个面板头内部，末条分割线（119）落到框外，
/// 于是「最后一格」看起来比其它格窄。
#[cfg(all(test, feature = "tiny-skia"))]
mod render_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const W: usize = 120;
    const H: usize = 160;
    /// 取右侧空白列，避开箭头（x+12）与标题（x+32 起）
    const X: usize = 110;

    fn channels(v: u32) -> (u32, u32, u32) {
        ((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff)
    }

    fn render_rows(c: &Collapse) -> Vec<u32> {
        let mut render = TinySkiaRender::new(W as u32, H as u32);
        render.set_scale_factor(1.0);
        Collapse::render(c, &mut render);
        let mut buf = vec![0u32; W * H];
        render.render_to_buffer(&mut buf);
        (0..H).map(|y| buf[y * W + X]).collect()
    }

    fn line_rows(c: &Collapse) -> Vec<usize> {
        let border = {
            let b = c.border_color;
            (b.red as u32, b.green as u32, b.blue as u32)
        };
        render_rows(c)
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                let (r, g, b) = channels(**v);
                // 半像素抗锯齿会让边框色略淡，按通道距离判定
                (r as i32 - border.0 as i32).abs() + (g as i32 - border.1 as i32).abs()
                    + (b as i32 - border.2 as i32).abs()
                    < 30
            })
            .map(|(y, _)| y)
            .collect()
    }

    #[test]
    fn collapsed_box_has_no_extra_line_inside_the_last_header() {
        let mut c = Collapse::new(0.0, 0.0, W as f32, 120.0);
        c.items = vec![
            CollapseItem::new("A", "c1"),
            CollapseItem::new("B", "c2"),
            CollapseItem::new("C", "c3"),
        ];
        assert_eq!(c.total_height(), 120.0, "三格各 40，与高度一致");

        let rows = line_rows(&c);
        // 分割线应只出现在面板边界：顶/顶部内线/第二条内线/底面
        for y in &rows {
            assert!(
                *y <= 1 || (39..=41).contains(y) || (79..=81).contains(y) || *y >= 118,
                "第 {} 行出现多余分割线（应只在面板边界），全部线行={:?}",
                y, rows
            );
        }
        // 末格内部（80..118）不得有线条——旧实现会在 108 处横切一刀
        assert!(
            !rows.iter().any(|y| (82..=117).contains(y)),
            "末格内部出现了分割线，全部线行={:?}",
            rows
        );
    }

    /// 三档头底色（常态 / 悬停 / 禁用）必须真的画到像素上：只接了 DSL 解析、
    /// 却在 render 分支里读错字段，单测中的字段断言不会报错但画面仍是内置深色。
    /// 三色刻意拉开通道距离，避开抗锯齿混色带来的判定歧义。
    #[test]
    fn dsl_colors_paint_header_rows_including_hover_and_disabled() {
        let mut c = Collapse::new(0.0, 0.0, W as f32, 120.0);
        c.header_bg_color = Color::rgb(255, 204, 0);
        c.header_hover_bg_color = Color::rgb(0, 255, 0);
        c.header_disabled_bg_color = Color::rgb(255, 0, 255);
        c.hovered_header = Some(0);
        c.items = vec![
            CollapseItem::new("H", "c"),
            CollapseItem::new("N", "c"),
            CollapseItem::new("D", "c").with_disabled(true),
        ];

        let rows = render_rows(&c);
        assert_eq!(channels(rows[20]), (0, 255, 0), "第 0 格悬停应取 hover 档");
        assert_eq!(channels(rows[60]), (255, 204, 0), "第 1 格常态应取 header-color");
        assert_eq!(channels(rows[100]), (255, 0, 255), "第 2 格禁用应取 disabled 档");
    }
}
