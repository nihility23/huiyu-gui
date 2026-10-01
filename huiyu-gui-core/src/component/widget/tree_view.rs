use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::shape::ShapeAttr;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

pub struct TreeNode {
    pub label: String,
    pub icon: Option<char>,
    pub is_expanded: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            icon: None,
            is_expanded: false,
            children: Vec::new(),
        }
    }

    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn add_child(&mut self, child: TreeNode) {
        self.children.push(child);
    }

    pub fn expand(&mut self) {
        self.is_expanded = true;
    }

    pub fn collapse(&mut self) {
        self.is_expanded = false;
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}

pub struct TreeView {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub root_nodes: Vec<TreeNode>,
    selected_node_path: Vec<usize>,
    pub scroll_offset: f32,
    pub indent_width: f32,
    pub row_height: f32,
    pub is_focused: bool,
}

impl TreeView {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            root_nodes: Vec::new(),
            selected_node_path: Vec::new(),
            scroll_offset: 0.0,
            indent_width: 20.0,
            row_height: 25.0,
            is_focused: false,
        }
    }

    pub fn add_root(&mut self, node: TreeNode) {
        self.root_nodes.push(node);
    }

    #[allow(dead_code)]
    fn count_visible_nodes(&self) -> usize {
        let mut count = 0;
        for node in &self.root_nodes {
            count += 1 + self.count_visible_children(node);
        }
        count
    }

    #[allow(dead_code)]
    fn count_visible_children(&self, node: &TreeNode) -> usize {
        if !node.is_expanded {
            return 0;
        }
        let mut count = 0;
        for child in &node.children {
            count += 1 + self.count_visible_children(child);
        }
        count
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<Vec<usize>> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        let relative_y = my - self.y + self.scroll_offset;
        let row_index = (relative_y / self.row_height) as usize;

        if let Some(path) = self.find_node_at_index(row_index) {
            self.selected_node_path = path.clone();
            return Some(path);
        }

        None
    }

    fn find_node_at_index(&self, target_index: usize) -> Option<Vec<usize>> {
        let mut current_index = 0;
        for (i, node) in self.root_nodes.iter().enumerate() {
            if current_index == target_index {
                return Some(vec![i]);
            }
            current_index += 1;

            if let Some(path) = self.find_child_at_index(node, target_index, &mut current_index, vec![i]) {
                return Some(path);
            }
        }
        None
    }

    fn find_child_at_index(&self, parent: &TreeNode, target_index: usize, current_index: &mut usize, mut path: Vec<usize>) -> Option<Vec<usize>> {
        if !parent.is_expanded {
            return None;
        }

        for (i, child) in parent.children.iter().enumerate() {
            if *current_index == target_index {
                path.push(i);
                return Some(path);
            }
            *current_index += 1;

            path.push(i);
            if let Some(found) = self.find_child_at_index(child, target_index, current_index, path.clone()) {
                return Some(found);
            }
            path.pop();
        }
        None
    }

    pub fn toggle_node(&mut self, path: &[usize]) {
        if let Some(node) = self.get_node_mut(path) {
            node.toggle();
        }
    }

    fn get_node_mut(&mut self, path: &[usize]) -> Option<&mut TreeNode> {
        if path.is_empty() {
            return None;
        }

        let mut node = self.root_nodes.get_mut(path[0])?;
        for &idx in &path[1..] {
            node = node.children.get_mut(idx)?;
        }
        Some(node)
    }

    pub fn clear(&mut self) {
        self.root_nodes.clear();
        self.selected_node_path.clear();
    }
}

impl TreeView {
    pub fn render(&self, render: &mut dyn Render) {
        let bg_rect = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: self.width as i32,
            height: self.height as i32,
            radius: None,
        };
        let bg_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(45, 45, 50)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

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

        let top = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle {
            x: self.x as i32,
            y: (self.y + self.height - border_width) as i32,
            width: self.width as i32,
            height: border_width as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle {
            x: self.x as i32,
            y: self.y as i32,
            width: border_width as i32,
            height: self.height as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle {
            x: (self.x + self.width - border_width) as i32,
            y: self.y as i32,
            width: border_width as i32,
            height: self.height as i32,
            radius: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let mut y_offset = self.y - self.scroll_offset;
        for node in &self.root_nodes {
            self.render_node(render, node, 0, &mut y_offset);
        }

        if self.is_focused {
            let focus_color = Color::rgb(100, 150, 250);
            let focus_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(focus_color),
                }),
                clip_mask: None,
                transform: None,
            };
            let border_width = 2.0;
            let top = Rectangle {
                x: self.x as i32,
                y: self.y as i32,
                width: self.width as i32,
                height: border_width as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(top, focus_draw_attr.clone())));
            let bottom = Rectangle {
                x: self.x as i32,
                y: (self.y + self.height - border_width) as i32,
                width: self.width as i32,
                height: border_width as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, focus_draw_attr.clone())));
            let left = Rectangle {
                x: self.x as i32,
                y: self.y as i32,
                width: border_width as i32,
                height: self.height as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(left, focus_draw_attr.clone())));
            let right = Rectangle {
                x: (self.x + self.width - border_width) as i32,
                y: self.y as i32,
                width: border_width as i32,
                height: self.height as i32,
                radius: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(right, focus_draw_attr)));
        }
    }

    fn render_node(&self, render: &mut dyn Render, node: &TreeNode, depth: usize, y_offset: &mut f32) {
        if *y_offset + self.row_height < self.y {
            *y_offset += self.row_height;
            if node.is_expanded {
                for child in &node.children {
                    self.render_node(render, child, depth + 1, y_offset);
                }
            }
            return;
        }

        if *y_offset > self.y + self.height {
            return;
        }

        let x_offset = self.x + (depth as f32) * self.indent_width + 5.0;

        let icon_color = Color::rgb(150, 150, 150);
        if node.children.is_empty() {
            let text = Text::new(x_offset as i32, (*y_offset + self.row_height / 2.0 + 5.0) as i32, "  ".to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(icon_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        } else {
            let expand_icon = if node.is_expanded { "▼" } else { "▶" };
            let text = Text::new(x_offset as i32, (*y_offset + self.row_height / 2.0 + 5.0) as i32, expand_icon.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(icon_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }

        let text_x = x_offset + 15.0;
        let text_color = Color::rgb(220, 220, 220);
        let text = Text::new(text_x as i32, (*y_offset + self.row_height / 2.0 + 5.0) as i32, node.label.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let text_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));

        *y_offset += self.row_height;

        if node.is_expanded {
            for child in &node.children {
                self.render_node(render, child, depth + 1, y_offset);
            }
        }
    }
}

impl Widget for TreeView {
    fn render(&self, render: &mut dyn Render) {
        TreeView::render(self, render);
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
