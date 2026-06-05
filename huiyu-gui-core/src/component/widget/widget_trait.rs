use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_ui::tree::locate::LayoutResult;
use crate::event::{EventType, Event};

pub type ClickCallback = Box<dyn FnMut() + Send>;

pub trait Widget: Send {
    fn render(&self, render: &mut dyn Render);
    fn set_position(&mut self, x: f32, y: f32);
    fn set_size(&mut self, width: f32, height: f32);
    fn get_position(&self) -> (f32, f32);
    fn get_size(&self) -> (f32, f32);
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    fn as_clickable(&mut self) -> Option<&mut dyn Clickable> { None }
}

pub trait Clickable: Widget {
    fn on_click(&mut self);
    fn set_click_callback(&mut self, callback: ClickCallback);
}

pub type WidgetPtr = Arc<Mutex<Box<dyn Widget>>>;

pub struct WidgetRegistry {
    widgets: HashMap<u64, WidgetPtr>,
    dirty_widgets: HashSet<u64>,
    reverse_bindings: HashMap<u64, String>,
    select_just_collapsed: bool,
}

impl WidgetRegistry {
    pub fn new() -> Self {
        Self {
            widgets: HashMap::new(),
            dirty_widgets: HashSet::new(),
            reverse_bindings: HashMap::new(),
            select_just_collapsed: false,
        }
    }

    pub fn set_reverse_bindings(&mut self, bindings: HashMap<u64, String>) {
        self.reverse_bindings = bindings;
    }

    pub fn get_binding_field(&self, widget_id: u64) -> Option<&str> {
        self.reverse_bindings.get(&widget_id).map(|s| s.as_str())
    }

    pub fn insert(&mut self, id: u64, widget: WidgetPtr) {
        self.widgets.insert(id, widget);
    }

    pub fn get(&self, id: u64) -> Option<WidgetPtr> {
        self.widgets.get(&id).cloned()
    }

    pub fn remove(&mut self, id: u64) -> Option<WidgetPtr> {
        self.widgets.remove(&id)
    }

    pub fn clear(&mut self) {
        self.widgets.clear();
        self.dirty_widgets.clear();
        self.reverse_bindings.clear();
    }

    pub fn contains(&self, id: u64) -> bool {
        self.widgets.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.widgets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.widgets.is_empty()
    }

    pub fn mark_dirty(&mut self, id: u64) {
        self.dirty_widgets.insert(id);
    }

    pub fn clear_dirty(&mut self) {
        self.dirty_widgets.clear();
        self.select_just_collapsed = false;
    }

    pub fn get_dirty_widgets(&self) -> &HashSet<u64> {
        &self.dirty_widgets
    }

