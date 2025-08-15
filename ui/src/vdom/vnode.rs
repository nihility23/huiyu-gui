use std::collections::HashMap;
use ui::vdom::vnode::VNodeAttr::{gradient, orientation};
use crate::vdom::vnode::VNodeAttr::{height, width, x, y, gravity, layout_gravity, background, weight, margin, padding, border, color};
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
    width(Unit<u32>),
    height(Unit<u32>),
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
    weight(u32),
}
#[derive(Debug, Clone)]
pub struct VNode {
    tag: VTag, // 标签名，如 "div", "span" 等
    key: Option<String>, // 唯一键，用于列表渲染的优化
    props: Vec<VNodeAttr>, // 属性，如 id, class 等
    children: Option<Vec<VNode>>, // 子节点
}

pub fn get_vnode_attr_by_name(vnode_name: &str, vnode_value: &str) -> Option<VNodeAttr>{
    match vnode_name{
        "width"=>{
            Some(width(Unit::str_to_u32_unit(vnode_value).unwrap()))
        },
        "height"=>{
            Some(height(Unit::str_to_u32_unit(vnode_value).unwrap()))
        },
        "x"=>{
            Some(x(Unit::str_to_i32_unit(vnode_value).unwrap()))
        },
        "y"=>{
            Some(y(Unit::str_to_i32_unit(vnode_value).unwrap()))
        },
        "gravity"=>{
            Some(gravity(vnode_value.into()))
        },
        "layout_gravity"=>{
            Some(layout_gravity(vnode_value.into()))
        },
        "orientation"=>{
            Some(orientation(vnode_value.into()))
        },
        "margin"=>{
            Some(margin(vnode_value.into()))
        },
        "padding"=>{
            Some(padding(vnode_value.into()))
        },
        "border"=>{
            Some(border(vnode_value.into()))
        },
        "color"=>{
            Some(color(vnode_value.into()))
        },
        "gradient"=>{
            Some(gradient(vnode_value.into()))
        },
        "weight"=>{
            Some(weight(vnode_value.into()))
        },
        "background"=>{
            Some(background(vnode_value.into()))
        },
        _=>{
            None
        }
    }

    return Option::None
}

pub fn render(){

}

pub fn diff(node1: &VNode, node2: &VNode) {

}