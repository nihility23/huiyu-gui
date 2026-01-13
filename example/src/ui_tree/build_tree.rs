
pub(crate) fn build_tree() {
    let ui_str = include_str!("../../hui/main.hui");
    let tree = ui::tree::ui_tree::build_ui_tree(ui_str);
    match tree {
        Ok(t) => {println!("{:?}",t)}
        Err(e) => {println!("{:?}",e)}
    }
}