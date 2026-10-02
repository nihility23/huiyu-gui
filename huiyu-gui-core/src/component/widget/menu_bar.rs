use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::shape::ShapeAttr;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

#[derive(Clone, PartialEq)]
pub enum MenuItemType {
    Normal,
    Checkbox,
    Radio,
    Separator,
}

pub struct MenuItem {
    pub label: String,
    pub item_type: MenuItemType,
    pub enabled: bool,
    pub checked: bool,
    pub shortcut: Option<String>,
    pub submenu: Option<Vec<MenuItem>>,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            item_type: MenuItemType::Normal,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
        }
    }

    pub fn with_shortcut(mut self, shortcut: &str) -> Self {
        self.shortcut = Some(shortcut.to_string());
        self
    }

    pub fn with_submenu(mut self, submenu: Vec<MenuItem>) -> Self {
        self.submenu = Some(submenu);
        self
    }

    pub fn set_checkbox(mut self) -> Self {
        self.item_type = MenuItemType::Checkbox;
        self
    }

    pub fn set_radio(mut self) -> Self {
        self.item_type = MenuItemType::Radio;
        self
    }

    pub fn set_separator() -> Self {
        Self {
            label: "".to_string(),
            item_type: MenuItemType::Separator,
            enabled: true,
            checked: false,
            shortcut: None,
            submenu: None,
        }
    }
}

/// 菜单栏结构体
/// 顶部菜单栏组件，包含多个下拉菜单，支持展开/收起和交互操作
pub struct MenuBar {
    /// 菜单栏的x坐标位置
    pub x: f32,
    /// 菜单栏的y坐标位置
    pub y: f32,
    /// 菜单栏的宽度
    pub width: f32,
    /// 菜单栏的高度
    pub height: f32,
    /// 包含的顶级菜单项列表
    menus: Vec<MenuItem>,
    /// 当前打开的菜单索引（可选）
    open_menu_index: Option<usize>,
    /// 当前悬停的菜单索引（可选）
    hovered_menu_index: Option<usize>,
    /// 当前悬停的子菜单项索引 (menu_index, item_index)
    hovered_item_index: Option<(usize, usize)>,
    /// 菜单栏是否获得焦点
    pub is_focused: bool,
}

impl MenuBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            x, y,
            width,
            height: 30.0,
            menus: Vec::new(),
            open_menu_index: None,
            hovered_menu_index: None,
            hovered_item_index: None,
            is_focused: false,
        }
    }

    pub fn add_menu(&mut self, menu: MenuItem) {
        self.menus.push(menu);
    }

    pub fn open_menu_at_index(&mut self, index: usize) {
        self.open_menu_index = Some(index);
    }

    pub fn close_menu(&mut self) {
        self.open_menu_index = None;
        self.hovered_item_index = None;
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<(usize, Option<usize>)> {
        let mut x_offset = self.x;
        for (i, menu) in self.menus.iter().enumerate() {
            let menu_width = (menu.label.len() as f32) * 10.0 + 20.0;
            if mx >= x_offset && mx <= x_offset + menu_width && my >= self.y && my <= self.y + self.height {
                self.open_menu_index = Some(i);
                return Some((i, None));
            }
            x_offset += menu_width;
        }

        if let Some(menu_idx) = self.open_menu_index {
            if let Some(submenu) = &self.menus[menu_idx].submenu {
                let _menu_width = (self.menus[menu_idx].label.len() as f32) * 10.0 + 20.0;
                let menu_x = self.x + (0..menu_idx).map(|i| {
                    (self.menus[i].label.len() as f32) * 10.0 + 20.0
                }).sum::<f32>();
                let menu_y = self.y + self.height;
                
                let mut item_y = menu_y;
                for (i, _item) in submenu.iter().enumerate() {
                    if mx >= menu_x && mx <= menu_x + 150.0 && item_y >= item_y && my <= item_y + 25.0 {
                        return Some((menu_idx, Some(i)));
                    }
                    item_y += 25.0;
                }
            }
        }

        None
    }

    pub fn get_menus(&self) -> &[MenuItem] {
        &self.menus
    }

    pub fn get_menu_count(&self) -> usize {
        self.menus.len()
    }
}

