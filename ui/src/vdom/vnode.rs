use std::collections::HashMap;
use crate::style::background::Background;
use crate::style::border::Border;
use crate::style::color::Color;
use crate::style::gradient::Gradient;
use crate::style::orientation::Orientation;
use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::padding::Padding;
use crate::style::unit::Unit;

#[derive(Debug, Clone)]
pub enum VTag{
    Affix(String),
    Badge(String),
    Breadcrumb(String),
    Button(String),
    Canvas(String),
    CheckBox(String),
    Color(String),
    DatePicker(String),
    DateTimePicker(String),
    Dialog(String),
    Divider(String),
    Dropdown(String),
    Font(String),
    Grid(String),
    GridLayout(String),
    Html(String),
    LinearLayout(String),
    Link(String),
    LoadingLoading(String),
    Image(String),
    Widget(String),
    Carousel(String),
    Message(String),
    MessageBox(String),
    Notification(String),
    Pagination(String),
    Popover(String),
    Progress(String),
    Radio(String),
    RelativeLayout(String),
    Select(String),
    Slider(String),
    Steps(String),
    Switch(String),
    Table(String),
    Tag(String),
    TimePicker(String),
    Text(String),
    TextArea(String),
    TextInput(String),
    Tooltip(String),
    Transfer(String),
    Tree(String),
    Video(String),

    Include(String),
}

#[derive(Debug, Clone)]
pub enum VNodeAttr{
    width(Unit<i32>),
    height(Unit<i32>),
    x(Unit<i32>),
    y(Unit<i32>),
    id(String),
    gravity(Gravity),
    layout_gravity(Gravity),
    orientation(Orientation),
    margin(Margin),
    padding(Padding),
    border(Border),
    background(Background),
    color(Color),
    gradient(Gradient),
    weight(i32),
}
#[derive(Debug, Clone)]
pub struct VNode {
    tag: VTag, // 标签名，如 "div", "span" 等
    key: Option<String>, // 唯一键，用于列表渲染的优化
    props: Option<VNodeAttr>, // 属性，如 id, class 等
    children: Option<Vec<VNode>>, // 子节点
}

pub fn get_vnode_attr_by_name(vnode_name: &str) -> Option<VNodeAttr>{
    match vnode_name{

    }

    return Option::None
}

pub fn render(){

}

pub fn diff(node1: &VNode, node2: &VNode) {

}