use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

#[view("ui/ac/rail_overlay_window.ui")]
pub struct RailOverlayWindow;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl RailOverlayWindow {
    #[callback]
    async fn open_dialog(&mut self) {
        global_api::show_dialog_by_ui_name("ui/ac/rail_overlay_window");
    }
}
