use crate::tree::vnode::{VNode, get_vnode_attr_by_name, get_vtag_by_name};
use sxd_document::dom::Element;
use sxd_document::parser;

pub fn build_ui_tree(ui_str: &str) ->Result<VNode,String> {
    let package = parser::parse(ui_str).unwrap();
    let document = package.as_document();
    let root = document.root().children().first().unwrap().element().unwrap(); // 获取根元素
    parse_ui_vnode(&root)
}


fn parse_ui_vnode(e: &Element)->Result<VNode,String> {
    let vnode_name = e.name().local_part();
    let vtag = get_vtag_by_name(vnode_name);
    if vtag.is_err() {
        return Err(vnode_name.to_string());
    }
    println!("节点名: {}", e.name().local_part());
    let mut vnode_attrs = Vec::new();
    for attr in e.attributes() {
        println!("属性: {}={}", attr.name().local_part(), attr.value());
        let vnode_attr = get_vnode_attr_by_name(attr.name().local_part(), attr.value());
        if let Ok(vnode_attr) = vnode_attr {
            vnode_attrs.push(vnode_attr);
        }
    }
    let mut children = Vec::new();
    if !e.children().is_empty() {
        for child in e.children() {
            if let Some(elem) = child.element() {
                children.push(parse_ui_vnode(&elem).unwrap());
            }
        }
    }

    Ok(VNode::builder().tag(vtag?).props(vnode_attrs).children(children).build())

}