    pub fn has_expanded_select(&self) -> bool {
        for widget_ptr in self.widgets.values() {
            if let Ok(widget) = widget_ptr.lock() {
                if let Some(select) = widget.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn mark_select_collapsed(&mut self) {
        self.select_just_collapsed = true;
    }

    pub fn was_select_just_collapsed(&self) -> bool {
        self.select_just_collapsed
    }

    pub fn render_dirty_widgets(&self, render: &mut dyn Render) {
        let mut expanded_select_id: Option<u64> = None;
        
        for (id, widget_ptr) in &self.widgets {
            if let Ok(widget) = widget_ptr.lock() {
                if let Some(select) = widget.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        expanded_select_id = Some(*id);
                        break;
                    }
                }
            }
        }
        
        if let Some(select_id) = expanded_select_id {
            let (select_x, select_y, select_width, total_height) = {
                if let Some(widget_ptr) = self.widgets.get(&select_id) {
                    if let Ok(widget) = widget_ptr.lock() {
                        let select = widget.as_any().downcast_ref::<crate::component::widget::select::Select>().unwrap();
                        let display_h = select.wrap_content_height();
                        let list_height = (select.options.len() as f32) * select.dropdown_item_height();
                        let total_height = display_h + list_height;
                        (select.x, select.y, select.width, total_height)
                    } else {
                        return;
                    }
                } else {
                    return;
                }
            };
            
            for id in &self.dirty_widgets {
                if *id == select_id {
                    continue;
                }
                if let Some(widget_ptr) = self.widgets.get(id) {
                    if let Ok(widget) = widget_ptr.lock() {
                        widget.render(render);
                    }
                }
            }
            
            for (id, widget_ptr) in &self.widgets {
                if *id == select_id {
                    continue;
                }
                if self.dirty_widgets.contains(id) {
                    continue;
                }
                if let Ok(widget) = widget_ptr.lock() {
                    let (wx, wy) = widget.get_position();
                    let (ww, wh) = widget.get_size();
                    if wx < select_x + select_width && wx + ww > select_x
                        && wy < select_y + total_height && wy + wh > select_y {
                        widget.render(render);
                    }
                }
            }
            
            if let Some(widget_ptr) = self.widgets.get(&select_id) {
                if let Ok(widget) = widget_ptr.lock() {
                    widget.render(render);
                }
            }
        } else {
            for id in &self.dirty_widgets {
                if let Some(widget_ptr) = self.widgets.get(id) {
                    if let Ok(widget) = widget_ptr.lock() {
                        widget.render(render);
                    }
                }
            }
        }
    }

    pub fn has_focused_input(&self) -> bool {
        for widget in self.widgets.values() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn toggle_cursor_blink(&mut self) {
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        drop(w);
                        if let Ok(mut w) = widget.lock() {
                            if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                                input.toggle_cursor();
                                self.dirty_widgets.insert(*id);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn handle_mouse_click(&mut self, x: f32, y: f32, render: &mut dyn Render) -> Vec<Event> {
        tracing::debug!("handle_mouse_click called at ({}, {})", x, y);
        let mut events = Vec::new();
        
        let mut expanded_select_id: Option<u64> = None;
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        expanded_select_id = Some(*id);
                        break;
                    }
                }
            }
        }
        
        if let Some(select_id) = expanded_select_id {
            if let Some(widget) = self.widgets.get(&select_id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        let was_expanded = select.is_expanded;
                        let old_index = select.selected_index;
                        use crate::operation::clickable::Clickable;
                        tracing::debug!("Expanded Select clicked at ({}, {})", x, y);
                        select.handle_mouse_click(x, y);
                        tracing::debug!("After click: is_expanded={}", select.is_expanded);
                        self.dirty_widgets.insert(select_id);
                        
                        if was_expanded && !select.is_expanded {
                            self.select_just_collapsed = true;
                            if select.selected_index != old_index {
                                events.push(Event::new(EventType::Change, select_id).with_value(select.get_selected_value().unwrap_or("")));
                                tracing::debug!("Select value changed to index {}", select.selected_index);
                            }
                        }
                        
                        let display_h = select.wrap_content_height();
                        let item_h = select.dropdown_item_height();
                        let list_y = select.y + display_h;
                        let list_height = (select.options.len() as f32) * item_h;
                        
                        for (other_id, other_widget) in self.widgets.iter() {
                            if *other_id == select_id {
                                continue;
                            }
                            if let Ok(ow) = other_widget.lock() {
                                let (ox, oy) = ow.get_position();
                                let (ow, oh) = ow.get_size();
                                if ox < select.x + select.width && ox + ow > select.x
                                    && oy < list_y + list_height && oy + oh > list_y {
                                    let _ = ow;
                                    self.dirty_widgets.insert(*other_id);
                                }
                            }
                        }
                        
                        return events;
                    }
                }
            }
        }
        
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                let (wx, wy) = w.get_position();
                let (ww, wh) = w.get_size();
                let clicked = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                
                tracing::debug!("Widget id={}, pos=({}, {}), size=({}, {}), clicked={}", id, wx, wy, ww, wh, clicked);
                
                if clicked {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_clear_button_clicked(x, y) {
                            tracing::debug!("Clear button clicked, clearing text");
                            input.clear_text();
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Clear, *id));
                        } else {
                            tracing::debug!("Input clicked, setting cursor from click position");
                            let was_focused = input.is_focused;
                            input.set_focused(true);
                            input.set_cursor_from_click(x, render);
                            input.start_drag_selection(render);
                            input.clear_selection();
                            tracing::debug!("Input cursor set to: {}", input.cursor);
                            self.dirty_widgets.insert(*id);
                            
                            if !was_focused {
                                events.push(Event::new(EventType::Focus, *id));
                            }
                        }
                    } else if w.as_clickable().is_some() {
                        if let Some(btn) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                            btn.is_pressed = true;
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Click, *id));
                        }
                        if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                            let old_checked = checkbox.checked;
                            checkbox.toggle();
                            let new_checked = checkbox.checked;
                            self.dirty_widgets.insert(*id);
                            if old_checked != new_checked {
                                events.push(Event::new(EventType::Change, *id).with_value(new_checked));
                            }
                        }
                        if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                            use crate::operation::clickable::Clickable;
                            let was_expanded = select.is_expanded;
                            let old_index = select.selected_index;
                            tracing::debug!("Select clicked at ({}, {}), was_expanded={}", x, y, was_expanded);
                            select.handle_mouse_click(x, y);
                            tracing::debug!("After click: is_expanded={}", select.is_expanded);
                            self.dirty_widgets.insert(*id);
                            if was_expanded && !select.is_expanded {
                                self.select_just_collapsed = true;
                                if select.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(select.get_selected_value().unwrap_or("")));
                                    tracing::debug!("Select value changed to index {}", select.selected_index);
                                }
                            } else if !was_expanded && select.is_expanded {
                                tracing::debug!("Select expanded");
                            }
                        }
                        if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                            let old_index = radio.selected_index;
                            use crate::operation::clickable::Clickable;
                            if radio.handle_mouse_click(x, y) {
                                self.dirty_widgets.insert(*id);
                                if radio.selected_index != old_index {
                                    events.push(Event::new(EventType::Change, *id).with_value(radio.get_selected_value().unwrap_or("")));
                                    tracing::debug!("Radio value changed to index {}", radio.selected_index);
                                }
                            }
                        }
                        if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                            if let Some(clicked_index) = list.handle_mouse_pressed(x, y) {
                                // List item 被点击，发出带索引和数据的 Click 事件
                                let item_data = list.get_item_display_value(clicked_index);
                                let data_str = item_data.clone().unwrap_or_default();
                                let cloned_any = list.get_item_cloned_any(clicked_index);
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_item(clicked_index, data_str.clone());
                                if let Some(any) = cloned_any {
                                    event = event.with_item_any(any);
                                }
                                events.push(event);

                                // 检测是否点击了模板中的子组件（如带 @click 的 Button）
                                if let Some((handler_name, _, _, _, _)) = list.get_clicked_child(x, y, clicked_index) {
                                    // 子组件被点击，额外发出一个事件，value 中携带子组件的 handler 名
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_item(clicked_index, data_str)
                                        .with_value(handler_name);
                                    if let Some(any) = list.get_item_cloned_any(clicked_index) {
                                        child_event = child_event.with_item_any(any);
                                    }
                                    events.push(child_event);
                                }
                            }
                            self.dirty_widgets.insert(*id);
                        }
                        if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                            if let Some(click_info) = tree.handle_mouse_pressed(x, y) {
                                // Tree 节点被点击，发出带 key 和数据的 Click 事件
                                let mut event = Event::new(EventType::Click, *id)
                                    .with_value(click_info.key.clone())
                                    .with_item_any(tree.get_selected_cloned_any().unwrap_or(Box::new(())));
                                events.push(event);

                                // 如果点击了模板中的子组件（如 @click 的 Button），额外发出事件
                                if let Some(ref handler) = click_info.child_handler {
                                    let mut child_event = Event::new(EventType::Click, *id)
                                        .with_value(handler.clone())
                                        .with_item_any(tree.get_selected_cloned_any().unwrap_or(Box::new(())));
                                    events.push(child_event);
                                }
                            }
                            self.dirty_widgets.insert(*id);
                        }
                    }
                } else {
                    if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                        if input.is_focused {
                            tracing::debug!("Input lost focus");
                            input.set_focused(false);
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Blur, *id));
                        }
                    }
                }
            }
        }
        events
    }

    pub fn handle_mouse_release(&mut self, render: &mut dyn Render) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    if button.is_pressed {
                        button.is_pressed = false;
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        if let Some(selected_text) = input.end_drag_selection() {
                            self.dirty_widgets.insert(*id);
                            events.push(Event::new(EventType::Select, *id).with_value(selected_text));
                        }
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.is_scrolling() {
                        list.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        tree.handle_mouse_released();
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        events
    }

    pub fn handle_mouse_drag(&mut self, x: f32, y: f32, render: &mut dyn Render) -> bool {
        let mut any_dragging = false;
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_dragging {
                        any_dragging = true;
                        if input.update_drag_selection(x, render) {
                            self.dirty_widgets.insert(*id);
                        }
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    if list.is_scrolling() {
                        any_dragging = true;
                        list.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    if tree.is_scrolling() {
                        any_dragging = true;
                        tree.handle_mouse_drag(y);
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
        any_dragging
    }

    pub fn handle_mouse_move(&mut self, x: f32, y: f32) {
        let mut expanded_select_id: Option<u64> = None;
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if select.is_expanded {
                        expanded_select_id = Some(*id);
                        break;
                    }
                }
            }
        }
        
        if let Some(select_id) = expanded_select_id {
            if let Some(widget) = self.widgets.get(&select_id) {
                if let Ok(mut w) = widget.lock() {
                    if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                        use crate::operation::hoverable::Hoverable;
                        let was_hovered = select.is_hovered;
                        let was_hovered_index = select.get_hovered_index();
                        select.handle_mouse_move(x, y);
                        let is_hovered = select.is_hovered;
                        let is_hovered_index = select.get_hovered_index();
                        if was_hovered != is_hovered || was_hovered_index != is_hovered_index {
                            self.dirty_widgets.insert(select_id);
                        }
                    }
                }
            }
            return;
        }
        
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    let was_hovered = input.is_hovered;
                    let (wx, wy) = (input.x, input.y);
                    let (ww, wh) = (input.width, input.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        input.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(button) = w.as_any_mut().downcast_mut::<crate::component::widget::button::Button>() {
                    let was_hovered = button.is_hovered;
                    let (wx, wy) = (button.x, button.y);
                    let (ww, wh) = (button.width, button.height);
                    let is_hovered = !button.is_disabled && x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        button.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(label) = w.as_any_mut().downcast_mut::<crate::component::widget::label::Label>() {
                    let was_hovered = label.is_hovered;
                    let (wx, wy) = (label.x, label.y);
                    let (ww, wh) = (label.width, label.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        label.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(checkbox) = w.as_any_mut().downcast_mut::<crate::component::widget::check_box::CheckBox>() {
                    let was_hovered = checkbox.is_hovered;
                    let (wx, wy) = (checkbox.x, checkbox.y);
                    let (ww, wh) = (checkbox.width, checkbox.height);
                    let is_hovered = x >= wx && x <= wx + ww && y >= wy && y <= wy + wh;
                    
                    if was_hovered != is_hovered {
                        checkbox.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    let was_hovered = select.is_hovered;
                    let display_h = select.wrap_content_height();
                    let is_hovered = x >= select.x && x <= select.x + select.width
                        && y >= select.y && y <= select.y + display_h;
                    if was_hovered != is_hovered {
                        select.is_hovered = is_hovered;
                        self.dirty_widgets.insert(*id);
                    }
                }
                
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    let was_hovered = radio.is_hovered();
                    let was_hovered_index = radio.hovered_index;
                    use crate::operation::hoverable::Hoverable;
                    radio.handle_mouse_move(x, y);
                    if was_hovered != radio.is_hovered() || was_hovered_index != radio.hovered_index {
                        self.dirty_widgets.insert(*id);
                    }
                }

                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let was_hovered = list.is_hovered();
                    let was_hovered_index = list.get_hovered_index();
                    use crate::operation::hoverable::Hoverable;
                    list.handle_mouse_move(x, y);
                    if was_hovered != list.is_hovered() || was_hovered_index != list.get_hovered_index() {
                        self.dirty_widgets.insert(*id);
                    }
                }
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    let was_hovered = tree.is_hovered();
                    use crate::operation::hoverable::Hoverable;
                    tree.handle_mouse_move(x, y);
                    if was_hovered != tree.is_hovered() {
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
    }

    pub fn handle_char_input(&mut self, c: char) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.insert_char(c);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value.clone()));
                        events.push(Event::new(EventType::Change, *id).with_value(value));
                    }
                }
            }
        }
        events
    }

    pub fn handle_key_event(&mut self, key: &str) -> Vec<Event> {
        use winit::keyboard::NamedKey;
        
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        let handled = match key {
                            "Backspace" => {
                                input.backspace();
                                true
                            }
                            "Delete" => {
                                input.delete();
                                true
                            }
                            "ArrowLeft" => {
                                input.move_cursor_left();
                                true
                            }
                            "ArrowRight" => {
                                input.move_cursor_right();
                                true
                            }
                            "Home" => {
                                input.move_cursor_home();
                                true
                            }
                            "End" => {
                                input.move_cursor_end();
                                true
                            }
                            _ => false,
                        };
                        if handled {
                            self.dirty_widgets.insert(*id);
                            let value = input.text.clone();
                            events.push(Event::new(EventType::Input, *id).with_value(value.clone()));
                            events.push(Event::new(EventType::Change, *id).with_value(value));
                        }
                    }
                }
            }
        }
        events
    }

    pub fn update_scroll_offsets(&self, render: &mut dyn Render) {
        for widget in self.widgets.values() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.update_scroll_offset(render);
                    }
                }
            }
        }
    }

    pub fn handle_mouse_wheel(&mut self, x: f32, y: f32, delta_x: f32, delta_y: f32) {
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    let (wx, wy) = (list.x, list.y);
                    let (ww, wh) = (list.width, list.height);
                    if x >= wx && x <= wx + ww && y >= wy && y <= wy + wh {
                        list.scroll_by(delta_y);
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
    }

    pub fn handle_ime_preedit(&mut self, text: Option<String>) {
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused {
                        input.set_ime_preedit(text.clone());
                        self.dirty_widgets.insert(*id);
                    }
                }
            }
        }
    }

    pub fn handle_ime_commit(&mut self, text: &str) -> Vec<Event> {
        let mut events = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(mut w) = widget.lock() {
                if let Some(input) = w.as_any_mut().downcast_mut::<crate::component::widget::input::Input>() {
                    if input.is_focused && !input.is_readonly {
                        input.commit_ime_text(text);
                        self.dirty_widgets.insert(*id);
                        let value = input.text.clone();
                        events.push(Event::new(EventType::Input, *id).with_value(value.clone()));
                        events.push(Event::new(EventType::Change, *id).with_value(value));
                    }
                }
            }
        }
        events
    }

    pub fn get_input_bindings(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();
        for (id, widget) in self.widgets.iter() {
            if let Ok(w) = widget.lock() {
                if let Some(input) = w.as_any().downcast_ref::<crate::component::widget::input::Input>() {
                    if let Some(field_name) = self.reverse_bindings.get(id) {
                        result.push((field_name.clone(), input.text.clone()));
                    }
                }
            }
        }
        result
    }

    pub fn set_select_options(&mut self, widget_id: u64, options: Vec<crate::component::widget::select::SelectOption>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    select.set_options(options.clone());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    radio.set_options(options.clone());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    tracing::debug!("set_select_options called for List with {} options", options.len());
                    list.set_item_count(options.len());
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        false
    }

    /// 为 List 组件设置数据，支持 Vec<基础类型/String/impl FieldGettable>
    pub fn set_list_data<T: crate::component::widget::list::ListItemData + 'static>(&mut self, widget_id: u64, items: Vec<T>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        false
    }

    /// 为 List 组件设置数据（从 View 字段同步，已包装为 ListItemData）
    pub fn set_list_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn crate::component::widget::list::ListItemData>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(list) = w.as_any_mut().downcast_mut::<crate::component::widget::list::List>() {
                    list.set_data_boxed(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        false
    }

    /// 为 Tree 组件设置数据（从 View 字段同步，已包装为 TreeItemData）
    pub fn set_tree_data_any(&mut self, widget_id: u64, items: Vec<Box<dyn std::any::Any + Send + Sync>>) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(tree) = w.as_any_mut().downcast_mut::<crate::component::widget::tree::Tree>() {
                    tree.set_data_any(items);
                    self.dirty_widgets.insert(widget_id);
                    return true;
                }
            }
        }
        false
    }

    pub fn get_select_selected_index(&self, widget_id: u64) -> Option<usize> {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    return Some(select.selected_index);
                }
            }
        }
        None
    }

    pub fn set_select_selected_index(&mut self, widget_id: u64, index: usize) -> bool {
        if let Some(widget_ptr) = self.widgets.get(&widget_id) {
            if let Ok(mut w) = widget_ptr.lock() {
                if let Some(select) = w.as_any_mut().downcast_mut::<crate::component::widget::select::Select>() {
                    if index < select.options.len() {
                        select.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                }
                if let Some(radio) = w.as_any_mut().downcast_mut::<crate::component::widget::radio::RadioGroup>() {
                    if index < radio.options.len() {
                        radio.selected_index = index;
                        self.dirty_widgets.insert(widget_id);
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn get_all_select_states(&self) -> Vec<(u64, usize)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    result.push((*id, select.selected_index));
                }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                    result.push((*id, radio.selected_index));
                }
            }
        }
        result
    }

    pub fn get_all_select_options(&self) -> Vec<(u64, Vec<crate::component::widget::select::SelectOption>)> {
        let mut result = Vec::new();
        for (id, widget_ptr) in &self.widgets {
            if let Ok(w) = widget_ptr.lock() {
                if let Some(select) = w.as_any().downcast_ref::<crate::component::widget::select::Select>() {
                    if !select.options.is_empty() {
                        result.push((*id, select.options.clone()));
                    }
                }
                if let Some(radio) = w.as_any().downcast_ref::<crate::component::widget::radio::RadioGroup>() {
                    if !radio.options.is_empty() {
                        result.push((*id, radio.options.clone()));
                    }
                }
            }
        }
        result
    }

    pub fn get_widget_id_by_binding(&self, field_name: &str) -> Option<u64> {
        self.reverse_bindings.iter()
            .find(|(_, name)| *name == field_name)
            .map(|(id, _)| *id)
    }
}

