//! 绑定集合的轻量行句柄：可视区先取快照，屏外行在首次读取时才复制。
use std::sync::{Arc, Mutex, Weak};
use crate::component::widget::list::ListItemData;
use crate::ui::{view::View, widget_factory::ViewRef};

#[derive(Clone)]
pub(crate) struct ModelRow {
    view: Weak<tokio::sync::Mutex<Box<dyn View>>>,
    field: Arc<str>,
    index: usize,
    cache: Arc<Mutex<Option<Arc<dyn ListItemData>>>>,
}

impl ModelRow {
    pub fn rows(view: &ViewRef, field: &str, count: usize) -> Vec<Self> {
        let field: Arc<str> = field.into();
        (0..count).map(|index| Self { view: Arc::downgrade(view), field: field.clone(), index,
            cache: Arc::new(Mutex::new(None)) }).collect()
    }
    pub fn seed(&self, item: Box<dyn ListItemData>) { *self.cache.lock().unwrap() = Some(Arc::from(item)); }
    fn snapshot(&self) -> Option<Arc<dyn ListItemData>> {
        if let Some(item) = self.cache.lock().unwrap().as_ref() { return Some(item.clone()); }
        let view = self.view.upgrade()?;
        let model = view.try_lock().ok()?;
        let item = model.list_rows(&self.field, self.index..self.index + 1)?.into_iter().next()?;
        let item: Arc<dyn ListItemData> = Arc::from(item);
        *self.cache.lock().unwrap() = Some(item.clone());
        Some(item)
    }
}

impl ListItemData for ModelRow {
    fn get_value(&self, field: &str) -> Option<String> { self.snapshot()?.get_value(field) }
    fn display_value(&self) -> String { self.snapshot().map(|r| r.display_value()).unwrap_or_default() }
    fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
        self.snapshot().map(|r| r.clone_any()).unwrap_or_else(|| Box::new(()))
    }
    fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.clone()) }
    fn get_field_items(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> { self.snapshot()?.get_field_items(name) }
}
