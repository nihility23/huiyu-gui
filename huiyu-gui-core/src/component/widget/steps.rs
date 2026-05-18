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
