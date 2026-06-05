//! 增强型标签示例视图模块
//! 
//! 实现包含下拉选项和数据列表的复杂标签示例视图。
//! 演示如何在视图中使用选择器组件和数据列表组件。
//! 该视图关联 labelw.ui 布局文件。

use tracing::info;
use huiyu_gui_common::{value, Value};
use huiyu_gui_macros::{SelectOption, view};

/// 选择器选项结构体
/// 
/// 用于表示下拉选择框中的单个选项，
/// 包含显示文本（label）和实际值（value）。
#[derive(SelectOption,Clone)]
pub struct OptionSel{
    /// 选项显示文本
    #[label]
    pub label: String,
    /// 选项实际值
    #[value]
    pub value: String,
}

impl OptionSel{
    /// 创建新的选择器选项实例
    /// 
    /// # 参数
    /// * `value` - 选项的实际值
    /// * `label` - 选项的显示文本
    pub fn new(value: String,label: String) -> OptionSel {
        OptionSel{
            label,
            value
        }
    }
}

/// 增强型标签视图模型
/// 
/// 包含下拉选项列表和数据列表，
/// 用于演示复合数据类型的视图绑定。
#[view("labelw.ui")]
pub struct Label1Model{
    /// 下拉选择器的选项列表
    pub options: Vec<OptionSel>,
    /// 数据列表项集合
    pub data: Vec<Data>,
}

/// 数据项结构体
/// 
/// 表示数据列表中的单条记录，
/// 包含唯一标识符和名称字段。
#[derive(Clone,Debug,huiyu_gui_macros::FieldAccessor)]
pub struct Data{
    /// 数据项的唯一标识符
    pub id: u64,
    /// 数据项的名称
    pub name: String,
}

impl Data{
    /// 创建新的数据项实例
    /// 
    /// # 参数
    /// * `id` - 数据项的唯一标识符
    /// * `name` - 数据项的名称
    pub fn new(id: u64,name: String) -> Data{
        Data{
            id,name
        }
    }
}

/// 增强型标签视图模型的实现
/// 
/// 提供视图生命周期管理和用户交互回调处理。
#[huiyu_gui_macros::view_impl]
impl Label1Model {

    /// 视图创建时的回调方法
    /// 
    /// 在视图被创建时自动调用，用于初始化数据和状态。
    /// 此处初始化性别选项列表和示例数据列表。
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

    /// 列表项点击回调方法
    /// 
    /// 当用户点击数据列表中的某一项时触发。
    /// 
    /// # 参数
    /// * `index` - 被点击项的索引位置
    /// * `item_value` - 被点击项的数据值
    #[callback]
    async fn click_item(&mut self, index: usize,item_value: value::ItemValue<Data>) {
        info!("Click item {} with value {:?}", index, item_value.as_struct());
    }
}

