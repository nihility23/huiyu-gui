use std::{env, fs};
use roxmltree::{Document, Node};

fn main() {
    // println!("Hello, world!");
    // parse_xml();
    let ui_str = include_str!("../xui/main.xui");
    let tree = ui::vdom::widget_tree::build_ui_tree(ui_str);
    match tree {
        Ok(t) => {println!("{:?}",t)}
        Err(e) => {println!("{:?}",e)}
    }
}

// fn parse_xml(){
//     let xml_path = env::current_exe().unwrap().parent().unwrap().join("xui").join("main.xui");
//     println!("{}", xml_path.display());
//     let xml_data = fs::read_to_string(xml_path).expect("Failed to read file");
//     println!("{}", xml_data);
//     // 解析XML文档
//     let doc = Document::parse(&xml_data).unwrap();
//     let root = doc.root_element();
//     parse_xml_element(&root, 0);
// }
//
// fn parse_xml_element(node: &Node, i : usize){
//     if(node.node_type()){}
//     println!("{}{:#?}","--".repeat(i), node.tag_name().name());
//     // println!("{:#?}", node.attributes());
//     if !node.has_children(){
//         return;
//     }
//     for child in node.children(){
//         parse_xml_element(&child, i+1);
//     }
// }
