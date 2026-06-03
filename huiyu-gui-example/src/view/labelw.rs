use tracing::info;
use huiyu_gui_macros::{SelectOption, view};
#[derive(SelectOption)]
pub struct OptionSel{
    #[label]
    pub label: String,
    #[value]
    pub value: String,
}

impl OptionSel{
    pub fn new(value: String,label: String) -> OptionSel {
        OptionSel{
            label,
            value
        }
    }
}
#[view("labelw.ui")]
pub struct Label1Model{
    pub options: Vec<OptionSel>,

    pub data: Vec<String>,
}

#[huiyu_gui_macros::view_impl]
impl Label1Model {

    async fn on_create(&mut self) {
        info!("Login view created with UI name: {}", self.ui_name);
        self.options.push(OptionSel::new("1".to_string(),"男".to_string()));
        self.options.push(OptionSel::new("2".to_string(),"女".to_string()));
        self.data.push("1".to_string());
        self.data.push("2".to_string());
        self.data.push("3".to_string());
        self.data.push("4".to_string());
        self.data.push("5".to_string());
    }
}

