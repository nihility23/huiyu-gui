use lombok::{Builder, Data};
use serde::Serialize;
use common::error::error::{Error, };
use common::error::error::Error::UiError;
use crate::style::background::Background;
use crate::style::border::Border;
use crate::style::color::Color;
use crate::style::gradient::Gradient;
use crate::style::gravity::Gravity;
use crate::style::margin::Margin;
use crate::style::orientation::Orientation;
use crate::style::padding::Padding;
use crate::style::unit::{Unit};
use crate::vdom::vnode::LayoutUnit::match_parent;
use crate::vdom::vnode::VNodeAttr::{background, border, color, gravity, height, layout_gravity, margin, padding, weight, width, x, y};
use crate::vdom::vnode::VNodeAttr::{gradient, orientation};

#[derive(Debug, Clone, PartialEq, Default)]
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
    Grid(String),// row,col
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

    #[default]
    None

}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutUnit{
    match_parent,
    wrap_content,
    exact_value(Unit),
    None,
}

impl Default for LayoutUnit {
    fn default() -> Self {
        LayoutUnit::None
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum VNodeAttr{
    width(LayoutUnit),
    height(LayoutUnit),
    x(Unit),
    y(Unit),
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
    weight(u32),
    #[default]
    None
}

impl VNodeAttr{

}

#[derive(Clone, Builder, Debug)]
pub struct VNode {
    tag: VTag, // 标签名，如 "div", "span" 等
    key: Option<String>, // 唯一键，用于列表渲染的优化
    props: Vec<VNodeAttr>, // 属性，如 id, class 等
    children: Vec<VNode>, // 子节点
}

impl Default for VNode{
    fn default()->VNode{
        VNode{
            tag: VTag::default(),
            key: None,
            props: Vec::new(),
            children: Vec::new(),
        }
    }
}

impl VNode{
    fn check_layout_attrs(&self)->Result<bool, Error>{
        // 布局可以直接指定宽高，可以根据内容，可以根据权重，可以铺满父组件
        // self.props.iter().map(|item|{item.})


        Err(Error::UiError("属性缺失".to_string()))
    }
    fn check_attrs(&self)->Result<bool, Error>{
        match self.tag {
            VTag::Affix(_)=>{}
            VTag::Badge(_)=>{}
            VTag::Breadcrumb(_)=>{}
            VTag::Button(_)=>{}
            VTag::Canvas(_)=>{}
            VTag::CheckBox(_)=>{}
            VTag::Color(_)=>{}
            VTag::DatePicker(_)=>{}
            VTag::DateTimePicker(_)=>{}
            VTag::Dialog(_)=>{}
            VTag::Divider(_)=>{}
            VTag::Dropdown(_)=>{}
            VTag::Font(_)=>{}
            VTag::Grid(_)=>{}
            VTag::GridLayout(_)=>{}
            VTag::Html(_)=>{}
            VTag::LinearLayout(_)=>{}
            VTag::Link(_)=>{}
            VTag::LoadingLoading(_)=>{}
            VTag::Image(_)=>{}
            VTag::Widget(_)=>{}
            VTag::Carousel(_)=>{}
            VTag::Message(_)=>{}
            VTag::MessageBox(_)=>{}
            VTag::Notification(_)=>{}
            VTag::Pagination(_)=>{}
            VTag::Popover(_)=>{}
            VTag::Progress(_)=>{}
            VTag::Radio(_)=>{}
            VTag::RelativeLayout(_)=>{}
            VTag::Select(_)=>{}
            VTag::Slider(_)=>{}
            VTag::Steps(_)=>{}
            VTag::Switch(_)=>{}
            VTag::Table(_)=>{}
            VTag::Tag(_)=>{}
            VTag::TimePicker(_)=>{}
            VTag::Text(_)=>{}
            VTag::TextArea(_)=>{}
            VTag::TextInput(_)=>{}
            VTag::Tooltip(_)=>{}
            VTag::Transfer(_)=>{}
            VTag::Tree(_)=>{}
            VTag::Video(_)=>{}
            VTag::Include(_)=>{}
            _=>{}
        }


        Err(Error::UiError("属性缺失".to_string()))
    }
}

pub fn get_vtag_by_name(vtag_name : &str) -> Result<VTag, String> {
    match vtag_name {
        "Affix" => {
            Ok(VTag::Affix("vtag".to_string()))
        },
        "Badge" => {
            Ok(VTag::Badge("vtag".to_string()))
        },
        "Breadcrumb" => {
            Ok(VTag::Breadcrumb("vtag".to_string()))
        },
        "Button" => {
            Ok(VTag::Button("vtag".to_string()))
        },
        "Canvas" => {
            Ok(VTag::Canvas("vtag".to_string()))
        },
        "CheckBox" => {
            Ok(VTag::CheckBox("vtag".to_string()))
        },
        "Color" => {
            Ok(VTag::Color("vtag".to_string()))
        },
        "DatePicker" => {
            Ok(VTag::DatePicker("vtag".to_string()))
        },
        "DateTimePicker" => {
            Ok(VTag::DateTimePicker("vtag".to_string()))
        },
        "Dialog" => {
            Ok(VTag::Dialog("vtag".to_string()))
        },
        "Divider" => {
            Ok(VTag::Divider("vtag".to_string()))
        },
        "Dropdown" => {
            Ok(VTag::Dropdown("vtag".to_string()))
        },
        "Font" => {
            Ok(VTag::Font("vtag".to_string()))
        },
        "Grid" => {
            Ok(VTag::Grid("vtag".to_string()))
        },
        "GridLayout" => {
            Ok(VTag::GridLayout("vtag".to_string()))
        },
        "Html" => {
            Ok(VTag::Html("vtag".to_string()))
        },
        "LinearLayout" => {
            Ok(VTag::LinearLayout("vtag".to_string()))
        },
        "Link" => {
            Ok(VTag::Link("vtag".to_string()))
        },
        "LoadingLoading" => {
            Ok(VTag::LoadingLoading("vtag".to_string()))
        },
        "Image" => {
            Ok(VTag::Image("vtag".to_string()))
        },
        "Widget" => {
            Ok(VTag::Widget("vtag".to_string()))
        },
        "Carousel" => {
            Ok(VTag::Carousel("vtag".to_string()))
        },
        "Message" => {
            Ok(VTag::Message("vtag".to_string()))
        },
        "MessageBox" => {
            Ok(VTag::MessageBox("vtag".to_string()))
        },
        "Notification" => {
            Ok(VTag::Notification("vtag".to_string()))
        },
        "Pagination" => {
            Ok(VTag::Pagination("vtag".to_string()))
        },
        "Popover" => {
            Ok(VTag::Popover("vtag".to_string()))
        },
        "Progress" => {
            Ok(VTag::Progress("vtag".to_string()))
        },
        "Radio" => {
            Ok(VTag::Radio("vtag".to_string()))
        },
        "RelativeLayout" => {
            Ok(VTag::RelativeLayout("vtag".to_string()))
        },
        "Select" => {
            Ok(VTag::Select("vtag".to_string()))
        },
        "Slider" => {
            Ok(VTag::Slider("vtag".to_string()))
        },
        "Steps" => {
            Ok(VTag::Steps("vtag".to_string()))
        },
        "Switch" => {
            Ok(VTag::Switch("vtag".to_string()))
        },
        "Table" => {
            Ok(VTag::Table("vtag".to_string()))
        },
        "Tag" => {
            Ok(VTag::Tag("vtag".to_string()))
        },
        "TimePicker" => {
            Ok(VTag::TimePicker("vtag".to_string()))
        },
        "Text" => {
            Ok(VTag::Text("vtag".to_string()))
        },
        "TextArea" => {
            Ok(VTag::TextArea("vtag".to_string()))
        },
        "TextInput" => {
            Ok(VTag::TextInput("vtag".to_string()))
        },
        "Tooltip" => {
            Ok(VTag::Tooltip("vtag".to_string()))
        },
        "Transfer" => {
            Ok(VTag::Transfer("vtag".to_string()))
        },
        "Tree" => {
            Ok(VTag::Tree("vtag".to_string()))
        },
        "Video" => {
            Ok(VTag::Video("vtag".to_string()))
        },

        "Include" => {
            Ok(VTag::Include("vtag".to_string()))
        },

        _ => Err(format!("未知标签: [{}]",vtag_name)),
    }
}

pub fn get_vnode_attr_by_name(vnode_attr_name: &str, vnode_attr_value: &str) -> Result<VNodeAttr,String>{
    match vnode_attr_name{
        // "width"=>{
        //     Ok(width(Unit::str_to_unit(vnode_attr_value).unwrap()))
        // },
        // "height"=>{
        //     Ok(height(Unit::str_to_unit(vnode_attr_value).unwrap()))
        // },
        "x"=>{
            Ok(x(Unit::str_to_unit(vnode_attr_value).unwrap()))
        },
        "y"=>{
            Ok(y(Unit::str_to_unit(vnode_attr_value).unwrap()))
        },
        "gravity"=>{
            Ok(gravity(vnode_attr_value.into()))
        },
        "layout_gravity"=>{
            Ok(layout_gravity(vnode_attr_value.into()))
        },
        "orientation"=>{
            Ok(orientation(vnode_attr_value.into()))
        },
        "margin"=>{
            Ok(margin(vnode_attr_value.into()))
        },
        "padding"=>{
            Ok(padding(vnode_attr_value.into()))
        },
        "border"=>{
            Ok(border(vnode_attr_value.into()))
        },
        "color"=>{
            Ok(color(vnode_attr_value.into()))
        },
        "gradient"=>{
            Ok(gradient(vnode_attr_value.into()))
        },
        "weight"=>{
            Ok(weight(vnode_attr_value.parse::<u32>().unwrap()))
        },
        "background"=>{
            Ok(background(vnode_attr_value.into()))
        },
        _=>{
            Err("未匹配".to_string())
        }
    }

}

pub fn render(){

}

pub fn diff(node1: &VNode, node2: &VNode) {

}