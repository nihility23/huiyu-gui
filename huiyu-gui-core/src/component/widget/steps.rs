use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::font::Font;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::component::widget::widget_trait::Widget;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StepStatus {
    Inactive,
    Active,
    Completed,
    Error,
}

pub struct Step {
    pub label: String,
    pub status: StepStatus,
    pub icon: Option<char>,
}

impl Step {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            status: StepStatus::Inactive,
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn set_status(&mut self, status: StepStatus) {
        self.status = status;
    }
}

pub struct Steps {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub steps: Vec<Step>,
    pub current_step: usize,
    pub is_focused: bool,
}

impl Steps {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            steps: Vec::new(),
            current_step: 0,
            is_focused: false,
        }
    }

    pub fn add_step(&mut self, label: &str) {
        self.steps.push(Step::new(label));
        self.update_step_statuses();
    }

    pub fn add_step_with_icon(&mut self, label: &str, icon: char) {
        self.steps.push(Step::new(label).with_icon(icon));
        self.update_step_statuses();
    }

    pub fn go_to_step(&mut self, index: usize) {
        if index < self.steps.len() {
            self.current_step = index;
            self.update_step_statuses();
        }
    }

    pub fn next_step(&mut self) {
        if self.current_step < self.steps.len() - 1 {
            self.current_step += 1;
            self.update_step_statuses();
        }
    }

    pub fn prev_step(&mut self) {
        if self.current_step > 0 {
            self.current_step -= 1;
            self.update_step_statuses();
        }
    }

    fn update_step_statuses(&mut self) {
        for (i, step) in self.steps.iter_mut().enumerate() {
            if i < self.current_step {
                step.status = StepStatus::Completed;
            } else if i == self.current_step {
                step.status = StepStatus::Active;
            } else {
                step.status = StepStatus::Inactive;
            }
        }
    }

    pub fn set_step_error(&mut self, index: usize) {
        if index < self.steps.len() {
            self.steps[index].status = StepStatus::Error;
        }
    }

    pub fn get_current_step(&self) -> Option<&Step> {
        self.steps.get(self.current_step)
    }
}

impl Steps {
    pub fn render(&self, render: &mut dyn Render) {
        if self.steps.is_empty() {
            return;
        }

        let step_width = self.width / (self.steps.len() as f32);
        let circle_radius = 15.0;

        for (i, step) in self.steps.iter().enumerate() {
            let step_x = self.x + (i as f32) * step_width + step_width / 2.0;
            let step_y = self.y + 30.0;

            let (circle_color, text_color) = match step.status {
                StepStatus::Completed => (
                    Color::rgb(100, 200, 100),
                    Color::rgb(100, 200, 100),
                ),
                StepStatus::Active => (
                    Color::rgb(100, 150, 250),
                    Color::rgb(100, 150, 250),
                ),
                StepStatus::Error => (
                    Color::rgb(250, 100, 100),
                    Color::rgb(250, 100, 100),
                ),
                StepStatus::Inactive => (
                    Color::rgb(80, 80, 90),
                    Color::rgb(150, 150, 150),
                ),
            };

            let circle_rect = Rectangle::new(
                (step_x - circle_radius) as i32,
                (step_y - circle_radius) as i32,
                (circle_radius * 2.0) as i32,
                (circle_radius * 2.0) as i32,
            );
            let circle_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(circle_color),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(circle_rect, circle_draw_attr)));

            let step_num = (i + 1).to_string();
            let step_num_width = render.get_text_width(&step_num, 14.0);
            // 数字在方块内水平/垂直居中：text.y 为行框顶部，故垂直用 step_y - font_size/2
            let step_num_text = Text::new((step_x - step_num_width / 2.0) as i32, (step_y - 7.0) as i32, step_num)
                .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
            let step_num_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))));
            render.draw_shape(Shape::Text(huiyu_gui_graphics::shape::ShapeAttr(step_num_text, step_num_draw_attr)));

            let label_width = render.get_text_width(&step.label, 12.0);
            let label_text = Text::new((step_x - label_width / 2.0) as i32, (step_y + circle_radius + 20.0) as i32, step.label.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let label_draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(huiyu_gui_graphics::shape::ShapeAttr(label_text, label_draw_attr)));

            if i < self.steps.len() - 1 {
                let line_x = step_x + circle_radius + 5.0;
                let line_width = step_width - circle_radius * 2.0 - 10.0;
                let line_rect = Rectangle::new(line_x as i32, (step_y - 1.0) as i32, line_width as i32, 2);
                let line_color = if i < self.current_step {
                    Color::rgb(100, 200, 100)
                } else {
                    Color::rgb(80, 80, 90)
                };
                let line_draw_attr = DrawAttr {
                    stroke_attr: None,
                    fill_attr: Some(FillAttr {
                        color_style: ColorStyle::Color(line_color),
                    }),
                    clip_mask: None,
                    transform: None,
                };
                render.draw_shape(Shape::Rectangle(huiyu_gui_graphics::shape::ShapeAttr(line_rect, line_draw_attr)));
            }
        }
    }
}

impl Widget for Steps {
    fn render(&self, render: &mut dyn Render) {
        Steps::render(self, render);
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
