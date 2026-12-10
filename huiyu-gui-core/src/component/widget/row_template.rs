//! 行模板中的叠放布局：按行解析绑定后复用主布局引擎，绘制和命中共用几何。
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::{locate::{locate_with_size, LayoutResult}, tokenizer::{AttrValue, Component}};

pub(crate) fn has_stack(c: &Component) -> bool {
    super::layout_util::is_stack_family(&c.tag) || c.children.iter().any(has_stack)
}

pub(crate) fn resolve(c: &Component, field: &dyn Fn(&str) -> String) -> Component {
    let mut c = c.clone();
    for (key, value) in &mut c.attributes {
        let raw = match value {
            AttrValue::Interpolation(v) | AttrValue::Expression(v) => Some(format!("{{{{{v}}}}}")),
            AttrValue::Template(v) | AttrValue::String(v) if v.contains("{{") || v.contains('$') => Some(v.clone()),
            _ => None,
        };
        if let Some(raw) = raw {
            let resolved = if matches!(value, AttrValue::Expression(_)) {
                huiyu_gui_ui::tree::interp::eval_marker(raw.trim_start_matches("{{").trim_end_matches("}}"), &|name| {
                    let marker = format!("{{{{{name}}}}}");
                    let result = field(&marker);
                    (result != marker).then_some(result)
                }).unwrap_or_else(|_| field(&raw))
            } else { field(&raw) };
            *value = if key == "text" || key == "title" || key == "src" || key.starts_with('@') {
                AttrValue::String(resolved)
            } else if resolved == "true" || resolved == "false" {
                AttrValue::Bool(resolved == "true")
            } else {
                crate::ui::widget_factory::WidgetFactory::parse_layout_value(key, &resolved)
            };
        }
    }
    c.children = c.children.iter().map(|ch| resolve(ch, field)).collect();
    c
}

pub(crate) fn geometry(template: &Component, rect: (f32, f32, f32, f32), field: &dyn Fn(&str) -> String) -> Vec<(Component, LayoutResult)> {
    let mut tree = vec![resolve(template, field)];
    crate::ui::widget_factory::WidgetFactory::fold_stack_layouts(&mut tree);
    tree[0].attributes.insert("width".into(), AttrValue::MatchParent);
    tree[0].attributes.insert("height".into(), AttrValue::MatchParent);
    let layouts = locate_with_size(&tree, rect.2.max(1.0).round() as u32, rect.3.max(1.0).round() as u32);
    fn walk(c: &Component, l: &LayoutResult, x: f32, y: f32, out: &mut Vec<(Component, LayoutResult)>) {
        if super::layout_util::is_hidden(c) { return; }
        let mut placed = l.clone();
        placed.x += x;
        placed.y += y;
        out.push((c.clone(), placed));
        for (ch, cl) in c.children.iter().zip(&l.children) { walk(ch, cl, x, y, out); }
    }
    let mut out = Vec::new();
    for (c, l) in tree.iter().zip(&layouts) { walk(c, l, rect.0, rect.1, &mut out); }
    out
}

pub(crate) fn render(render: &mut dyn Render, template: &Component, rect: (f32, f32, f32, f32), field: &dyn Fn(&str) -> String) {
    for (c, l) in geometry(template, rect, field) {
        if let Some(w) = super::widget_trait::create_widget(&c, &l, 1.0) {
            w.lock().unwrap().render(render);
        }
    }
}

pub(crate) fn hit(template: &Component, rect: (f32, f32, f32, f32), field: &dyn Fn(&str) -> String, mx: f32, my: f32) -> Option<(String, f32, f32, f32, f32)> {
    if mx < rect.0 || my < rect.1 || mx > rect.0 + rect.2 || my > rect.1 + rect.3 { return None; }
    geometry(template, rect, field).into_iter().rev().find_map(|(c, l)| {
        if mx < l.x || my < l.y || mx > l.x + l.width || my > l.y + l.height { return None; }
        match c.attributes.get("@click") {
            Some(AttrValue::String(handler)) => Some((handler.clone(), l.x, l.y, l.width, l.height)),
            _ => None,
        }
    })
}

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
