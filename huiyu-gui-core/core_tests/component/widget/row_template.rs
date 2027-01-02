#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn per_row_current_selects_only_visible_page_for_layout_and_hit() {
        let tree = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"HLayout { StackLayout { width: match_parent height: match_parent current: {{page}} Button { text: "first" @click: "first" width: match_parent height: match_parent } VLayout { Button { text: "second" @click: "second" width: match_parent height: 24px } } } }"#);
        for (current, handler) in [("0", "first"), ("1", "second")] {
            let field = |raw: &str| raw.replace("{{page}}", current);
            let rect = (20.0, 40.0, 200.0, 32.0);
            let rows = geometry(&tree[0], rect, &field);
            let buttons: Vec<_> = rows.iter().filter(|(c, _)| c.tag == "Button").collect();
            assert_eq!(buttons.len(), 1);
            assert_eq!(buttons[0].0.attributes.get("@click"), Some(&AttrValue::String(handler.into())));
            assert_eq!(hit(&tree[0], rect, &field, 30.0, 50.0).unwrap().0, handler);
        }
    }

    #[test]
    fn list_tree_table_use_row_current_for_render_and_hit() {
        use crate::component::widget::{list::List, tree::Tree, table::Table};
        let template = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"StackLayout { current: {{index}} Label { text: "zero" width: match_parent height: match_parent @click: "zero" } Label { text: "one" width: match_parent height: match_parent @click: "one" } }"#).remove(0);
        let mut list = List::new(0.0, 0.0, 200.0, 100.0);
        list.item_height = 30.0;
        list.set_data(vec!["a".to_string(), "b".to_string()]);
        list.set_item_layout_template(template.clone());
        assert_eq!(list.get_clicked_child(10.0, 10.0, 0).unwrap().0, "zero");
        assert_eq!(list.get_clicked_child(10.0, 40.0, 1).unwrap().0, "one");
        let mut tree = Tree::new(0.0, 0.0, 200.0, 100.0);
        tree.row_height = 30.0;
        tree.set_data(vec!["a".to_string(), "b".to_string()]);
        tree.set_item_layout_template(template.clone());
        assert_eq!(tree.get_clicked_child(35.0, 10.0, 0).as_deref(), Some("zero"));
        assert_eq!(tree.get_clicked_child(35.0, 40.0, 1).as_deref(), Some("one"));
        let mut table = Table::new(0.0, 0.0, 200.0, 100.0);
        table.header_height = 20.0;
        table.row_height = 30.0;
        table.set_data(vec!["a".to_string(), "b".to_string()]);
        table.set_row_layout_template(template);
        assert_eq!(table.get_clicked_child(10.0, 30.0, 0, 0).as_deref(), Some("zero"));
        assert_eq!(table.get_clicked_child(10.0, 60.0, 1, 0).as_deref(), Some("one"));
    }
}
