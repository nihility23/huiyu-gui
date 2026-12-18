//! 动物选择对话框模块
//! 提供一个用于选择动物的模态对话框组件，支持动物列表展示和选择功能

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::{Widget, OverlayEntry, OverlayRenderFn, OverlayClickFn};

/// 动物选项结构体
/// 表示对话框中可选的每一个动物选项，包含名称、图标和描述信息
pub struct AnimalOption {
    /// 动物的名称
    pub name: String,
    /// 代表该动物的图标字符
    pub icon: char,
    /// 动物的描述文本
    pub description: String,
}

/// 动物选项的实现方法
impl AnimalOption {
    /// 创建一个新的动物选项实例
    pub fn new(name: &str, icon: char, description: &str) -> Self {
        Self {
            name: name.to_string(),
            icon,
            description: description.to_string(),
        }
    }
}

/// 动物选择对话框结构体
/// 一个模态对话框，允许用户从预定义的动物列表中选择一个动物
pub struct AnimalDialog {
    /// 对话框的x坐标位置
    pub x: f32,
    /// 对话框的y坐标位置
    pub y: f32,
    /// 对话框的宽度
    pub width: f32,
    /// 对话框的高度
    pub height: f32,
    /// 对话框是否可见
    pub is_visible: bool,
    /// 是否为模态对话框（模态时会显示半透明遮罩）
    pub is_modal: bool,
    /// 对话框的标题文本
    pub title: String,
    /// 可选动物列表
    pub animals: Vec<AnimalOption>,
    /// 当前选中的动物索引（None表示未选中）
    pub selected_animal: Option<usize>,
    /// 对话框的结果（用户确认或取消后的返回值）
    pub result: Option<AnimalDialogResult>,
    /// 对话框是否获得焦点
    pub is_focused: bool,
    // §84 配色可覆写（DSL 属性；默认即原内置深色方案）
    /// 对话框面板背景色
    pub bg_color: Color,
    /// 边框色
    pub border_color: Color,
    /// 标题文字色
    pub title_color: Color,
    /// 选项文字色
    pub item_color: Color,
    /// 强调主色（选中高亮 / 确认按钮）
    pub accent_color: Color,
}

/// 动物对话框结果枚举
/// 表示用户操作对话框后返回的结果类型
pub enum AnimalDialogResult {
    /// 用户确认选择，包含选中动物的索引
    Ok(usize),
    /// 用户取消选择
    Cancel,
}

/// 动物对话框的核心功能实现
impl AnimalDialog {
    /// 创建一个新的动物选择对话框实例
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            title: "Select Animal".to_string(),
            animals: Vec::new(),
            selected_animal: None,
            result: None,
            is_focused: false,
            bg_color: Color::rgb(50, 50, 55),
            border_color: Color::rgb(80, 80, 90),
            title_color: Color::rgb(220, 220, 220),
            item_color: Color::rgb(200, 200, 200),
            accent_color: Color::rgb(100, 150, 250),
        }
    }

    /// 设置对话框的标题（链式调用）
    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    /// 向对话框添加一个可选择的动物选项
    pub fn add_animal(&mut self, name: &str, icon: char, description: &str) {
        self.animals.push(AnimalOption::new(name, icon, description));
    }

    /// 显示对话框并重置选择状态
    pub fn show(&mut self) {
        self.is_visible = true;
        self.selected_animal = None;
        self.result = None;
    }

    /// 隐藏对话框
    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    /// 选择指定索引的动物
    pub fn select_animal(&mut self, index: usize) {
        if index < self.animals.len() {
            self.selected_animal = Some(index);
        }
    }

    /// 确认当前选择并关闭对话框
    pub fn confirm(&mut self) {
        if let Some(selected) = self.selected_animal {
            self.result = Some(AnimalDialogResult::Ok(selected));
            self.hide();
        }
    }

    /// 取消选择并关闭对话框
    pub fn cancel(&mut self) {
        self.result = Some(AnimalDialogResult::Cancel);
        self.hide();
    }
}

/// 动物对话框的渲染实现
impl AnimalDialog {
    /// 渲染对话框到指定的渲染器上
    /// 包括背景遮罩、对话框主体、标题栏、动物列表项以及操作按钮
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        if !self.is_visible {
            return;
        }

