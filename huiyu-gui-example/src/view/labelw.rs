use tracing::info;
use huiyu_gui_common::{value, Value};
use huiyu_gui_macros::{SelectOption, view};
#[derive(SelectOption,Clone)]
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

    pub data: Vec<Data>,
}

#[derive(Clone,Debug,huiyu_gui_macros::FieldAccessor)]
pub struct Data{
    pub id: u64,
    pub name: String,
}

impl Data{
    pub fn new(id: u64,name: String) -> Data{
        Data{
            id,name
        }
    }
}

#[huiyu_gui_macros::view_impl]
impl Label1Model {

    async fn on_create(&mut self) {
        info!("Login view created with UI name: {}", self.ui_name);
        self.options.push(OptionSel::new("1".to_string(),"男".to_string()));
        self.options.push(OptionSel::new("2".to_string(),"女".to_string()));
        self.data.push(Data::new(1,"男1".to_string()));
        self.data.push(Data::new(2,"男2".to_string()));
        self.data.push(Data::new(3,"男3".to_string()));
        self.data.push(Data::new(4,"男4".to_string()));
        self.data.push(Data::new(5,"男5".to_string()));
    }

    #[callback]
    async fn click_item(&mut self, index: usize,item_value: value::ItemValue<Data>) {
        info!("Click item {} with value {:?}", index, item_value.as_struct());
    }
}