impl Default for WidgetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn create_widget(component: &Component, layout: &LayoutResult, dpi: f32) -> Option<WidgetPtr> {
    let tag = component.tag.as_str();
    tracing::debug!("Creating widget: {} with layout x={}, y={}, w={}, h={}", 
                    tag, layout.x, layout.y, layout.width, layout.height);
    
    match tag {
        "Button" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut button = crate::component::widget::button::Button::new(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            button.set_font_size(font_size);
            button.border_width = border_width;
            button.border_color = border_color;
            button.border_radius = border_radius.unwrap_or(0.0);
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    button.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    button.hover_border_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("color") {
                    button.hover_text_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Button: text={}, font_size={}, border_width={:?}, border_radius={:?}", 
                text, font_size, border_width, button.border_radius);
            Some(Arc::new(Mutex::new(Box::new(button) as Box<dyn Widget>)))
        }
        "Label" | "Text" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let font_size = get_attr_float(component, "font-size").unwrap_or(14.0);
            let color = get_attr_color(component, "color").unwrap_or(crate::theme::get_theme().label_text_color);
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut label = crate::component::widget::label::Label::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            label.set_font_size(font_size);
            label.set_color(color);
            label.border_width = border_width;
            label.border_color = border_color;
            label.border_radius = border_radius.unwrap_or(0.0);
            
            if let Some(bg_color) = get_attr_color(component, "background-color") {
                label.set_background(bg_color);
            }
            
            if let Some(h_align_str) = get_attr_string(component, "h-align") {
                tracing::debug!("Label h-align: {}", h_align_str);
                match h_align_str.to_lowercase().as_str() {
                    "center" => label.set_h_align(crate::component::widget::label::HAlign::Center),
                    "right" => label.set_h_align(crate::component::widget::label::HAlign::Right),
                    _ => label.set_h_align(crate::component::widget::label::HAlign::Left),
                }
            }
            
            if let Some(v_align_str) = get_attr_string(component, "v-align") {
                tracing::debug!("Label v-align: {}", v_align_str);
                match v_align_str.to_lowercase().as_str() {
                    "center" => label.set_v_align(crate::component::widget::label::VAlign::Center),
                    "bottom" => label.set_v_align(crate::component::widget::label::VAlign::Bottom),
                    _ => label.set_v_align(crate::component::widget::label::VAlign::Top),
                }
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    label.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("color") {
                    label.hover_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Label: text={}, font_size={}, h_align={:?}, v_align={:?}, border_width={:?}, border_radius={:?}", 
                text, font_size, label.h_align, label.v_align, border_width, label.border_radius);
            Some(Arc::new(Mutex::new(Box::new(label) as Box<dyn Widget>)))
        }
        "Input" | "TextInput" => {
            let mut input = crate::component::widget::input::Input::new();
            input.x = layout.x;
            input.y = layout.y;
            input.width = layout.width;
            input.height = layout.height;
            
            if let Some(placeholder) = get_attr_string(component, "placeholder") {
                input.placeholder = placeholder;
            }
            if let Some(value) = get_attr_string(component, "value") {
                input.set_text(&value);
            }
            if let Some(font_size) = get_attr_float(component, "font-size") {
                input.font_size = font_size;
            }
            
            if let Some(prefix_icon) = get_attr_url(component, "prefix-icon") {
                input.prefix_icon = Some(prefix_icon);
            }
            if let Some(width) = get_attr_float(component, "prefix-icon-width") {
                input.prefix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "prefix-icon-height") {
                input.prefix_icon_height = height;
            }
            
            if let Some(suffix_icon) = get_attr_url(component, "suffix-icon") {
                input.suffix_icon = Some(suffix_icon);
            }
            if let Some(width) = get_attr_float(component, "suffix-icon-width") {
                input.suffix_icon_width = width;
            }
            if let Some(height) = get_attr_float(component, "suffix-icon-height") {
                input.suffix_icon_height = height;
            }
            
            if let Some(clearable) = get_attr_bool(component, "clearable") {
                input.is_clearable = clearable;
            }
            if let Some(readonly) = get_attr_bool(component, "readonly") {
                input.is_readonly = readonly;
            }
            
            if let Some(border_width) = get_attr_float(component, "border-width") {
                input.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                input.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                input.border_radius = border_radius;
            }
            
            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    input.hover_bg_color = Some(color.clone());
                }
                if let Some(AttrValue::String(color)) = hover_attrs.get("border-color") {
                    input.hover_border_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Input: placeholder={:?}, prefix_icon={:?}, suffix_icon={:?}, clearable={}, readonly={}, border_width={:?}, border_radius={}", 
                           input.placeholder, input.prefix_icon, input.suffix_icon, input.is_clearable, input.is_readonly, input.border_width, input.border_radius);
            Some(Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)))
        }
        "Image" => {
            let image = crate::component::widget::image::Image::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            tracing::debug!("Created Image");
            Some(Arc::new(Mutex::new(Box::new(image) as Box<dyn Widget>)))
        }
        "VLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::VLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color(component, "background") {
                layout.set_background(bg_color);
            } else if let Some(bg_color) = get_attr_color(component, "background-color") {
                layout.set_background(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            tracing::debug!("Created VLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "HLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::HLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color(component, "background") {
                layout.set_background(bg_color);
            } else if let Some(bg_color) = get_attr_color(component, "background-color") {
                layout.set_background(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            tracing::debug!("Created HLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "BoxLayout" => {
            let mut layout = crate::component::widget::layout::Layout::new(
                crate::component::widget::layout::LayoutType::BoxLayout,
                layout.x, layout.y, layout.width, layout.height
            );
            
            if let Some(bg_color) = get_attr_color(component, "background") {
                layout.set_background(bg_color);
            } else if let Some(bg_color) = get_attr_color(component, "background-color") {
                layout.set_background(bg_color);
            }
            
            if let Some((width, color)) = get_attr_border(component) {
                layout.set_border(width, color);
            }
            
            if let Some(radius) = get_attr_float(component, "border-radius") {
                layout.set_border_radius(radius);
            }
            
            tracing::debug!("Created BoxLayout at ({}, {}) size ({}, {})", layout.x, layout.y, layout.width, layout.height);
            Some(Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)))
        }
        "CheckBox" => {
            let text = get_attr_string(component, "text").unwrap_or_default();
            let checked = get_attr_bool(component, "checked").unwrap_or(false);
            let font_size = get_attr_float(component, "font-size").unwrap_or(16.0);
            let font_family = get_attr_string(component, "font-family").unwrap_or_else(|| "微软雅黑".to_string());
            let font_weight = get_attr_string(component, "font-weight").unwrap_or_else(|| "normal".to_string());
            let size_str = get_attr_string(component, "size").unwrap_or_else(|| "medium".to_string());
            let border_width = get_attr_float(component, "border-width");
            let border_color = get_attr_string(component, "border-color");
            let border_radius = get_attr_float(component, "border-radius");
            
            let mut checkbox = crate::component::widget::check_box::CheckBox::with_size(
                layout.x, layout.y, layout.width, layout.height, &text
            );
            checkbox.checked = checked;
            checkbox.font_size = font_size;
            checkbox.font_family = font_family;
            checkbox.font_weight = font_weight;
            checkbox.size = crate::component::widget::check_box::CheckBoxSize::from_str(&size_str);
            checkbox.border_width = border_width;
            checkbox.border_color = border_color;
            checkbox.border_radius = border_radius.unwrap_or(0.0);
            
            tracing::debug!("Created CheckBox: text={}, checked={}, font_size={}, size={}, border_width={:?}, border_radius={}", 
                text, checked, font_size, size_str, border_width, checkbox.border_radius);
            Some(Arc::new(Mutex::new(Box::new(checkbox) as Box<dyn Widget>)))
        }
        "Select" => {
            let mut select = crate::component::widget::select::Select::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<crate::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                if child.tag.to_lowercase() == "option" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    
                    if !label.is_empty() {
                        options.push(crate::component::widget::select::SelectOption::new(&label, &value));
                        tracing::debug!("Added option: label={}, value={}", label, value);
                    }
                }
            }
            select.set_options(options);

            if let Some(bg_color) = get_attr_color(component, "background-color") {
                select.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                select.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                select.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                select.border_radius = border_radius;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    select.hover_bg_color = Some(color.clone());
                }
            }
            
            tracing::debug!("Created Select at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, select.options.len());
            Some(Arc::new(Mutex::new(Box::new(select) as Box<dyn Widget>)))
        }
        "List" => {
            let mut list = crate::component::widget::list::List::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(item_count) = get_attr_float(component, "item-count") {
                list.set_item_count(item_count as usize);
            } else if let Some(item_count) = get_attr_float(component, "count") {
                list.set_item_count(item_count as usize);
            }

            if let Some(item_height) = get_attr_float(component, "item-height") {
                list.item_height = item_height;
            }

            if let Some(bg_color) = get_attr_color(component, "background-color") {
                tracing::debug!("List background_color set to: {:?}", bg_color);
                list.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                list.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                list.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                list.border_radius = border_radius;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    list.hover_bg_color = Some(color.clone());
                }
            }

            for child in &component.children {
                tracing::debug!("List child tag: {}", child.tag);
                if child.tag == "ListItemLayout" {
                    tracing::debug!("Found ListItemLayout with {} children", child.children.len());
                    if let Some(inner) = child.children.first() {
                        tracing::debug!("Setting inner template: {}", inner.tag);
                        list.set_item_layout_template(inner.clone());
                    } else {
                        list.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created List at ({}, {}) size ({}, {}) with {} items, item_height={}",
                layout.x, layout.y, layout.width, layout.height, list.item_count, list.item_height);
            Some(Arc::new(Mutex::new(Box::new(list) as Box<dyn Widget>)))
        }
        "Tree" => {
            let mut tree = crate::component::widget::tree::Tree::new(
                layout.x, layout.y, layout.width, layout.height
            );

            if let Some(row_height) = get_attr_float(component, "row-height") {
                tree.row_height = row_height;
            }
            if let Some(indent) = get_attr_float(component, "indent-width") {
                tree.indent_width = indent;
            }

            if let Some(bg_color) = get_attr_color(component, "background-color") {
                tree.background_color = Some(bg_color);
            }
            if let Some(border_width) = get_attr_float(component, "border-width") {
                tree.border_width = Some(border_width);
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                tree.border_color = Some(border_color);
            }
            if let Some(border_radius) = get_attr_float(component, "border-radius") {
                tree.border_radius = border_radius;
            }

            if !component.hover_attributes.is_empty() {
                let hover_attrs = &component.hover_attributes;
                if let Some(AttrValue::String(color)) = hover_attrs.get("background-color") {
                    tree.hover_bg_color = Some(color.clone());
                }
            }

            // 从 TreeItemLayout 子节点提取模板
            for child in &component.children {
                if child.tag == "TreeItemLayout" {
                    if let Some(inner) = child.children.first() {
                        tree.set_item_layout_template(inner.clone());
                    } else {
                        tree.set_item_layout_template(child.clone());
                    }
                    break;
                }
            }

            tracing::debug!("Created Tree at ({}, {}) size ({}, {}), row_height={}, indent={}",
                layout.x, layout.y, layout.width, layout.height, tree.row_height, tree.indent_width);
            Some(Arc::new(Mutex::new(Box::new(tree) as Box<dyn Widget>)))
        }
        "Radio" | "RadioGroup" => {
            let mut radio = crate::component::widget::radio::RadioGroup::new(
                layout.x, layout.y, layout.width, layout.height
            );
            
            let mut options: Vec<crate::component::widget::select::SelectOption> = Vec::new();
            for child in &component.children {
                let tag_lower = child.tag.to_lowercase();
                if tag_lower == "option" || tag_lower == "radio" {
                    let label = get_attr_string(child, "label")
                        .or_else(|| get_attr_string(child, "text"))
                        .or_else(|| get_attr_string(child, "value"))
                        .unwrap_or_default();
                    let value = get_attr_string(child, "value")
                        .or_else(|| get_attr_string(child, "key"))
                        .unwrap_or_else(|| label.clone());
                    
                    if !label.is_empty() {
                        options.push(crate::component::widget::select::SelectOption::new(&label, &value));
                        tracing::debug!("Added radio option: label={}, value={}", label, value);
                    }
                }
            }
            radio.set_options(options);

            if let Some(font_size) = get_attr_float(component, "font-size") {
                radio.font_size = font_size;
            }
            if let Some(direction) = get_attr_string(component, "direction") {
                radio.direction = match direction.to_lowercase().as_str() {
                    "vertical" | "v" => crate::component::widget::radio::RadioDirection::Vertical,
                    _ => crate::component::widget::radio::RadioDirection::Horizontal,
                };
            }
            if let Some(item_height) = get_attr_float(component, "item-height") {
                radio.item_height = item_height;
            }
            if let Some(radio_size) = get_attr_float(component, "radio-size") {
                radio.radio_size = radio_size;
            }
            if let Some(spacing) = get_attr_float(component, "spacing") {
                radio.spacing = spacing;
            }
            if let Some(border_color) = get_attr_string(component, "border-color") {
                radio.border_color = Some(border_color);
            }

            tracing::debug!("Created RadioGroup at ({}, {}) size ({}, {}) with {} options", 
                layout.x, layout.y, layout.width, layout.height, radio.options.len());
            Some(Arc::new(Mutex::new(Box::new(radio) as Box<dyn Widget>)))
        }
        _ => {
            tracing::debug!("Unknown widget type: {}, skipping", tag);
            None
        }
    }
}

fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        _ => None,
    }
}

fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, unit)) => {
            match unit {
                Some(u) if u == "hx" => Some(*v),
                Some(u) if u == "dp" => Some(*v * 96.0 / 160.0),
                Some(u) if u == "pt" => Some(*v * 96.0 / 72.0),
                Some(u) if u == "px" => Some(*v),
                _ => Some(*v),
            }
        }
        _ => None,
    }
}

fn get_attr_float_with_dpi(component: &Component, key: &str, _dpi: f32) -> Option<f32> {
    get_attr_float(component, key)
}

fn get_attr_url(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

fn get_attr_bool(component: &Component, key: &str) -> Option<bool> {
    match component.attributes.get(key) {
        Some(AttrValue::Bool(b)) => Some(*b),
        _ => None,
    }
}

fn get_attr_color(component: &Component, key: &str) -> Option<huiyu_gui_ui::style::color::Color> {
    use huiyu_gui_ui::style::color::Color;
    
    match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => parse_color(c),
        Some(AttrValue::String(s)) => parse_color(s.as_str()),
        _ => None,
    }
}

fn get_attr_border(component: &Component) -> Option<(f32, huiyu_gui_ui::style::color::Color)> {
    use huiyu_gui_ui::style::color::Color;
    
    match component.attributes.get("border") {
        Some(AttrValue::Border(width, _style, color)) => {
            let w = match **width {
                AttrValue::Number(n, _) => n,
                _ => return None,
            };
            let c = match &**color {
                AttrValue::Color(c) => parse_color(c),
                AttrValue::String(s) => parse_color(s.as_str()),
                _ => None,
            }?;
            Some((w, c))
        }
        _ => None,
    }
}