        if self.is_modal {
            let mask_rect = Rectangle::new(0, 0, 800, 600);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, draw_attr)));
        }

        let dialog_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, draw_attr)));

        let border_width = 2.0;
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));

        let title_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 30);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(crate::theme::get_theme().dialog_title_bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, draw_attr)));

        let title_text = Text::new((self.x + 10.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_draw_attr)));

        let item_height = 40.0;
        for (i, animal) in self.animals.iter().enumerate() {
            let item_y = self.y + 40.0 + (i as f32) * item_height;
            let is_selected = self.selected_animal == Some(i);

            if is_selected {
                let item_rect = Rectangle::new((self.x + 10.0) as i32, item_y as i32, (self.width - 20.0) as i32, (item_height - 5.0) as i32);
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(100, 150, 250, 80))));
                render.draw_shape(Shape::Rectangle(ShapeAttr(item_rect, draw_attr)));
            }

            let icon_text = Text::new((self.x + 20.0) as i32, (item_y + 25.0) as i32, animal.icon.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), 20.0));
            let icon_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

            let name_text = Text::new((self.x + 50.0) as i32, (item_y + 18.0) as i32, animal.name.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let name_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(name_text, name_draw_attr)));

            let desc_text = Text::new((self.x + 50.0) as i32, (item_y + 32.0) as i32, animal.description.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let desc_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgb(150, 150, 150)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Text(ShapeAttr(desc_text, desc_draw_attr)));
        }

        let btn_width = 80.0;
        let btn_height = 30.0;
        let btn_y = self.y + self.height - 50.0;

        let cancel_x = self.x + self.width - 180.0;
        let cancel_rect = Rectangle::new(cancel_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(cancel_rect, draw_attr)));

        let cancel_text = Text::new((cancel_x + 15.0) as i32, (btn_y + 20.0) as i32, "Cancel".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let cancel_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(cancel_text, cancel_draw_attr)));

        let ok_x = self.x + self.width - 90.0;
        let ok_rect = Rectangle::new(ok_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(100, 150, 250))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(ok_rect, draw_attr)));

        let ok_text = Text::new((ok_x + 28.0) as i32, (btn_y + 20.0) as i32, "OK".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let ok_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(255, 255, 255)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(ok_text, ok_draw_attr)));
    }
}

impl AnimalDialog {
    /// 创建 Overlay 条目
    pub fn create_overlay_entry(&self, source_id: u64, window_width: f32, window_height: f32) -> OverlayEntry {
        let bounds = (0.0, 0.0, window_width, window_height);
        let width = self.width; let height = self.height;
        // 面板坐标取布局层算定的自有位：缺省由 locate 居中，显式 x/y 或 position 可覆盖。
        let x = self.x; let y = self.y;
        let title = self.title.clone();
        // §84 配色可覆写：把核心色带进 Overlay 闭包（默认即原内置深色方案）。
        let bg_color = self.bg_color.clone();
        let border_color = self.border_color.clone();
        let title_color = self.title_color.clone();
        let item_color = self.item_color.clone();
        let accent_color = self.accent_color.clone();
        let animals: Vec<(String, char, String)> = self.animals.iter().map(|a| (a.name.clone(), a.icon, a.description.clone())).collect();
        let render_fn: OverlayRenderFn = Box::new(move |render: &mut dyn huiyu_gui_graphics::render::Render| {
            let mask_rect = Rectangle::new(0, 0, window_width as i32, window_height as i32);
            let mask_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(0, 0, 0, 180))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, mask_attr)));
            let dialog_rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let dialog_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, dialog_attr)));
            // 边框用可覆写色（原内置 80,80,90），2px
            let bw = 2;
            let battr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x as i32, y as i32, width as i32, bw), battr.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x as i32, (y + height - bw as f32) as i32, width as i32, bw), battr.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(x as i32, y as i32, bw, height as i32), battr.clone())));
            render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new((x + width - bw as f32) as i32, y as i32, bw, height as i32), battr)));
            let title_text = Text::new((x + 10.0) as i32, (y + 22.0) as i32, title.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
            let title_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(title_color.clone())));
            render.draw_shape(Shape::Text(ShapeAttr(title_text, title_attr)));
            for (i, (name, icon, _desc)) in animals.iter().enumerate() {
                let item_y = y + 40.0 + (i as f32) * 40.0;
                // 强调色用于奇数行淡底提示（原内置蓝色半透），保持默认观感
                if i % 2 == 1 {
                    let hi = Rectangle::new(x as i32, item_y as i32, width as i32, 34);
                    let mut c = accent_color.clone();
                    c.alpha = 40;
                    render.draw_shape(Shape::Rectangle(ShapeAttr(hi, DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(c))))));
                }
                let icon_str = format!("{} {}", icon, name);
                let item_text = Text::new((x + 20.0) as i32, (item_y + 25.0) as i32, icon_str)
                    .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
                let item_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(item_color.clone())));
                render.draw_shape(Shape::Text(ShapeAttr(item_text, item_attr)));
            }
        });
        let click_fn: OverlayClickFn = Box::new(move |_mx: f32, _my: f32| -> bool {
            // 模态遮罩：捕获窗口内全部点击（点击任意处关闭对话框）
            true
        });
        OverlayEntry { source_id, render_fn, click_fn, bounds }
    }
}

impl Widget for AnimalDialog {
    fn render(&self, _render: &mut dyn huiyu_gui_graphics::render::Render) {
        // AnimalDialog 通过 Overlay 层渲染
    }

    fn set_position(&mut self, x: f32, y: f32) { self.x = x; self.y = y; }
    fn set_size(&mut self, width: f32, height: f32) { self.width = width; self.height = height; }
    fn get_position(&self) -> (f32, f32) { (self.x, self.y) }
    fn get_size(&self) -> (f32, f32) { (self.width, self.height) }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
}
