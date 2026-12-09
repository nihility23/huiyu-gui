//! Dropdown 独立演示，与全部组件页共享 dropdown_content.ui。
use huiyu_gui::core::{common::global_api, event::Event};
use huiyu_gui::huiyu_gui_macros::{view, view_impl};

#[view("ui/ac/dropdown.ui")]
pub struct DropdownDemo {
    pub dropdown_status: String,
}

#[view_impl]
impl DropdownDemo {
    fn on_init(&mut self) {
        self.dropdown_status = "未触发".into();
    }

    #[callback]
    async fn on_dropdown_command(&mut self, event: &Event) {
        self.dropdown_status = format!("command={}", event.text());
    }

    #[callback]
    async fn on_dropdown_split_main(&mut self) {
        self.dropdown_status = "主按钮点击（split @click）".into();
    }

    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m43_standalone_page_is_registered_with_working_command_callback() {
        let view = global_api::create_view("ui/ac/dropdown").expect("独立页应注册");
        assert!(!view.get_ui_content().is_empty());
        let mut demo = DropdownDemo::default();
        let event = Event::new(huiyu_gui::core::event::EventType::Command, 1).with_value("save");
        {
            let mut future = std::pin::pin!(demo.on_dropdown_command(&event));
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(std::future::Future::poll(future.as_mut(), &mut cx).is_ready());
        }
        assert_eq!(demo.dropdown_status, "command=save");
    }
}
