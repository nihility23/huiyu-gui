#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_new_defaults() {
        let d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.trigger_mode, "click");
        assert_eq!(d.placement, "bottom");
        assert!(d.hide_on_click);
        assert!(!d.split);
        assert!(!d.is_disabled);
        assert_eq!(d.size, "default");
        assert!(d.items.is_empty());
        assert!(!d.is_expanded);
    }

    #[test]
    fn dropdown_trigger_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.trigger(), DropdownTrigger::Click);

        d.trigger_mode = "hover".to_string();
        assert_eq!(d.trigger(), DropdownTrigger::Hover);

        d.trigger_mode = "HOVER".to_string();
        assert_eq!(d.trigger(), DropdownTrigger::Hover);
    }

    #[test]
    fn dropdown_placement_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.placement_enum(), DropdownPlacement::Bottom);

        d.placement = "top-start".to_string();
        assert_eq!(d.placement_enum(), DropdownPlacement::TopStart);

        d.placement = "bottom_end".to_string();
        assert_eq!(d.placement_enum(), DropdownPlacement::BottomEnd);
    }

    #[test]
    fn dropdown_size_enum_parsing() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.size_enum(), DropdownSize::Default);

        d.size = "large".to_string();
        assert_eq!(d.size_enum(), DropdownSize::Large);
        assert_eq!(d.size_enum().height(), 40.0);

        d.size = "small".to_string();
        assert_eq!(d.size_enum(), DropdownSize::Small);
        assert_eq!(d.size_enum().height(), 24.0);
    }

    #[test]
    fn dropdown_add_and_set_items() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item 1"));
        d.add_item(ContextMenuItem::leaf("Item 2"));
        d.add_separator();
        assert_eq!(d.item_count(), 3);

        d.set_items(vec![ContextMenuItem::leaf("Only")]);
        assert_eq!(d.item_count(), 1);
    }

    #[test]
    fn dropdown_show_hide_toggle() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        assert!(!d.is_expanded());
        d.show();
        assert!(d.is_expanded());
        assert_eq!(d.take_pending_visible_change(), Some(true));

        d.hide();
        assert!(!d.is_expanded());
        assert_eq!(d.take_pending_visible_change(), Some(false));

        d.toggle();
        assert!(d.is_expanded());
        d.toggle();
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_disabled_cannot_show() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.is_disabled = true;
        d.show();
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_empty_items_cannot_show() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.show();
        assert!(!d.is_expanded());
    }

    /// 缺陷 B 护栏：Dropdown 与 Select 同为布局驱动宿主，整树重建的回注只拾回展开态，
    /// 不得把上一帧快照的旧坐标盖回去（那会让位置永久冻结、缩窗后掉出窗外）。
    #[test]
    fn dropdown_reinjection_keeps_layout_position() {
        use crate::component::widget::widget_trait::{RuntimeState, Widget};

        let mut old = Dropdown::new(3072.0, 900.0, 160.0, 32.0);
        old.add_item(ContextMenuItem::leaf("Item"));
        old.is_expanded = true;
        let snap: RuntimeState = old
            .runtime_state_snapshot(&[])
            .expect("Dropdown 作为浮层宿主必须认领运行期态");

        // 新实例 = 缩窗后按当期布局重新定位的实例
        let mut fresh = Dropdown::new(2650.0, 900.0, 160.0, 32.0);
        fresh.add_item(ContextMenuItem::leaf("Item"));
        fresh.restore_runtime_state(snap);
        assert!(fresh.is_expanded, "回注后必须保持展开");
        assert_eq!(
            (fresh.x, fresh.y),
            (2650.0, 900.0),
            "位置必须沿用当期布局算出的新坐标，不被旧快照冻结"
        );
    }

    #[test]
    fn dropdown_click_trigger_toggles_expanded() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        // 点击触发器区域
        assert!(d.handle_mouse_click(50.0, 16.0));
        assert!(d.is_expanded());

        // 再次点击触发器区域
        assert!(d.handle_mouse_click(50.0, 16.0));
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_click_disabled_returns_false() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.is_disabled = true;

        assert!(!d.handle_mouse_click(50.0, 16.0));
        assert!(!d.is_expanded());
    }

    #[test]
    fn dropdown_split_mode_main_click_does_not_expand() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.split = true;

        // 点击主按钮区域（左侧）
        let result = d.handle_mouse_click(30.0, 16.0);
        assert!(!result); // 返回 false 让事件冒泡派发 @click
        assert!(!d.is_expanded()); // 不展开
    }

    #[test]
    fn dropdown_split_mode_arrow_click_expands() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));
        d.split = true;

        // 点击箭头区域（右侧）
        let result = d.handle_mouse_click(90.0, 16.0);
        assert!(result);
        assert!(d.is_expanded());
    }

    /// 缺口 E 回归钉子：`split_main_hit` 必须与 `handle_mouse_click` 的主/箭头分支**同源**。
    ///
    /// 转发腿（注册表主表臂、ScrollView 内部件臂）都只看 `handle_mouse_click` 的返回值，
    /// 而主按钮区是刻意返回 `false` 的 ⇒ 靠这条判据补派 `@click`。两处口径一旦漂移，
    /// 症状就是「按钮点得亮（is_pressed）但 @click 静默不回调」。
    #[test]
    fn dropdown_split_main_hit_matches_click_branch() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("Item"));

        // 非 split：整条触发器都是「展开区」，一律不算主按钮命中
        assert!(!d.split_main_hit(10.0, 16.0));

        d.split = true;
        // 主区（宽 = 100 − 32×0.4 = 87.2）
        assert!(d.split_main_hit(10.0, 16.0));
        assert!(d.split_main_hit(86.0, 16.0));
        // 箭头区（右侧 12.8）
        assert!(!d.split_main_hit(90.0, 16.0));
        // 触发器外（下方 / 右侧）
        assert!(!d.split_main_hit(10.0, 40.0));
        assert!(!d.split_main_hit(140.0, 16.0));

        // 同源校验：主区这点上 handle_mouse_click 返回 false、不展开，判据须同步为 true
        assert!(!d.handle_mouse_click(86.0, 16.0));
        assert!(!d.is_expanded());
        assert!(d.split_main_hit(86.0, 16.0));
        // 反过来：箭头区这点上 handle_mouse_click 展开并返回 true，判据须为 false（不补派 @click）
        assert!(d.handle_mouse_click(90.0, 16.0));
        assert!(d.is_expanded());
        assert!(!d.split_main_hit(90.0, 16.0));

        // 禁用：不展开也不回调，两条路径一起收紧
        d.is_disabled = true;
        assert!(!d.split_main_hit(10.0, 16.0));
        assert!(!d.handle_mouse_click(10.0, 16.0));
    }

    #[test]
    fn dropdown_panel_geometry() {
        let mut d = Dropdown::new(10.0, 20.0, 100.0, 32.0);
        d.add_item(ContextMenuItem::leaf("A"));
        d.add_item(ContextMenuItem::leaf("B"));
        d.add_item(ContextMenuItem::separator());
        d.add_item(ContextMenuItem::leaf("C"));

        // 面板高度 = 3 * ITEM_H + 1 * SEP_H + 2 * PANEL_PAD_Y
        let expected_h = 3.0 * 32.0 + 9.0 + 2.0 * 4.0;
        let (_, _, pw, ph) = d.panel_rect();
        assert_eq!(pw, 100.0);
        assert!((ph - expected_h).abs() < 0.01);
    }

    #[test]
    fn dropdown_bindable_widget_set_bound_attr() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);

        assert!(d.set_bound_attr("trigger", "hover"));
        assert_eq!(d.trigger_mode, "hover");

        assert!(d.set_bound_attr("placement", "top-start"));
        assert_eq!(d.placement, "top-start");

        assert!(d.set_bound_attr("hide-on-click", "false"));
        assert!(!d.hide_on_click);

        assert!(d.set_bound_attr("split", "true"));
        assert!(d.split);

        assert!(d.set_bound_attr("disabled", "true"));
        assert!(d.is_disabled);

        assert!(d.set_bound_attr("size", "large"));
        assert_eq!(d.size, "large");

        assert!(d.set_bound_attr("label", "操作"));
        assert_eq!(d.label, "操作");

        assert!(d.show_trigger, "默认仍绘制触发器，保持既有组件行为");
        assert!(d.set_bound_attr("show-trigger", "false"));
        assert!(!d.show_trigger, "隐藏触发器只影响绘制，不改变菜单能力");
        d.is_disabled = false;
        d.add_item(ContextMenuItem::leaf("测试项"));
        d.show();
        assert!(d.is_expanded, "隐藏触发器后仍可展开菜单");
    }

    #[test]
    fn dropdown_is_interactive() {
        let d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert!(d.is_interactive());
    }

    #[test]
    fn dropdown_name_field() {
        let mut d = Dropdown::new(0.0, 0.0, 100.0, 32.0);
        assert_eq!(d.name, "");

        // 通过 set_bound_attr 设置 name（BindableWidget 派生宏自动生成）
        assert!(d.set_bound_attr("name", "my_dropdown"));
        assert_eq!(d.name, "my_dropdown");
    }

    // =====  余项（X1 贴屏 / X2 面板滚动）=====

    /// `n` 项菜单，使用独立 command 字段。
    fn dropdown_with_items(n: usize) -> Dropdown {
        let mut d = Dropdown::new(20.0, 40.0, 120.0, 32.0);
        d.set_items((0..n).map(|i| {
            let mut it = ContextMenuItem::leaf(format!("item{}", i));
            it.command = Some(format!("cmd{}", i));
            it
        }).collect());
        d
    }

    /// 只记录「裁剪窗口 + 文本条数」的探针渲染器：钉住 Overlay 的绘制口径，不需要真像素。
    #[derive(Default)]
    struct DrawProbe {
        clips: Vec<(i32, i32, u32, u32)>,
        texts: usize,
        shapes: usize,
    }

    impl Render for DrawProbe {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes += 1;
            if let Shape::Text(_) = shape {
                self.texts += 1;
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
            self.clips.push((x, y, width, height));
        }
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    ///  回归钉子：面板**绘制高必须等于命中矩形高**。
    ///
    /// 旧实现在 render_fn 里另按 `items` 全量算高（12 项 = 392px），命中侧用的却是 8 项钳制高
    /// （264px），第 9 项起「画得出来点不进去」；且没有任何滚动偏移参与绘制。
    #[test]
    fn dropdown_panel_draw_height_equals_hit_height() {
        let mut d = dropdown_with_items(12);
        d.viewport = (800.0, 600.0);
        d.show();
        let entry = d.create_overlay_entry(7);
        let (px, py, pw, ph) = d.panel_rect();

        let mut probe = DrawProbe::default();
        (entry.render_fn)(&mut probe);

        assert_eq!(probe.clips.len(), 1, "面板内容应恰好套一层裁剪窗口");
        let (cx, cy, cw, ch) = probe.clips[0];
        assert_eq!((cx, cy), (px as i32, py as i32), "裁剪窗口左上角即面板矩形");
        assert_eq!(cw as f32, pw);
        assert_eq!(ch as f32, ph, "绘制裁剪高 == 命中矩形高（绘制/命中同源）");
        assert_eq!(ph, d.panel_visible_height(), "面板高须是钳制后的可见高");
        // 可见 8 行 + 第 9 行露出的 4px 余量（与 Select 同口径的边界宽容，超出部分被裁剪窗口切掉）；
        // 关键是**不再按 12 行全量绘制**——旧实现在这里画 12 行、命中矩形只有 8 行。
        assert!(
            probe.texts <= Dropdown::MAX_DROPDOWN_ROWS + 1,
            "只该画可见窗口内的行，实得 {} 行",
            probe.texts
        );
        assert!(d.panel_needs_scroll(), "12 项内容超出 8 行 ⇒ 该可滚动");
    }

    /// 收起态快照（Overlay 条目尚未注销时）不得画任何东西。
    #[test]
    fn dropdown_collapsed_overlay_draws_nothing() {
        let d = dropdown_with_items(3);
        let entry = d.create_overlay_entry(7);
        let mut probe = DrawProbe::default();
        (entry.render_fn)(&mut probe);
        assert_eq!(probe.shapes, 0, "未展开的条目不该绘制任何图形");
    }

    /// 滚动后绘制与命中同步位移 —— 滚两行后首行指向第 3 项，滚到底后末行指向第 12 项。
    /// 旧实现里第 9–12 项无论怎么滚都点不进去。
    #[test]
    fn dropdown_scrolled_click_maps_to_visible_row() {
        let mut d = dropdown_with_items(12);
        d.viewport = (800.0, 600.0);
        d.show();
        let (px, py, _pw, ph) = d.panel_rect();

        // 未滚动：面板首行 = items[0]（hide_on_click 默认 true ⇒ 这次点击顺带收起）
        assert!(d.handle_mouse_click(px + 5.0, py + Dropdown::PANEL_PAD_Y + 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd0".to_string()));
        assert!(!d.is_expanded);

        // 重新展开须回到顶部，再滚两行 ⇒ 面板首行该指向 items[2]
        d.show();
        assert_eq!(d.panel_scroll_value(), 0.0, "展开须回到顶部");
        assert!(d.scroll_panel_by(2.0 * Dropdown::ITEM_H));
        assert!(d.handle_mouse_click(px + 5.0, py + Dropdown::PANEL_PAD_Y + 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd2".to_string()), "滚两行后首行 = 第 3 项");

        // 滚到底：钳制高内的末行该命中最后一项（旧实现里这一行根本不存在于命中矩形）
        d.show();
        assert!(d.scroll_panel_by(d.panel_scroll_max()));
        assert!(d.handle_mouse_click(px + 5.0, py + ph - Dropdown::PANEL_PAD_Y - 1.0));
        assert_eq!(d.take_pending_command(), Some("cmd11".to_string()), "滚到底后末行 = 第 12 项");
    }

    /// 视口注入后的贴屏行为（纵向翻转、纵向夹取、横向左右移），以及 `(0,0)` 退回一期几何。
    #[test]
    fn dropdown_panel_rect_adheres_to_viewport() {
        let mut d = dropdown_with_items(8);
        let ph = d.panel_visible_height();
        assert_eq!(ph, 8.0 * Dropdown::ITEM_H + 2.0 * Dropdown::PANEL_PAD_Y);
        d.y = 540.0;

        // 未注入视口 ⇒ 逐字退回一期行为（正下方，越界不管），既有单测与早期帧不受影响
        d.viewport = (0.0, 0.0);
        assert_eq!(d.panel_rect().1, 540.0 + 32.0 + 2.0);

        // 注入 800×600 ⇒ 下方放不下（574 + 264 > 600）⇒ 翻到触发器上方
        d.viewport = (800.0, 600.0);
        assert_eq!(d.panel_rect().1, 540.0 - ph - 2.0);

        // 上下都放不下（窗口只有 100 高）⇒ 夹进可视区（退化到边距值，绝不越界为负）
        d.viewport = (800.0, 100.0);
        let clamped_y = d.panel_rect().1;
        assert!((clamped_y - Dropdown::VIEWPORT_MARGIN).abs() < 0.01, "夹取后 y = {clamped_y}");

        // 横向：右缘越界 ⇒ 左移留边距；左缘越界 ⇒ 右移留边距
        d.viewport = (800.0, 600.0);
        d.x = 760.0;
        assert_eq!(d.panel_rect().0, 800.0 - 120.0 - Dropdown::VIEWPORT_MARGIN);
        d.x = -30.0;
        assert_eq!(d.panel_rect().0, Dropdown::VIEWPORT_MARGIN);
    }

    /// 滚动判据按**高度**而非项数（分割线只占 `SEP_H`），且越界偏移会被夹回并同步共享原子。
    #[test]
    fn dropdown_scroll_need_is_height_based() {
        let mut d = dropdown_with_items(8);
        assert!(!d.panel_needs_scroll(), "刚好 8 行不必滚动");
        assert_eq!(d.panel_scroll_max(), 0.0);
        assert!(!d.scroll_panel_by(30.0), "无可滚内容时不该位移");

        let mut d = dropdown_with_items(12);
        assert!(d.panel_needs_scroll());
        assert!(d.panel_scroll_max() > 0.0);
        // 运行期 `set_items` 缩小内容后旧偏移会越界 ⇒ 夹回上限并写回共享原子
        d.panel_scroll = 999.0;
        d.clamp_panel_scroll();
        assert_eq!(d.panel_scroll, d.panel_scroll_max());
        assert_eq!((d.panel_scroll * 100.0) as i32, d.panel_scroll_shared.load(Ordering::Relaxed));
    }

    /// `panel_hit_rect` 是内容坐标系（注册表/ScrollView 转发进来的鼠标 y 已加回 `scroll_offset`），
    /// `panel_rect` 是屏幕坐标系（Overlay 绘制）。顶层未滚动时两者相同。
    #[test]
    fn dropdown_hit_rect_offsets_by_scroll() {
        let mut d = dropdown_with_items(4);
        d.viewport = (800.0, 600.0);
        assert_eq!(d.panel_hit_rect(), d.panel_rect(), "scroll_offset=0 时两矩形逐字相同");
        d.scroll_offset = 60.0;
        let (px, py, pw, ph) = d.panel_rect();
        assert_eq!(d.panel_hit_rect(), (px, py + 60.0, pw, ph), "命中矩形须折算回内容坐标");
    }
}
