//! 增强型标签示例视图模块
//! 
//! 实现包含下拉选项和数据列表的复杂标签示例视图。
//! 演示如何在视图中使用选择器组件和数据列表组件。
//! 该视图关联 labelw.ui 布局文件。

use tracing::debug;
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
    pub tree_data: TreeData,
    /// Canvas 动画帧计数
    pub canvas_frame: u32,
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

#[derive(Clone,Debug,Default, huiyu_gui_macros::FieldAccessor)]
pub struct TreeData{
    #[key]
    pub id: u64,

    pub name: String,
    pub children: Vec<TreeData>,
}

impl TreeData {
    pub fn new(id: u64,name: String) -> TreeData {
        TreeData{
            id,name,children: Vec::new()
        }
    }

    pub fn set_children(&mut self, children: Vec<TreeData>){
        self.children = children;
    }
}

impl std::fmt::Display for TreeData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TreeData(id={}, name={})", self.id, self.name)
    }
}

impl std::str::FromStr for TreeData {
    type Err = std::convert::Infallible;
    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(TreeData::default())
    }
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
        debug!("Login view created with UI name: {}", self.ui_name);
        self.options.push(OptionSel::new("1".to_string(),"男".to_string()));
        self.options.push(OptionSel::new("2".to_string(),"女".to_string()));
        self.data.push(Data::new(1,"男1".to_string()));
        self.data.push(Data::new(2,"男2".to_string()));
        self.data.push(Data::new(3,"男3".to_string()));
        self.data.push(Data::new(4,"男4".to_string()));
        self.data.push(Data::new(5,"男5".to_string()));

        let mut root = TreeData::new(1,"1".to_string());
        let sub = TreeData::new(2, "2".to_string());
        let mut sub1 = TreeData::new(3, "3".to_string());
        let sub11 = TreeData::new(4, "4".to_string());
        sub1.set_children(vec![sub11]);
        root.set_children(vec![sub,sub1]);
        self.tree_data = root;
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
        debug!("Click item {} with value {:?}", index, item_value.as_struct());
    }

    #[callback]
    async fn click_tree_item(&mut self, key: Value,item_value: value::ItemValue<TreeData>) {
        debug!("Click tree item {:?} with value {:?}", key, item_value.as_struct());
    }

    /// 显示 Popup 回调
    #[callback]
    async fn show_popup(&mut self) {
        debug!("show_popup called");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_popup_by_ui_name(&self.ui_name);
    }

    /// 显示 Dialog 回调
    #[callback]
    async fn show_dialog(&mut self) {
        debug!("show_dialog called");
        huiyu_gui_core::ui::widget_factory::WidgetFactory::show_dialog_by_ui_name(&self.ui_name);
    }

    /// 视图更新回调，用于更新 Canvas 绘制内容
    async fn on_update(&mut self) {
        self.canvas_frame = self.canvas_frame.wrapping_add(1);
        let frame = self.canvas_frame;

        huiyu_gui_core::ui::widget_factory::WidgetFactory::update_canvas_by_ui_name(
            &self.ui_name,
            move |canvas| {
                canvas.clear_shapes();

                // 绘制动态矩形 - 随帧数移动
                let offset = (frame % 200) as i32;
                let rect_x = canvas.x as i32 + 10 + offset;
                let rect_y = canvas.y as i32 + 10;
                let max_x = (canvas.x as i32 + canvas.width as i32 - 110).max(canvas.x as i32 + 10);
                let clamped_x = rect_x.min(max_x);
                canvas.draw_rect(clamped_x, rect_y, 100, 60, huiyu_gui_core::theme::Color::rgb(70, 130, 180));

                // 绘制静态圆形
                let cx = canvas.x + canvas.width / 2.0;
                let cy = canvas.y + canvas.height / 2.0;
                canvas.draw_circle(cx, cy, 40.0, huiyu_gui_core::theme::Color::rgb(220, 80, 60));

                // 绘制水平线
                let x1 = canvas.x as i32 + 10;
                let y1 = canvas.y as i32 + (canvas.height as i32) - 30;
                let x2 = canvas.x as i32 + (canvas.width as i32) - 10;
                let y2 = y1;
                canvas.draw_line(x1, y1, x2, y2, huiyu_gui_core::theme::Color::rgb(100, 200, 100), 2.0);

                // 绘制帧数文本
                canvas.draw_text(
                    canvas.x as i32 + 10,
                    canvas.y as i32 + 80,
                    format!("Frame: {}", frame),
                    14.0,
                    huiyu_gui_core::theme::Color::rgb(200, 200, 200),
                );
            }
        );
    }
}