impl MenuBar {
    pub fn render(&self, render: &mut dyn Render) {
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(45, 45, 50)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let mut x_offset = self.x;
        for (i, menu) in self.menus.iter().enumerate() {
            let menu_width = (menu.label.len() as f32) * 10.0 + 20.0;
            let is_open = self.open_menu_index == Some(i);
            let is_hovered = self.hovered_menu_index == Some(i);

            let menu_rect = Rectangle::new(x_offset as i32, self.y as i32, menu_width as i32, self.height as i32);
            let menu_color = if is_open || is_hovered {
                Color::rgb(70, 70, 80)
            } else {
                Color::rgb(45, 45, 50)
            };
            let menu_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(menu_color),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(menu_rect, menu_draw_attr)));

            let text = Text::new((x_offset + 10.0) as i32, (self.y + (self.height - 14.0) / 2.0) as i32, menu.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(220, 220, 220))));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

            if is_open {
                if let Some(submenu) = &menu.submenu {
                    self.render_submenu(render, x_offset, self.y + self.height, submenu);
                }
            }

            x_offset += menu_width;
        }

        let bottom_line = Rectangle::new(self.x as i32, (self.y + self.height - 1.0) as i32, self.width as i32, 1);
        let bottom_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(80, 80, 90)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom_line, bottom_draw_attr)));
    }

    fn render_submenu(&self, render: &mut dyn Render, x: f32, y: f32, items: &[MenuItem]) {
        let menu_width = 150.0;
        let item_height = 25.0;
        let menu_height = (items.len() as f32) * item_height;

        let menu_rect = Rectangle::new(x as i32, y as i32, menu_width as i32, menu_height as i32);
        let menu_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(50, 50, 55)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(menu_rect, menu_draw_attr)));

        let border_width = 1.0;
        let border_color = Color::rgb(80, 80, 90);
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top = Rectangle::new(x as i32, y as i32, menu_width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(x as i32, (y + menu_height - border_width) as i32, menu_width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(x as i32, y as i32, border_width as i32, menu_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((x + menu_width - border_width) as i32, y as i32, border_width as i32, menu_height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        for (i, item) in items.iter().enumerate() {
            let item_y = y + (i as f32) * item_height;

            if item.item_type == MenuItemType::Separator {
                let sep = Rectangle::new((x + 5.0) as i32, (item_y + item_height / 2.0) as i32, (menu_width - 10.0) as i32, 1);
                let sep_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(Color::rgb(80, 80, 90)),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(sep, sep_draw_attr)));
                continue;
            }

            let is_hovered = self.hovered_item_index == Some((self.open_menu_index.unwrap_or(0), i));
            if is_hovered {
                let item_rect = Rectangle::new(x as i32, item_y as i32, menu_width as i32, item_height as i32);
                let item_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(Color::rgb(70, 70, 80)),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(ShapeAttr(item_rect, item_draw_attr)));
            }

            let text_color = if item.enabled {
                Color::rgb(220, 220, 220)
            } else {
                Color::rgb(120, 120, 130)
            };
            let text = Text::new((x + 10.0) as i32, (item_y + (item_height - 14.0) / 2.0) as i32, item.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

            if let Some(shortcut) = &item.shortcut {
                let shortcut_x = x + menu_width - render.get_text_width(shortcut, 12.0) - 10.0;
                let shortcut_text = Text::new(shortcut_x as i32, (item_y + (item_height - 14.0) / 2.0) as i32, shortcut.clone())
                    .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
                let shortcut_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 150))));
                render.draw_shape(Shape::Text(ShapeAttr(shortcut_text, shortcut_draw_attr)));
            }
        }
    }
}

impl Widget for MenuBar {
    fn render(&self, render: &mut dyn Render) {
        MenuBar::render(self, render);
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
}
