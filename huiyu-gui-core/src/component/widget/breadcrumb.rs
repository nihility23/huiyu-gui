//! 面包屑导航模块
//! 提供面包屑导航组件，用于显示当前页面在层级结构中的位置，支持点击导航

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 面包屑导航项结构体
/// 表示导航路径中的一个节点，包含显示文本和可选的链接地址
pub struct BreadcrumbItem {
    /// 导航项的显示标签文本
    pub label: String,
    /// 导航项关联的链接地址（可选）
    pub href: Option<String>,
}

/// 面包屑导航项的实现方法
impl BreadcrumbItem {
    /// 创建一个新的面包屑导航项
    pub fn new(label: &str, href: Option<&str>) -> Self {
        Self {
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
        }
    }
}

/// 面包屑导航组件结构体
/// 用于展示层级导航路径，帮助用户了解当前位置并提供快速导航
pub struct Breadcrumb {
    /// 组件的x坐标位置
    pub x: f32,
    /// 组件的y坐标位置
    pub y: f32,
    /// 组件宽度
    pub widget_width: f32,
    /// 组件高度
    pub widget_height: f32,
    /// 导航项列表
    items: Vec<BreadcrumbItem>,
    /// 导航项之间的分隔符（默认为"›"）
    separator: String,
}

/// 面包屑导航的核心功能实现
impl Breadcrumb {
    /// 创建一个新的面包屑导航实例
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x, y,
            widget_width: 400.0,
            widget_height: 30.0,
            items: Vec::new(),
            separator: "›".to_string(),
        }
    }

    /// 添加一个导航项到面包屑末尾
    pub fn add_item(&mut self, label: &str, href: Option<&str>) {
        self.items.push(BreadcrumbItem {
            label: label.to_string(),
            href: href.map(|s| s.to_string()),
        });
    }

    /// 批量添加多个导航项（仅包含标签，无链接）
    pub fn add_items(&mut self, items: Vec<&str>) {
        for (_i, label) in items.iter().enumerate() {
            self.add_item(label, None);
        }
    }

    /// 设置导航项之间的分隔符
    pub fn set_separator(&mut self, separator: &str) {
        self.separator = separator.to_string();
    }

    /// 处理鼠标点击事件，返回被点击的导航项索引（如果有的话）
    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        let mut x_offset = self.x;
        for (i, item) in self.items.iter().enumerate() {
            let item_width = (item.label.len() as f32) * 8.0;
            if mx >= x_offset && mx <= x_offset + item_width && my >= self.y && my <= self.y + 20.0 {
                return Some(i);
            }
            x_offset += item_width + 10.0;

            if i < self.items.len() - 1 {
                let sep_width = 10.0;
                x_offset += sep_width;
            }
        }
        None
    }

    pub fn get_items(&self) -> &[BreadcrumbItem] {
        &self.items
    }

    pub fn get_item_count(&self) -> usize {
        self.items.len()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }
}

impl Breadcrumb {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        let mut x_offset = self.x;

        for (i, item) in self.items.iter().enumerate() {
            let is_last = i == self.items.len() - 1;
            let text_color = if is_last {
                Color::rgb(220, 220, 220)
            } else {
                Color::rgb(100, 150, 250)
            };

            // text.y 为行框顶部：垂直居中用 (widget_height - font_size)/2
            let text_y = (self.y + (self.widget_height - 14.0) / 2.0) as i32;
            let text = Text::new(x_offset as i32, text_y, item.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            x_offset += render.get_text_width(&item.label, 14.0) + 5.0;

            if !is_last {
                let sep_text = Text::new(x_offset as i32, text_y, self.separator.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let sep_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 150))));
                render.draw_shape(Shape::Text(ShapeAttr(sep_text, sep_draw_attr)));
                x_offset += render.get_text_width(&self.separator, 14.0) + 5.0;
            }
        }
    }
}

impl Widget for Breadcrumb {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        Breadcrumb::render(self, render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.widget_width = width;
        self.widget_height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.widget_width, self.widget_height)
    }

    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
