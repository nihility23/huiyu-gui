use std::collections::HashMap;

type Props = HashMap<String,String>;

#[derive(Debug, Clone)]
pub struct VNode {
    tag: Option<String>, // 标签名，如 "div", "span" 等
    key: Option<String>, // 唯一键，用于列表渲染的优化
    props: Option<Props>, // 属性，如 id, class 等
    children: Option<Vec<VNode>>, // 子节点
}

pub fn render(){

}

pub fn diff(node1: &VNode, node2: &VNode) {

}