use super::button::Button;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DialogResult {
    None,
    Confirm,
    Cancel,
    Close,
}

pub struct Dialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub content: String,
    pub is_visible: bool,
    pub is_modal: bool,
    pub result: DialogResult,

    // 拖拽相关
    pub is_dragging: bool,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_start_dialog_x: f32,
    pub drag_start_dialog_y: f32,

    // 按钮
    pub confirm_btn: Button,
    pub cancel_btn: Button,
    pub close_btn: Button,
}

impl Dialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32, title: &str) -> Self {
        let confirm_btn = Button::new(
            x + width - 160.0, y + height - 50.0, 70.0, 30.0, "Confirm"
        );
        let cancel_btn = Button::new(
            x + width - 80.0, y + height - 50.0, 70.0, 30.0, "Cancel"
        );
        let close_btn = Button::new(
            x + width - 30.0, y + 5.0, 25.0, 25.0, "X"
        );

        Self {
            x, y, width, height,
            title: title.to_string(),
            content: String::new(),
            is_visible: false,
            is_modal: true,
            result: DialogResult::None,
            is_dragging: false,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_start_dialog_x: 0.0,
            drag_start_dialog_y: 0.0,
            confirm_btn,
            cancel_btn,
            close_btn,
        }
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = content.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = DialogResult::None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.is_dragging = false;
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if !self.is_visible {
            return false;
        }

        // 检查按钮点击
        if self.confirm_btn.handle_click(mx, my) {
            self.result = DialogResult::Confirm;
            self.hide();
            return true;
        }

        if self.cancel_btn.handle_click(mx, my) {
            self.result = DialogResult::Cancel;
            self.hide();
            return true;
        }

        if self.close_btn.handle_click(mx, my) {
            self.result = DialogResult::Close;
            self.hide();
            return true;
        }

        // 检查是否点击在标题栏（用于拖拽）
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + 30.0 {
            self.is_dragging = true;
            self.drag_start_x = mx;
            self.drag_start_y = my;
            self.drag_start_dialog_x = self.x;
            self.drag_start_dialog_y = self.y;
            return true;
        }

        // 模态对话框：点击外部不关闭，阻止穿透
        if self.is_modal {
            return true;
        }

        // 非模态：点击外部关闭
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            self.hide();
            return false;
        }

        true
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_visible {
            return;
        }

        // 更新按钮悬停状态
        self.confirm_btn.handle_hover(mx, my);
        self.cancel_btn.handle_hover(mx, my);
        self.close_btn.handle_hover(mx, my);

        // 拖拽逻辑
        if self.is_dragging {
            let dx = mx - self.drag_start_x;
            let dy = my - self.drag_start_y;
            self.x = self.drag_start_dialog_x + dx;
            self.y = self.drag_start_dialog_y + dy;
            // 更新按钮位置
            self.confirm_btn.x = self.x + self.width - 160.0;
            self.confirm_btn.y = self.y + self.height - 50.0;
            self.cancel_btn.x = self.x + self.width - 80.0;
            self.cancel_btn.y = self.y + self.height - 50.0;
            self.close_btn.x = self.x + self.width - 30.0;
            self.close_btn.y = self.y + 5.0;
        }
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
    }
}
