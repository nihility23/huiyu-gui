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
include!("../../../core_tests/component/widget/row_template.rs");