pub(crate) fn parse_color(value: &str) -> Option<huiyu_gui_ui::style::color::Color> {
    use huiyu_gui_ui::style::color::Color;
    
    let value = value.trim();
    if value.starts_with('#') {
        let hex = value.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color::rgba(r, g, b, a))
            }
            _ => None,
        }
    } else {
        match value.to_lowercase().as_str() {
            "red" => Some(Color::rgb(255, 0, 0)),
            "green" => Some(Color::rgb(0, 255, 0)),
            "blue" => Some(Color::rgb(0, 0, 255)),
            "white" => Some(Color::rgb(255, 255, 255)),
            "black" => Some(Color::rgb(0, 0, 0)),
            "yellow" => Some(Color::rgb(255, 255, 0)),
            "cyan" => Some(Color::rgb(0, 255, 255)),
            "magenta" => Some(Color::rgb(255, 0, 255)),
            "orange" => Some(Color::rgb(255, 165, 0)),
            "purple" => Some(Color::rgb(128, 0, 128)),
            "pink" => Some(Color::rgb(255, 192, 203)),
            "gray" | "grey" => Some(Color::rgb(128, 128, 128)),
            "lightgray" | "lightgrey" => Some(Color::rgb(192, 192, 192)),
            "darkgray" | "darkgrey" => Some(Color::rgb(64, 64, 64)),
            "brown" => Some(Color::rgb(165, 42, 42)),
            "transparent" => Some(Color::rgba(0, 0, 0, 0)),
            _ => None,
        }
    }
}
