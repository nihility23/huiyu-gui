#[cfg(test)]
mod tests {
    use super::*;

    fn new_splitter() -> Splitter {
        Splitter::new(0.0, 0.0, 600.0, 400.0)
    }

    /// 折叠态必须能经自述钩子搬到新实例。旧的 `get_all_splitter_ratios` 只搬
    /// `boundaries`，于是重建后「几何是折叠的、标志是展开的」——箭头指反，再点一下先展开
    /// 再折回（要两次点击才换态）。
    #[test]
    fn collapse_state_survives_snapshot_restore_roundtrip() {
        let mut s = new_splitter();
        assert!(s.runtime_state_snapshot(&[]).is_none(), "未折叠时不交载荷（避免逐帧白标脏）");

        assert!(s.toggle_collapse(0, CollapseSide::Prev));
        let st = s.runtime_state_snapshot(&[]).expect("折叠后应交出载荷");

        let mut fresh = new_splitter();
        assert_eq!(fresh.collapsed_side(0), None, "前置：新实例由 DSL 烘为未折叠");
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.collapsed_side(0), Some(CollapseSide::Prev), "折叠侧须搬到新实例");
        assert!(
            fresh.collapse_saved.first().copied().flatten().is_some(),
            "折叠前比例快照需一起搬回，否则展开回落到均分而非原位置"
        );
    }

    /// 面板数变化（热重载增删面板）时取交集不越界；子件递归下钻靠 `child_widget_entries`。
    #[test]
    fn restore_clamps_to_new_bar_count_and_exposes_panel_children() {
        let mut s = new_splitter();
        s.toggle_collapse(0, CollapseSide::Next);
        let st = s.runtime_state_snapshot(&[]).unwrap();

        // 单分隔条的新实例回注后仍可正常展开
        let mut fresh = new_splitter();
        fresh.restore_runtime_state(st);
        assert!(fresh.toggle_collapse(0, CollapseSide::Next), "已折叠该侧→再点应展开");
        assert_eq!(fresh.collapsed_side(0), None, "展开后标志需清除");

        let mut built = new_splitter();
        built.build_children(&[comp("Label", 601), comp("List", 602)]);
        let ids: Vec<u64> = built.child_widget_entries().into_iter().map(|(id, _)| id).collect();
        assert!(ids.contains(&601) && ids.contains(&602), "面板子件须交给通用递归，实得 {ids:?}");
    }

    /// 整树重建会新建 Splitter 实例；焦点链须随运行期态回注，否则 Tab/Code 的
    /// `is_focused` 虽已恢复，`handle_char_input` 仍因 `focused_child=None` 断链。
    #[test]
    fn runtime_state_preserves_focused_child_across_rebuild() {
        let mut s = new_splitter();
        s.build_children(&[comp("Input", 701), comp("Tab", 702)]);
        let target = s.children.iter().find(|c| c.id == 702).unwrap().widget.clone();
        s.focused_child = Some(target);
        let st = s.runtime_state_snapshot(&[]).expect("有聚焦子件时必须交出运行期态载荷");

        let mut fresh = new_splitter();
        fresh.build_children(&[comp("Input", 701), comp("Tab", 702)]);
        assert!(fresh.focused_child.is_none());
        fresh.restore_runtime_state(st);
        let restored = fresh.focused_child.as_ref().expect("回注后须恢复 focused_child");
        let expected = &fresh.children.iter().find(|c| c.id == 702).unwrap().widget;
        assert!(std::sync::Arc::ptr_eq(restored, expected), "应挂到新树同 id 子件上");
    }

    #[test]
    fn set_attr_ratio_clamps_to_range() {
        let mut s = new_splitter(); // min=0.1 max=0.9
        s.set_attr("ratio", "0.3");
        assert!((s.split_ratio - 0.3).abs() < 1e-5, "ratio 应写入 0.3，实得 {}", s.split_ratio);
        // 越界向上钳到 max-ratio
        s.set_attr("ratio", "1.5");
        assert!((s.split_ratio - 0.9).abs() < 1e-5);
        // 越界向下钳到 min-ratio
        s.set_attr("ratio", "0.0");
        assert!((s.split_ratio - 0.1).abs() < 1e-5);
    }

    #[test]
    fn set_attr_min_max_reclamps_current_ratio() {
        let mut s = new_splitter();
        s.set_attr("ratio", "0.2");
        assert!((s.split_ratio - 0.2).abs() < 1e-5);
        // 抬高下限到 0.4，当前 0.2 应被重新夹到 0.4
        s.set_attr("min-ratio", "0.4");
        assert!((s.min_ratio - 0.4).abs() < 1e-5);
        assert!((s.split_ratio - 0.4).abs() < 1e-5, "抬低下限后比例应重夹，实得 {}", s.split_ratio);
        // 压低上限到 0.3 与下限 0.4 冲突：维持 min<=max 不变式，max 被抬回不低于 min（=0.4）
        s.set_attr("max-ratio", "0.3");
        assert!((s.max_ratio - 0.4).abs() < 1e-5, "max-ratio 不得低于 min-ratio，实得 {}", s.max_ratio);
    }

    #[test]
    fn set_attr_direction_parses_enum() {
        let mut s = new_splitter();
        assert_eq!(s.direction, SplitDirection::Horizontal);
        s.set_attr("direction", "vertical");
        assert_eq!(s.direction, SplitDirection::Vertical);
        s.set_attr("direction", "h");
        assert_eq!(s.direction, SplitDirection::Horizontal);
    }

    #[test]
    fn set_attr_bar_thickness_via_derive() {
        let mut s = new_splitter();
        s.set_attr("bar-thickness", "8");
        assert!((s.bar_thickness - 8.0).abs() < 1e-5, "bar-thickness 应经派生宏写入，实得 {}", s.bar_thickness);
    }

    #[test]
    fn set_attr_bar_color_overrides_via_derive() {
        let mut s = new_splitter();
        assert!(s.bar_color.is_none(), "默认应为 None（走主题派生）");
        s.set_attr("bar-color", "#ff0000");
        let c = s.bar_color.expect("bar-color 应经派生宏写入");
        assert_eq!((c.red, c.green, c.blue), (255, 0, 0));
    }

    #[test]
    fn set_attr_background_color_overrides_via_derive() {
        let mut s = new_splitter();
        assert!(s.background_color.is_none(), "默认应为 None（走主题派生）");
        s.set_attr("background-color", "#102030");
        let bg = s.background_color.expect("background-color 应经派生宏写入");
        let c = bg.solid_color().expect("应解为纯色");
        assert_eq!((c.red, c.green, c.blue), (16, 32, 48));
    }

    // ==================== S1 容器化 ====================

    fn comp(tag: &str, id: u64) -> Component {
        let mut c = Component::new(tag.to_string());
        c.id = id;
        c
    }

    /// 面板内单子容器的 `padding-*` / `space` / `hidden` 与主布局同口径：
    /// 内容框按四边内缩，hidden 兄弟不占位、也不占 gap。
    #[test]
    fn panel_content_honors_side_padding_space_and_skips_hidden() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64, h: f32) -> Component {
            let mut c = comp("Label", id);
            c.attributes.insert("height".to_string(), px(h));
            c
        }

        let mut hidden = label(502, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = comp("VLayout", 901);
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(501, 20.0));
        v.children.push(hidden);
        v.children.push(label(503, 30.0));

        let mut p0 = comp("SplitterPanel", 900);
        p0.children.push(v);
        let mut p1 = comp("SplitterPanel", 902);
        p1.children.push(comp("Label", 504));

        // 600x400 横分、条厚 4、ratio 0.5 → 面板宽 298
        let mut s = new_splitter();
        s.build_children(&[p0, p1]);

        let rect = |id: u64| {
            let w = s.find_widget_by_id(id).expect("面板子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(501), (10.0, 6.0, 284.0, 20.0), "起点 = padding-left/top，宽扣 padding-right");
        assert_eq!(rect(503).1, 38.0, "6 + 20 + space(12)：hidden 兄弟不占位也不占 gap");
        assert!(s.find_widget_by_id(502).is_none(), "hidden 子件不应建件");
    }

    ///  金标·Splitter：面板内容流（Path A）的容器级 `gravity` 必须生效。
    /// 隐式面板（面板内多子）没有独立 DSL 节点可取，故声明落在 `panel_hosts` 里那份
    /// 宿主属性影子节点上——只拷属性、不拷子树，缺省即「无声明」空节点，等价于回落链末档。
    /// **不适用**项同样在这里钉住：面板自身的分配（`panel_rect` 按 ratio/min-px 切主轴、
    /// 交叉轴恒满幅）没有余量可分布，不属交叉轴语义面，见 `documents/zh/container.md`。
    #[test]
    fn panel_host_gravity_shifts_implicit_flow_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn narrow(id: u64) -> Component {
            let mut c = comp("Label", id);
            c.attributes.insert("width".to_string(), px(100.0));
            c.attributes.insert("height".to_string(), px(20.0));
            c
        }

        // 600x400 横分、条厚 4、ratio 0.5 → 左面板宽 298
        let mut p0 = comp("SplitterPanel", 910);
        p0.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        p0.children.push(narrow(801));
        p0.children.push(narrow(802));
        let mut p1 = comp("SplitterPanel", 911);
        p1.children.push(narrow(803));
        p1.children.push(narrow(804));

        let mut s = new_splitter();
        s.build_children(&[p0, p1]);
        let w = s.find_widget_by_id(801).expect("面板子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 99.0, "宿主 gravity: center ⇒ x = (298-100)/2");

        // 未声明的右面板仍贴面板左缘（零回归，也证明宿主声明不会跨面板串味）。
        let (rx, _ry, _rw, _rh) = s.panel_rect(1);
        let w = s.find_widget_by_id(803).expect("右面板子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, rx, "未声明对齐时贴面板左缘");
    }

    /// 面板子件按 component id 可被拖拽总线寻址（不在主注册表顶层 map），
    /// 且子件落在窗口坐标、折算量恒为 `(0,0)`；未知 id 不命中。
    #[test]
    fn dnd_inner_find_addresses_panel_children_by_id() {
        let mut s = new_splitter();
        s.build_children(&[comp("List", 201), comp("Label", 202)]);
        let (widget, (dx, dy)) = s.dnd_inner_find(202).expect("面板子件应按 id 寻址");
        assert_eq!((dx, dy), (0.0, 0.0), "Splitter 无滚动，折算量应为 0");
        assert!(std::sync::Arc::ptr_eq(
            &widget,
            &s.find_widget_by_id(202).expect("同一子件应按两种途径取到")
        ));
        assert!(s.dnd_inner_find(999).is_none());
    }

    #[test]
    fn build_children_maps_two_implicit_panels_and_relayouts() {
        let mut s = new_splitter(); // 600x400, ratio 0.5, bar 4
        let left = comp("Label", 101);
        let right = comp("Label", 102);
        s.build_children(&[left, right]);
        assert_eq!(s.children.len(), 2, "隐式前两子各占一个面板");
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert!(s.find_widget_by_id(101).is_some());
        assert!(s.find_widget_by_id(102).is_some());
        // 左面板子件位置/宽度应贴合 first_panel_rect
        let (px, py, pw, _) = s.first_panel_rect();
        let w = s.find_widget_by_id(101).unwrap();
        let g = w.lock().unwrap();
        let (wx, wy) = g.get_position();
        let (ww, _) = g.get_size();
        assert!((wx - px).abs() < 0.5 && (wy - py).abs() < 0.5, "子件应铺到面板左上角");
        assert!((ww - pw).abs() < 0.5, "子件宽应铺满面板");
    }

    #[test]
    fn build_children_splitter_panel_tags_map_children_to_panels() {
        let mut s = new_splitter();
        let mut p0 = comp("SplitterPanel", 900);
        p0.children.push(comp("Label", 301));
        let mut p1 = comp("SplitterPanel", 901);
        p1.children.push(comp("Label", 302));
        p1.children.push(comp("Label", 303));
        s.build_children(&[p0, p1]);
        assert_eq!(s.children.len(), 3, "面板内多子件展开全部归同一面板");
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert_eq!(s.children[2].panel, 1);
    }

    #[test]
    fn inner_widget_attr_drillthrough_and_ratio_relayout() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 201), comp("Label", 202)]);
        assert!(s.set_inner_widget_attr(201, "text", "hello"), "已登记子件 id 应穿透命中");
        assert!(!s.set_inner_widget_attr(999, "text", "x"), "未知 id 不应命中");
        // 比例变化后右面板子件随面板矩形重排
        let before = s.find_widget_by_id(202).unwrap().lock().unwrap().get_position().0;
        s.set_attr("ratio", "0.7");
        let after = s.find_widget_by_id(202).unwrap().lock().unwrap().get_position().0;
        assert!(after > before, "比例增大后右面板子件应右移: {} -> {}", before, after);
    }

    // ==================== S2 多面板 / 多条 ====================

    #[test]
    fn build_children_three_implicit_panels_uniform_boundaries() {
        let mut s = new_splitter(); // 600x400
        s.build_children(&[comp("Label", 401), comp("Label", 402), comp("Label", 403)]);
        assert_eq!(s.panel_count, 3, "隐式三子件→三面板");
        assert_eq!(s.boundaries.len(), 2, "三面板两条分隔条");
        // 均分：1/3, 2/3
        assert!((s.boundaries[0] - 1.0 / 3.0).abs() < 1e-4, "首条应均分 {}", s.boundaries[0]);
        assert!((s.boundaries[1] - 2.0 / 3.0).abs() < 1e-4, "末条应均分 {}", s.boundaries[1]);
        assert_eq!(s.default_boundaries, s.boundaries, "默认快照与初始边界一致");
        // 三面板矩形互不重叠且依次递增
        let r0 = s.panel_rect(0); let r1 = s.panel_rect(1); let r2 = s.panel_rect(2);
        assert!(r0.0 < r1.0 && r1.0 < r2.0, "面板应按主轴依次排布");
        assert!(r2.0 + r2.2 <= 600.5, "末面板不超出组件右边界");
        // 每个子件各归一个面板
        assert_eq!(s.children[0].panel, 0);
        assert_eq!(s.children[1].panel, 1);
        assert_eq!(s.children[2].panel, 2);
    }

    #[test]
    fn multi_bar_drag_independent_and_clamped_between_neighbors() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 501), comp("Label", 502), comp("Label", 503)]);
        // 拖第 0 条往很右（超过第 1 条）→ 应被邻条卡住不交叉
        use crate::operation::hoverable::Hoverable;
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        s.handle_mouse_move(590.0, 200.0); // 试图把第 0 条拉到最右
        assert!(s.boundaries[0] < s.boundaries[1], "第 0 条不得越过第 1 条: {:?}", s.boundaries);
        let bar1_after = s.boundaries[1];
        assert!((bar1_after - 2.0 / 3.0).abs() < 1e-4, "拖第 0 条不应连带移动第 1 条");
        // 拖第 1 条往很左（低于第 0 条）→ 应被第 0 条卡住
        s.dragging_bar = Some(1);
        s.handle_mouse_move(5.0, 200.0);
        assert!(s.boundaries[1] > s.boundaries[0], "第 1 条不得越过第 0 条: {:?}", s.boundaries);
    }

    #[test]
    fn double_click_bar_resets_to_default() {
        let mut s = new_splitter();
        s.build_children(&[comp("Label", 601), comp("Label", 602), comp("Label", 603)]);
        // 先把第 0 条拖到明显偏离默认位置（不走双击：手动置位）
        let def0 = s.default_boundaries[0];
        s.boundaries[0] = def0 + 0.15;
        s.split_ratio = s.boundaries[0];
        // 命中第 0 条中心坐标
        let (bx, by, bw, _) = s.bar_rect_at(0);
        let cx = bx + bw / 2.0;
        let cy = by + s.height / 2.0;
        // 第一次按下：起拖
        assert!(s.handle_mouse_click(cx, cy));
        assert!(s.is_dragging);
        // 抬起后立即再按同一位置（未超 350ms）→ 双击复位
        s.handle_mouse_release();
        assert!(s.handle_mouse_click(cx, cy));
        assert!((s.boundaries[0] - def0).abs() < 1e-4, "双击应把第 0 条复位到默认 {}: 实得 {}", def0, s.boundaries[0]);
        assert!(!s.is_dragging, "双击消费后不应处于拖拽态");
    }

    #[test]
    fn panel_min_px_clamps_single_bar_two_panel() {
        // 二面板：给左面板设 min-width=300px（总宽 600），第 0 条不得拉到低于 300px
        let mut s = new_splitter();
        let mut left = comp("Label", 701);
        left.attributes.insert("min-width".to_string(), AttrValue::Number(300.0, Some("px".to_string())));
        s.build_children(&[left, comp("Label", 702)]);
        assert!((s.panel_min_px[0] - 300.0).abs() < 1e-4, "应读到面板 min-width=300");
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        use crate::operation::hoverable::Hoverable;
        s.handle_mouse_move(50.0, 200.0); // 试图拉到 50px
        // min_ratio=0.1(60px) 与 min-width=300px 取更严者 → 不低于 300px 对应比例
        assert!(s.boundaries[0] * 600.0 >= 299.5, "左面板不得小于 min-width 300px: 实得 {}px", s.boundaries[0] * 600.0);
    }

    // ==================== S4 嵌套（横竖混排，拼 L/T 形） ====================

    /// 空操作渲染器：仅满足 `hit_content_child` 的 `&mut dyn Render` 形参（子件分发不实际绘制）。
    struct NoopRender;
    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: Shape) {}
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
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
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

    /// 裁剪探针渲染器：按「图元矩形 ∩ 生效裁剪窗」记录**实际落墨**的像素矩形，
    /// 用于断言面板子件的溢出绘制被裁剪挡住、不会盖到分隔条所在像素列。
    /// 裁剪窗取裁剪栈交集（与 tiny-skia 的 `current_clip` 同口径）。
    struct ClipProbeRender {
        stack: Vec<(f32, f32, f32, f32)>,
        /// (实际落墨矩形, 落墨时是否处于裁剪之下)
        painted: Vec<((f32, f32, f32, f32), bool)>,
    }

    impl ClipProbeRender {
        fn new() -> Self {
            Self { stack: Vec::new(), painted: Vec::new() }
        }

        fn clip_window(&self) -> Option<(f32, f32, f32, f32)> {
            let mut it = self.stack.iter().copied();
            let mut acc = it.next()?;
            for (x, y, w, h) in it {
                let x1 = acc.0.max(x);
                let y1 = acc.1.max(y);
                let x2 = (acc.0 + acc.2).min(x + w);
                let y2 = (acc.1 + acc.3).min(y + h);
                acc = (x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0));
            }
            Some(acc)
        }

        /// 与 clip_window 求交后记下矩形（无裁剪时原样记下）。
        fn record(&mut self, r: (f32, f32, f32, f32)) {
            let under_clip = !self.stack.is_empty();
            let rect = match self.clip_window() {
                Some((cx, cy, cw, ch)) => {
                    let x1 = r.0.max(cx);
                    let y1 = r.1.max(cy);
                    let x2 = (r.0 + r.2).min(cx + cw);
                    let y2 = (r.1 + r.3).min(cy + ch);
                    (x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
                }
                None => r,
            };
            self.painted.push((rect, under_clip));
        }
    }

    impl Render for ClipProbeRender {
        fn draw_shape(&mut self, shape: Shape) {
            // 只关心矩形：单行 Label 的不透明底色即矩形，是盖住分隔条的主因
            if let Shape::Rectangle(sa) = &shape {
                self.record((sa.0.x as f32, sa.0.y as f32, sa.0.width as f32, sa.0.height as f32));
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
            self.stack.push((x as f32, y as f32, width as f32, height as f32));
        }
        fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
            self.stack.push((x, y, width.max(0.0), height.max(0.0)));
        }
        fn pop_clip(&mut self) {
            self.stack.pop();
        }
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

    /// ⑤ 分隔条不得被面板内容覆盖：单行 Label 的底色矩形宽取 `max(控件宽, 实测文本宽+2)`，
    /// 窄面板里必然画越面板右缘；子件若不裁到面板矩形，就会把相邻分隔条整段盖掉
    /// （示例「分隔/分栏」页首帧即见条消失）。
    #[test]
    fn panel_children_are_clipped_and_never_paint_over_bars() {
        let mut s = new_splitter(); // 600x400, ratio 0.5, bar 4 → 第 0 条占像素列 [298,302)
        let long = "面板内单行文本内容会超出面板宽度并把不透明底色一直画到相邻分隔条所在像素列上面去";
        let mk = |id: u64| {
            let mut c = comp("Label", id);
            c.attributes.insert("text".to_string(), AttrValue::String(long.to_string()));
            c.attributes.insert("background-color".to_string(), AttrValue::String("#ffffff".to_string()));
            c
        };
        s.build_children(&[mk(811), mk(812)]);

        let mut probe = ClipProbeRender::new();
        Widget::render(&s, &mut probe);

        // 非空转确认：确有子件落墨发生在裁剪之下，且被裁在左面板右缘（说明原本会溢出）
        let clipped = probe.painted.iter().filter(|(_, c)| *c).count();
        assert!(clipped >= 2, "面板子件应在面板裁剪内绘制（实测 {} 笔）", clipped);
        assert!(
            probe.painted.iter().any(|(r, c)| *c && (r.0 + r.2 - 298.0).abs() < 0.01),
            "左面板子件应因溢出被裁到面板右缘 298（实测 {:?}）",
            probe.painted.iter().filter(|(_, c)| *c).map(|(r, _)| *r).collect::<Vec<_>>()
        );

        // 逐条核对：任一分隔条的像素矩形不得被裁剪下的落墨覆盖
        for i in 0..s.boundaries.len() {
            let (bx, by, bw, bh) = s.bar_rect_at(i);
            // 渲染器按 `Rectangle::new(bx as i32, by as i32, bw as i32, bh as i32)` 落墨
            let (bl, bt) = (bx as i32 as f32, by as i32 as f32);
            let (br, bb) = (bl + bw as i32 as f32, bt + bh as i32 as f32);
            for (idx, (r, clipped)) in probe.painted.iter().enumerate() {
                if !*clipped {
                    continue;
                }
                let overlaps = r.0 < br && r.0 + r.2 > bl && r.1 < bb && r.1 + r.3 > bt;
                assert!(!overlaps, "第 {} 笔裁剪落墨 {:?} 覆盖了第 {} 条分隔条像素列 [{},{})", idx, r, i, bl, br);
            }
        }
    }

    /// 嵌套构件：外层 600x400 水平分栏，左面板放一个纵向 Splitter（内有两个 Label）。
    fn nested_outer() -> Splitter {
        let mut inner = comp("Splitter", 901);
        inner
            .attributes
            .insert("direction".to_string(), AttrValue::String("vertical".to_string()));
        inner.children.push(comp("Label", 911));
        inner.children.push(comp("Label", 912));
        let mut s = new_splitter();
        s.build_children(&[inner, comp("Label", 902)]);
        s
    }

    fn inner_ptr(s: &Splitter) -> WidgetPtr {
        s.find_widget_by_id(901).expect("嵌套 Splitter 应作为面板子件存在")
    }

    /// ① 外层重排必须级联到嵌套 Splitter：嵌套件铺满所属面板，其自身子件再按内层面板落位。
    #[test]
    fn nested_splitter_relayout_cascades_into_panels() {
        let s = nested_outer();
        let (px, py, pw, ph) = s.first_panel_rect();
        let p = inner_ptr(&s);
        let (_ix, iy, iw, ih) = {
            let g = p.lock().unwrap();
            let (wx, wy) = g.get_position();
            let (ww, wh) = g.get_size();
            assert!((wx - px).abs() < 0.5 && (wy - py).abs() < 0.5, "嵌套件应安置到左面板左上角");
            assert!((ww - pw).abs() < 0.5 && (wh - ph).abs() < 0.5, "嵌套件应铺满左面板");
            (wx, wy, ww, wh)
        };
        // 内层纵向均分：下面板子件应落在内层中线（未级联时会停在宿主占位矩形上）
        // 内层子件归内层所有（外层 find_widget_by_id 只搜直接子件），故向内层寻址。
        let bottom_ptr = {
            let g = p.lock().unwrap();
            let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
            inner.find_widget_by_id(912).expect("内层应持有子件 912")
        };
        let bottom = bottom_ptr.lock().unwrap().get_position().1;
        // 期望值 = 内层第 1 面板的矩形顶（中线 + 半个条宽，条占位不归面板）
        let mid = {
            let g = p.lock().unwrap();
            let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
            inner.panel_rect(1).1
        };
        assert!(iy < iy + ih, "内层高应大于 0");
        assert!((bottom - mid).abs() < 1.5, "内层下面板子件应落在内层第 1 面板顶: {} vs {}", bottom, mid);
        assert!(iw > 0.0);
    }

    /// ② 内层条拖拽只改内层边界，外层边界不动；@input/@change 均以**内层子件 id** 冒泡。
    #[test]
    fn nested_bar_drag_adjusts_inner_only() {
        let mut s = nested_outer();
        let outer_before = s.boundaries.clone();
        let (ix, iy, iw, ih) = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            let (x, y) = g.get_position();
            let (w, h) = g.get_size();
            (x, y, w, h)
        };
        let bar_x = ix + iw / 2.0;
        let bar_y = iy + ih / 2.0;
        let mut render = NoopRender;
        assert!(s.hit_content_child(bar_x, bar_y, &mut render), "内层分隔条应由外层按下深钻转发");
        assert!(s.handle_content_drag(bar_x, iy + ih * 0.8, &mut render), "内层拖拽应报告需重绘");
        assert_eq!(s.boundaries, outer_before, "拖内层条不得改动外层边界");
        {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
            assert!(
                (inner.boundaries[0] - 0.8).abs() < 0.02,
                "内层边界应跟手到 0.8，实得 {}",
                inner.boundaries[0]
            );
        }
        let inputs = s.take_pending_events();
        assert!(
            inputs.iter().any(|e| e.event_type == EventType::Input && e.widget_id == 901),
            "内层拖拽应以内层 id 冒泡 @input（实得 {} 条事件）",
            inputs.len()
        );
        s.handle_content_mouse_release(bar_x, bar_y);
        let changes = s.take_pending_events();
        assert!(
            changes.iter().any(|e| e.event_type == EventType::Change && e.widget_id == 901),
            "抬起应以内层 id 冒泡 @change（实得 {} 条事件）",
            changes.len()
        );
        let p = inner_ptr(&s);
        let g = p.lock().unwrap();
        let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
        assert!(!inner.is_dragging, "抬起后内层应退出拖拽态");
    }

    /// 内容宿主（ScrollView）的拖拽转发：`drag_inner_bar` 只喂在拖的内层条，并以**真正拖拽者**
    /// 的子件 id 报告新比例；`is_inner_bar_dragging` 用于维持拖拽态、防提前清除拖拽目标。
    #[test]
    fn drag_inner_bar_drives_nested_bar_only() {
        let mut s = nested_outer();
        let outer_before = s.boundaries.clone();
        let (ix, iy, iw, ih) = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            let (x, y) = g.get_position();
            let (w, h) = g.get_size();
            (x, y, w, h)
        };
        let mut render = NoopRender;
        assert!(s.hit_content_child(ix + iw / 2.0, iy + ih / 2.0, &mut render), "按下应深钻到内层条并起拖");
        assert!(s.is_inner_bar_dragging(), "内层条在拖时宿主应能感知");
        let got = s.drag_inner_bar(ix + iw / 2.0, iy + ih * 0.75);
        let (cid, ratio, changed) = got.expect("在拖时应持续喂给内层");
        assert_eq!(cid, 901, "事件 id 应为真正拖拽者（内层）");
        assert!(changed && (ratio - 0.75).abs() < 0.02, "内层比例应跟手到 0.75，实得 {}", ratio);
        assert_eq!(s.boundaries, outer_before, "拖内层条不得改动外层边界");
        // 内层抬起：宿主代喂的复位路径
        s.handle_content_mouse_release(ix + iw / 2.0, iy + ih * 0.75);
        assert!(!s.is_inner_bar_dragging(), "抬起后内层应退出拖拽态");
        let changes = s.take_pending_events();
        assert!(
            changes.iter().any(|e| e.event_type == EventType::Change && e.widget_id == 901),
            "抬起应以内层 id 冒泡 @change（实得 {} 条事件）",
            changes.len()
        );
    }

    /// 三层嵌套拖拽下钻：外层 → 内层 Splitter → 更深层子件（Tab 页内 Code 滚动条同路径）。
    /// 此前 `handle_content_drag` 的嵌套臂只喂「内层条自身在拖」一种情形，未拖条时不递归下钻，
    /// 导致设计器「外 Splitter → 内 Splitter → Tab → Code」的滚动条拖拽续传永不可达（问题依旧根因）。
    #[test]
    fn nested_drag_drills_into_grandchildren() {
        // 构造：外层水平分栏（左面板=内层纵向 Splitter）；再向内层顶面板塞一个孙层 Splitter(921)
        let mut s = nested_outer();
        // 孙层按内层顶面板矩形流式布好几何（镜像 relayout 级联的产物；直接构造 Widget 绕开 DSL 工厂）
        let (bx, by, bw, bh) = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
            inner.panel_rect(0)
        };
        let mut leaf = Splitter::new(bx, by, bw, bh);
        leaf.direction = SplitDirection::Horizontal;
        let leaf_ptr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(leaf) as Box<dyn Widget>));
        {
            let p = inner_ptr(&s);
            let mut g = p.lock().unwrap();
            let inner = g.as_any_mut().downcast_mut::<Splitter>().unwrap();
            inner.children.push(SplitterChild {
                widget: leaf_ptr.clone(),
                id: 921,
                dsl_id: String::new(),
                tag: "Splitter".to_string(),
                click_handler: None,
                panel: 0,
            });
        }
        // 模拟「按下已深钻命中孙层分隔条并起拖」的续传态（hit_content_child 的 S4 臂同款入口）
        {
            let mut g = leaf_ptr.lock().unwrap();
            let leaf = g.as_any_mut().downcast_mut::<Splitter>().unwrap();
            leaf.is_dragging = true;
            leaf.dragging_bar = Some(0);
        }
        // 拖到孙层 0.8 处（水平方向跟手吃 x）
        let target = bx + bw * 0.8;
        let mut render = NoopRender;
        let changed = s.handle_content_drag(target, by + bh / 2.0, &mut render);
        assert!(changed, "外层拖拽应递归下钻到孙层 Splitter 并报告变化");
        {
            let g = leaf_ptr.lock().unwrap();
            let leaf = g.as_any().downcast_ref::<Splitter>().unwrap();
            assert!(
                (leaf.boundaries[0] - 0.8).abs() < 0.02,
                "孙层边界应跟手到 0.8，实得 {}",
                leaf.boundaries[0]
            );
        }
        let inputs = s.take_pending_events();
        assert!(
            inputs.iter().any(|e| e.event_type == EventType::Input && e.widget_id == 921),
            "孙层拖拽应以孙层 id 冒泡 @input（实得 {} 条事件）",
            inputs.len()
        );
    }

    /// ③ 外层条与内层条各自独立：拖外层只改外层，内层边界与几何保持不变。
    #[test]
    fn outer_and_nested_bars_are_independent() {
        let mut s = nested_outer();
        let inner_before = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            g.as_any().downcast_ref::<Splitter>().unwrap().boundaries.clone()
        };
        // 外层第 0 条中心（竖直、贯穿外层高度），按下 → 向右拖到 0.7
        let (bx, by, bw, bh) = s.bar_rect_at(0);
        assert!(s.handle_mouse_click(bx + bw / 2.0, by + bh / 2.0), "外层条应起拖");
        s.handle_mouse_move(600.0 * 0.7, 200.0);
        assert!((s.boundaries[0] - 0.7).abs() < 0.02, "外层边界应跟手到 0.7，实得 {}", s.boundaries[0]);
        let inner_after = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            g.as_any().downcast_ref::<Splitter>().unwrap().boundaries.clone()
        };
        assert_eq!(inner_before, inner_after, "拖外层条不得改动内层边界");
        // 嵌套件随面板变窄（宽度重新铺满 = 0.7*600 - 半个条宽）
        let (_, _, pw, _) = s.first_panel_rect();
        let iw = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            g.get_size().0
        };
        assert!((iw - pw).abs() < 0.5, "嵌套件宽度应随外层比例变化重新铺满");
    }

    // ==================== S2 补：方向切换重解面板 px 下限 ====================

    fn comp_px(tag: &str, id: u64, min_w: f32, min_h: f32) -> Component {
        let mut c = comp(tag, id);
        c.attributes.insert("min-width".to_string(), AttrValue::Number(min_w, Some("px".to_string())));
        c.attributes.insert("min-height".to_string(), AttrValue::Number(min_h, Some("px".to_string())));
        c
    }

    /// 两个方向的 px 下限都留档，运行期切 `direction` 时按新主轴重投影（S2 登记的边缘缺口）。
    #[test]
    fn direction_switch_reprojects_panel_min_px() {
        let mut s = new_splitter();
        s.build_children(&[comp_px("SplitterPanel", 950, 120.0, 40.0), comp_px("SplitterPanel", 951, 80.0, 60.0)]);
        assert_eq!(s.panel_min_decl, vec![(120.0, 40.0), (80.0, 60.0)], "两方向均应留档");
        assert_eq!(s.panel_min_px, vec![120.0, 80.0], "水平取 min-width");
        s.set_attr("direction", "vertical");
        assert_eq!(s.direction, SplitDirection::Vertical);
        assert_eq!(s.panel_min_px, vec![40.0, 60.0], "切竖向后应改取 min-height");
        s.set_attr("direction", "horizontal");
        assert_eq!(s.panel_min_px, vec![120.0, 80.0], "切回水平应恢复 min-width");
    }

    // ==================== ：嵌套孙件可寻址 + 重建态快照覆盖面板子件 ====================

    /// 嵌套孙件必须能经外层递归寻址（属性推送/绑定回注/状态恢复都靠它）。
    #[test]
    fn nested_grandchild_is_addressable_through_outer() {
        let mut s = nested_outer();
        let sibling = s.find_widget_by_id(911).expect("内层直接子件可寻址");
        let deep = s.find_widget_by_id(912).expect("嵌套孙件应经外层递归寻址");
        assert!(!std::sync::Arc::ptr_eq(&sibling, &deep));
        assert!(s.set_inner_widget_attr(912, "width", "180px"), "属性推送应下钻到嵌套孙件");
        let w = deep.lock().unwrap().get_size().0;
        assert!((w - 180.0).abs() < 0.5, "孙件宽度应被改写为 180，实得 {}", w);
        assert!(!s.set_inner_widget_attr(9999, "width", "1px"), "未知 id 不应命中");
    }

    fn registry_with(s: Splitter, id: u64) -> crate::component::widget::widget_trait::WidgetRegistry {
        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        reg.insert(id, std::sync::Arc::new(std::sync::Mutex::new(Box::new(s) as Box<dyn Widget>)));
        reg
    }

    /// 重建前快照必须递归收集嵌套 Splitter 的边界，且能按内层 id 回注。
    #[test]
    fn splitter_ratio_snapshot_covers_nested_splitters() {
        let mut reg = registry_with(nested_outer(), 900);
        let ids: Vec<u64> = reg.get_all_splitter_ratios().iter().map(|(id, _)| *id).collect();
        assert!(ids.contains(&900), "外层 Splitter 应进快照: {:?}", ids);
        assert!(ids.contains(&901), "嵌套 Splitter 应一并进快照: {:?}", ids);
        assert!(reg.restore_splitter_ratio(901, &[0.7]), "嵌套 Splitter 的边界应可回注");
        assert!(reg.needs_full_render(), "内部子件不在脏区体系内，回注后应要求整帧重绘");
    }

    /// 面板内的可滚子件不在主注册表里，重建前快照与其后回注必须能下钻到它们。
    #[test]
    fn scroll_offsets_cover_panel_children() {
        use crate::component::widget::list::List;
        let mut s = new_splitter();
        s.build_children(&[comp("List", 921), comp("Label", 922)]);
        let list_ptr = s.find_widget_by_id(921).expect("面板内 List 应存在");
        {
            let mut g = list_ptr.lock().unwrap();
            let list = g.as_any_mut().downcast_mut::<List>().expect("应为 List");
            // 先给足数据量，否则回注会被 max_scroll=0 钳成 0（restore 内部按可滚范围夹取）
            list.item_count = 20;
            list.item_height = 30.0;
            list.scroll_offset = 120.0;
        }
        let mut reg = registry_with(s, 930);
        let offs = reg.get_all_scroll_offsets();
        assert!(
            offs.iter().any(|(id, y, _)| *id == 921 && (*y - 120.0).abs() < 0.5),
            "面板内 List 的滚动偏移应被采集: {:?}", offs
        );
        // 回注：清零后经 restore 应能写回（下钻 Splitter 面板子件）
        {
            let mut g = list_ptr.lock().unwrap();
            g.as_any_mut().downcast_mut::<List>().unwrap().scroll_offset = 0.0;
        }
        reg.restore_scroll_offsets(&offs);
        let back = {
            let g = list_ptr.lock().unwrap();
            g.as_any().downcast_ref::<List>().unwrap().scroll_offset
        };
        assert!((back - 120.0).abs() < 0.5, "滚动偏移应回注到面板内 List，实得 {}", back);
    }

    // ==================== 滚动错位回归：宿主平移必须带动面板子件 ====================

    fn rect_of(p: &WidgetPtr) -> (f32, f32, f32, f32) {
        let g = p.lock().unwrap();
        let (x, y) = g.get_position();
        let (w, h) = g.get_size();
        (x, y, w, h)
    }

    /// ScrollView 滚动靠临时 `set_position` 平移内容子件、渲染后复原。Splitter 面板子件按
    /// **绝对坐标**自绘，宿主平移若不下发，内层条与区域文字会留在滚动前的位置（实机 S4 滚动错位）。
    #[test]
    fn set_position_translates_panel_children_and_nested_grandchildren() {
        let mut s = nested_outer();
        let inner = inner_ptr(&s);
        let deep = {
            let g = inner.lock().unwrap();
            g.as_any().downcast_ref::<Splitter>().unwrap().find_widget_by_id(911).expect("内层应持有子件 911")
        };
        let direct = s.find_widget_by_id(902).expect("面板子件 902 应存在");
        let (ix0, iy0, iw0, ih0) = rect_of(&inner);
        let (_, dy0, _, _) = rect_of(&deep);
        let (_, py0, _, _) = rect_of(&direct);

        // 模拟滚动：宿主整体上移 120（只改原点，不改尺寸）
        s.set_position(s.x, s.y - 120.0);
        let (ix1, iy1, iw1, ih1) = rect_of(&inner);
        let (_, dy1, _, _) = rect_of(&deep);
        let (_, py1, _, _) = rect_of(&direct);
        assert!((iy1 - (iy0 - 120.0)).abs() < 0.5, "嵌套件应随宿主上移: {} -> {}", iy0, iy1);
        assert!((dy1 - (dy0 - 120.0)).abs() < 0.5, "嵌套孙件应随宿主上移: {} -> {}", dy0, dy1);
        assert!((py1 - (py0 - 120.0)).abs() < 0.5, "直接子件应随宿主上移: {} -> {}", py0, py1);
        assert!(
            (ix1 - ix0).abs() < 0.5 && (iw1 - iw0).abs() < 0.5 && (ih1 - ih0).abs() < 0.5,
            "平移不得改尺寸与横坐标"
        );

        // 复原（ScrollView 渲染后会把宿主位置还原）：子件须回到原位，不得累积漂移
        s.set_position(s.x, s.y + 120.0);
        let (_, iy2, _, _) = rect_of(&inner);
        let (_, dy2, _, _) = rect_of(&deep);
        let (_, py2, _, _) = rect_of(&direct);
        assert!(
            (iy2 - iy0).abs() < 0.5 && (dy2 - dy0).abs() < 0.5 && (py2 - py0).abs() < 0.5,
            "复原后子件应回原位: 嵌套 {} vs {} / 孙件 {} vs {} / 直接子件 {} vs {}",
            iy2, iy0, dy2, dy0, py2, py0
        );
    }

    /// 宿主尺寸变化等价于面板矩形变化，必须按新几何重排子件，而非仅改自身宽高。
    #[test]
    fn set_size_relayouts_panel_children() {
        let mut s = nested_outer();
        s.set_size(800.0, 400.0);
        let (px, py, pw, ph) = s.panel_rect(1);
        let p = s.find_widget_by_id(902).expect("面板子件 902 应存在");
        let (x, y, w, h) = rect_of(&p);
        assert!(
            (x - px).abs() < 0.5 && (y - py).abs() < 0.5,
            "子件应落到新右面板左上: ({}, {}) vs ({}, {})", x, y, px, py
        );
        assert!(
            (w - pw).abs() < 0.5 && (h - ph).abs() < 0.5,
            "子件应铺满新面板: {}x{} vs {}x{}", w, h, pw, ph
        );
    }

    // ====================  光标形状通道 ====================

    /// 悬停/拖拽分隔条时光标按主轴表态（水平布局=竖直条=col-resize），离开则不表态；
    /// 换向后同一位置应改为 row-resize。形状由已算好的 `hovered_bar`/`dragging_bar` 推导。
    #[test]
    fn bar_hover_and_drag_request_resize_cursor() {
        use crate::operation::cursor::CursorShape;
        use crate::operation::hoverable::Hoverable;
        let mut s = new_splitter(); // 600x400，默认一条居中（x=300）
        s.handle_mouse_move(300.0, 200.0);
        assert_eq!(s.cursor_shape(), Some(CursorShape::ColResize), "悬停竖直条应请求 col-resize");
        s.handle_mouse_move(100.0, 200.0);
        assert_eq!(s.cursor_shape(), None, "离开条后不得表态");
        // 拖拽中（指针甲离条位）仍保持调整形状
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        assert_eq!(s.cursor_shape(), Some(CursorShape::ColResize), "拖拽中应持续表态");
        // 换向：同一拖拽态下水平条→ row-resize
        s.set_direction(SplitDirection::Vertical);
        assert_eq!(s.cursor_shape(), Some(CursorShape::RowResize), "垂直布局应请求 row-resize");
    }

    /// S4 嵌套：内层条被悬停时由外层下钻表态（注册表只见到顶层件，形状取自真正悬停的那层）。
    #[test]
    fn nested_bar_hover_surfaces_through_outer() {
        use crate::operation::cursor::CursorShape;
        use crate::operation::hoverable::Hoverable;
        let mut s = nested_outer(); // 外层水平、左面板内一个垂直 Splitter
        let (ix, iy, iw, ih) = {
            let p = inner_ptr(&s);
            let g = p.lock().unwrap();
            let (x, y) = g.get_position();
            let (w, h) = g.get_size();
            (x, y, w, h)
        };
        s.handle_mouse_move(ix + iw / 2.0, iy + ih / 2.0);
        assert_eq!(
            s.cursor_shape(),
            Some(CursorShape::RowResize),
            "内层纵向条应由外层下钻表态为 row-resize"
        );
        // 落到右面板空白处：内外层均无悬停 → 不表态
        s.handle_mouse_move(500.0, 20.0);
        assert_eq!(s.cursor_shape(), None, "离开所有条后不得表态");
    }

    /// ② 通道闭环：组件自述 → 注册表汇总 → 变化去重（app.rs 据此交窗口应用，
    /// 避免每次鼠标移动都设 OS 光标）。
    #[test]
    fn registry_aggregates_and_dedupes_cursor_shape() {
        use crate::operation::cursor::CursorShape;
        let mut reg = registry_with(new_splitter(), 960);
        reg.handle_mouse_move(300.0, 200.0);
        assert_eq!(reg.cursor_shape(), Some(CursorShape::ColResize), "悬停条时光标意图应为 col-resize");
        assert_eq!(reg.take_cursor_change(), Some(CursorShape::ColResize), "意图变化应上报一次");
        assert_eq!(reg.take_cursor_change(), None, "同一意图不得重复上报");
        reg.handle_mouse_move(100.0, 200.0);
        assert_eq!(reg.cursor_shape(), None, "离开条后应无表态");
        assert_eq!(reg.take_cursor_change(), Some(CursorShape::Default), "回落应上报一次默认光标");
        assert_eq!(reg.take_cursor_change(), None, "回落也只上报一次");
    }

    // ====================  面板折叠（条上按钮） ====================

    /// ③：取第 `i` 条 `side` 侧折叠按钮的中心点。命中与绘制同源（都读 `collapse_rect`），
    /// 故测试按 API 反算点位即等价于用户真看见的那个按钮——**每次几何变了都要重新取**。
    fn collapse_center(s: &Splitter, i: usize, side: CollapseSide) -> (f32, f32) {
        let (rx, ry, rw, rh) = s.collapse_rect(i, side);
        (rx + rw / 2.0, ry + rh / 2.0)
    }

    /// ③：折叠按钮**先于**分隔条命中（按钮贴在条上，不先判则永远被当成起拖），
    /// 折叠行程绕过 `min-ratio`（那对约束只管拖拽），展开回到折叠前快照。
    #[test]
    fn collapse_button_takes_precedence_and_clamps_past_min_ratio() {
        use crate::operation::clickable::Clickable;
        let mut s = new_splitter(); // 600x400，一条居中（x=300），min-ratio=0.1
        s.collapsible = true;
        let (cx, cy) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx, cy), "折叠按钮应消费按下");
        assert!(!s.is_dragging, "点折叠按钮不得进入拖拽态");
        assert!(
            s.boundaries[0] < s.min_ratio,
            "折叠应把条压到 min-ratio 以下（左面板归零），实得 {}",
            s.boundaries[0]
        );
        let expect = (s.bar_thickness / 2.0) / s.width;
        assert!((s.boundaries[0] - expect).abs() < 1e-4, "折叠位置应=半个条厚比例，实得 {}", s.boundaries[0]);
        assert!(s.panel_rect(0).2 < 1.0, "折叠后左面板宽应≈0，实得 {}", s.panel_rect(0).2);
        assert_eq!(s.collapsed_side(0), Some(CollapseSide::Prev));
        let frac = s.take_collapse_change().expect("折叠应登记一条待发的 @change");
        assert!((frac - s.boundaries[0]).abs() < 1e-6, "待发比例应与几何一致");
        assert!(s.take_collapse_change().is_none(), "取走后不得重复登记");
        // 同侧再点 → 展开，回到折叠前的 0.5（按钮已随条移动，须按新几何重新取点）
        let (cx2, cy2) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx2, cy2));
        assert!((s.boundaries[0] - 0.5).abs() < 1e-4, "展开应回到快照 0.5，实得 {}", s.boundaries[0]);
        assert_eq!(s.collapsed_side(0), None);
        assert!(s.take_collapse_change().is_some(), "展开同样要发 @change");
    }

    /// ③：折叠的下限是**面板自己的** `min-width`/`min-height`（px），不是全局比例约束——
    /// 收起后左面板恰好停在 120px，既没被压没，也没被 min-ratio 拦住更远的行程。
    #[test]
    fn collapse_respects_panel_min_px() {
        use crate::operation::clickable::Clickable;
        let mut s = new_splitter();
        s.build_children(&[
            comp_px("SplitterPanel", 950, 120.0, 40.0),
            comp_px("SplitterPanel", 951, 80.0, 60.0),
        ]);
        s.collapsible = true;
        let (cx, cy) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx, cy));
        let expect = (120.0 + s.bar_thickness / 2.0) / 600.0;
        assert!((s.boundaries[0] - expect).abs() < 1e-3, "折叠应停在 min-width 120px 处，实得 {}", s.boundaries[0]);
        assert!((s.panel_rect(0).2 - 120.0).abs() < 1.0, "左面板宽应恰为 min-width，实得 {}", s.panel_rect(0).2);
        // 按钮随条一起移动，仍可点回展开
        let (cx2, cy2) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx2, cy2));
        assert!((s.boundaries[0] - 0.5).abs() < 1e-4, "展开应回到 0.5，实得 {}", s.boundaries[0]);
    }

    /// ③：点折叠按钮**不留双击记录**——否则「按条 → 点按钮 → 再按条」会被判成双击复位，
    /// 用户只是想展开后再拖一次。
    #[test]
    fn collapse_clicks_do_not_feed_double_click_reset() {
        use crate::operation::clickable::Clickable;
        let mut s = new_splitter();
        s.collapsible = true;
        s.boundaries[0] = 0.7;
        s.split_ratio = 0.7;
        let (bx, by, bw, _) = s.bar_rect_at(0);
        // 条中段（既不在 Prev 也不在 Next 按钮的 y 区间内）
        let (barx, bary) = (bx + bw / 2.0, by + s.height / 2.0);
        assert!(s.handle_mouse_click(barx, bary), "按条应起拖");
        assert!(s.is_dragging);
        s.handle_mouse_release();
        // 中间折叠 + 展开各一次，每次都应抹掉双击记录
        let (cx, cy) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx, cy));
        let (cx2, cy2) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx2, cy2));
        assert!((s.boundaries[0] - 0.7).abs() < 1e-4, "展开应回到折叠前的 0.7，实得 {}", s.boundaries[0]);
        // 再按同一条：若按钮污染了记录，这里 350ms 内会被判成双击并复位到 0.5
        assert!(s.handle_mouse_click(barx, bary));
        assert!(s.is_dragging, "按钮点击不得污染双击判定，此处应重新起拖");
        assert!((s.boundaries[0] - 0.7).abs() < 1e-4, "不得被双击复位，实得 {}", s.boundaries[0]);
    }

    /// ③：已折叠的条被用户拖走 = 主动展开，折叠标志随之清除（否则箭头与几何不一致、指反）。
    #[test]
    fn dragging_collapsed_bar_clears_collapse_flag() {
        use crate::operation::clickable::Clickable;
        use crate::operation::cursor::CursorShape;
        use crate::operation::hoverable::Hoverable;
        let mut s = new_splitter();
        s.collapsible = true;
        let (cx, cy) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx, cy));
        assert_eq!(s.collapsed_side(0), Some(CollapseSide::Prev));
        // 起拖该条并拖走（宿主口径：按下条即进入拖拽态，此处直接置位模拟）
        s.is_dragging = true;
        s.dragging_bar = Some(0);
        s.handle_mouse_move(300.0, 200.0);
        assert_eq!(s.collapsed_side(0), None, "拖走折叠条应清除折叠标志");
        assert!(s.boundaries[0] >= s.min_ratio, "拖拽行程重新受 min-ratio 约束，实得 {}", s.boundaries[0]);
        assert_eq!(s.cursor_shape(), Some(CursorShape::ColResize), "拖拽中应表态 resize 而非按钮的 pointer");
    }

    /// ③：`collapsible` 默认关——未开启时按钮不占命中区，条上那一点照旧起拖；
    /// 开启（DSL 静态字面量经派生宏绑定）后同一位置改由折叠按钮消费。
    #[test]
    fn collapsible_defaults_off_and_binds_via_derive() {
        use crate::operation::clickable::Clickable;
        let mut s = new_splitter();
        assert!(!s.collapsible, "默认应为关闭");
        let (cx, cy) = collapse_center(&s, 0, CollapseSide::Prev);
        assert!(s.handle_mouse_click(cx, cy), "未开启时该点应落到条上起拖");
        assert!(s.is_dragging);
        assert_eq!(s.collapsed_side(0), None);
        s.handle_mouse_release();
        s.set_attr("collapsible", "true");
        assert!(s.collapsible, "collapsible 应经派生宏绑定");
        s.handle_mouse_click(cx, cy);
        assert!(!s.is_dragging, "开启后同一点位应被折叠按钮消费而非起拖");
        assert_eq!(s.collapsed_side(0), Some(CollapseSide::Prev));
    }

    ///  设计器三面板：`boundaries` 声明 + 第二条 Next 箭头把右栏（无 min-width）
    /// 压到 0 宽完全隐藏，再点恢复原比例——编辑页「属性/大纲停靠栏」折叠语义的回归锚。
    #[test]
    fn three_panel_collapse_hides_right_panel_and_restores() {
        use crate::operation::clickable::Clickable;
        use huiyu_gui_ui::tree::tokenizer::AttrValue;
        let mut s = new_splitter(); // 600x400
        let mut p0 = comp("SplitterPanel", 910);
        p0.attributes.insert("min-width".to_string(), AttrValue::String("160px".to_string()));
        let mut p1 = comp("SplitterPanel", 911);
        p1.attributes.insert("min-width".to_string(), AttrValue::String("320px".to_string()));
        let p2 = comp("SplitterPanel", 912); // 右栏不声明 min-width：可压到 0
        s.build_children(&[p0, p1, p2]);
        s.set_boundaries(&[0.24, 0.80]);
        s.collapsible = true;
        // 第二条 Next 侧：收起右栏
        let (cx, cy) = collapse_center(&s, 1, CollapseSide::Next);
        assert!(s.handle_mouse_click(cx, cy), "第二条 Next 折叠按钮应消费按下");
        let r2 = s.panel_rect(2);
        assert!(r2.2 < 1.0, "右栏应被压到 0 宽，实得 {}", r2.2);
        assert_eq!(s.collapsed_side(1), Some(CollapseSide::Next));
        assert!(s.take_collapse_change().is_some(), "折叠应登记 @change");
        // 再点（条已随折叠移动，按新几何重新取点）→ 恢复
        let (cx2, cy2) = collapse_center(&s, 1, CollapseSide::Next);
        assert!(s.handle_mouse_click(cx2, cy2));
        assert!((s.boundaries[1] - 0.80).abs() < 1e-3, "展开应回到快照 0.80，实得 {}", s.boundaries[1]);
        assert_eq!(s.collapsed_side(1), None);
        assert!(s.panel_rect(2).2 > 1.0, "右栏应恢复宽度");
    }

    /// ③ S4 嵌套：内层条上的折叠按钮由内层消费，但事件源 id 只有外层持有
    /// `@change` 须以**内层子件 id** 冒泡，且外层几何不受牵连。
    #[test]
    fn nested_collapse_bubbles_change_with_inner_id() {
        let mut s = nested_outer();
        let p = inner_ptr(&s);
        let (cx, cy) = {
            let mut g = p.lock().unwrap();
            let inner = g.as_any_mut().downcast_mut::<Splitter>().unwrap();
            inner.collapsible = true;
            collapse_center(inner, 0, CollapseSide::Prev)
        };
        let mut render = NoopRender;
        assert!(s.hit_content_child(cx, cy, &mut render), "按下应深钻命中内层折叠按钮");
        let evs = s.take_pending_events();
        assert!(
            evs.iter().any(|e| e.event_type == EventType::Change && e.widget_id == 901),
            "内层折叠应以内层 id 冒泡 @change（实得 {} 条）",
            evs.len()
        );
        assert!((s.boundaries[0] - 0.5).abs() < 1e-6, "内层折叠不得改动外层边界");
        {
            let g = p.lock().unwrap();
            let inner = g.as_any().downcast_ref::<Splitter>().unwrap();
            assert_eq!(inner.collapsed_side(0), Some(CollapseSide::Prev), "内层应记下折叠侧");
            assert!(!inner.is_dragging, "点按钮不得让内层进入拖拽态");
        }
    }

    /// 交互下钻补漏回归：SplitterPanel 内的 Tree 必须被 `hit_content_child` 分派到展开/折叠臂。
    /// 缺该分支时点击落末尾 Label 兜底被吞、树「点不开」——正是设计器项目树复现的功能缺陷；
    /// 而每帧 present 风暴会掩盖此缺失（风暴杀掉后缺陷才暴露），故用本确定性测试锁死分派路径。
    #[test]
    fn panel_tree_click_dispatches_to_expand_and_bubbles() {
        use crate::component::widget::tree::{AnyTreeItemData, Tree, TreeItemData};

        let mut s = new_splitter(); // 600x400 横分栏 ratio 0.5 → 左面板约 298 宽
        s.build_children(&[comp("Tree", 3301), comp("Label", 3302)]);

        // 灌入「一个父节点 + 一个子节点」：初始折叠 → 仅 1 行可见（父节点）。
        let wp = s.find_widget_by_id(3301).expect("Tree 应作为面板子件存在");
        let (tx, ty) = wp.lock().unwrap().get_position();
        let row_h = wp.lock().unwrap().as_any().downcast_ref::<Tree>().expect("子件应为 Tree").row_height;
        {
            let mut g = wp.lock().unwrap();
            let t = g.as_any_mut().downcast_mut::<Tree>().unwrap();
            let child: Box<dyn TreeItemData> = Box::new("A1".to_string());
            let root_a = AnyTreeItemData::new_with_children(Box::new("A".to_string()), vec![child]);
            t.set_data_from_items(vec![Box::new(root_a) as Box<dyn TreeItemData>]);
        }

        // 折叠态：子节点行（row 1）不可命中（visible_count==1）。
        assert!(
            wp.lock().unwrap().as_any().downcast_ref::<Tree>().unwrap()
                .get_clicked_node_info(tx + 40.0, ty + row_h * 1.5)
                .is_none(),
            "折叠时子节点尚未展开，row 1 不应命中"
        );

        // 点击 row 0（父节点行）→ 应经 Tree 臂展开并冒泡 @click。
        let mut render = NoopRender;
        assert!(
            s.hit_content_child(tx + 40.0, ty + row_h * 0.5, &mut render),
            "点击应命中 Tree 子件"
        );
        let evs = s.take_pending_events();
        assert!(
            evs.iter().any(|e| e.event_type == EventType::Click
                && e.widget_id == 3301
                && e.item_index == Some(0)),
            "Tree 父节点点击应以子件 id 冒泡 @click(row 0)（实得 {} 条）",
            evs.len()
        );

        // 展开生效：子节点行现可命中（visible_count==2）——「树能点开」的功能性证据。
        {
            let g = wp.lock().unwrap();
            let t = g.as_any().downcast_ref::<Tree>().unwrap();
            assert!(
                t.get_clicked_node_info(tx + 40.0, ty + row_h * 1.5).is_some(),
                "点击后父节点应展开，子节点 row 1 现可命中"
            );
            assert_eq!(t.get_selected_key().as_deref(), Some("A"), "点击应选中父节点 A");
        }
    }

    /// 只读运行日志框（readonly TextArea）在 SplitterPanel 内必须能鼠标框选并保留选区。
    /// 回归：此前 `hit_content_child` 的 `&& !ta.is_readonly` 把只读框挡在选区入口之外，
    /// 导致设计器运行控制台看得见日志却「框选不了、复制不了」（readonly 只应拦编辑，不拦选取）。
    #[test]
    fn panel_readonly_textarea_drag_selects_text() {
        use crate::component::widget::textarea::TextArea;

        let mut s = new_splitter();
        s.build_children(&[comp("TextArea", 3401), comp("Label", 3402)]);
        let wp = s.find_widget_by_id(3401).expect("TextArea 应作为面板子件存在");
        let (text_x, text_y) = {
            let mut g = wp.lock().unwrap();
            let ta = g.as_any_mut().downcast_mut::<TextArea>().unwrap();
            ta.is_readonly = true;
            ta.set_text("Hello, world!");
            let bw = ta.border_width.unwrap_or(1.0);
            (ta.x + ta.padding_left + bw, ta.y + ta.padding_top + bw + ta.font_size * ta.line_height * 0.5)
        };
        let mut render = NoopRender;
        let x0 = text_x + 2.0;
        let x1 = text_x + 48.0;
        assert!(s.hit_content_child(x0, text_y, &mut render));
        assert!(s.has_active_content_drag(), "只读 TextArea 按下后应登记拖拽态");
        assert!(s.handle_content_drag(x1, text_y, &mut render));
        s.handle_content_mouse_release(x1, text_y);
        let sel = wp.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().get_selected_text();
        assert!(sel.as_deref().is_some_and(|t| !t.is_empty()), "拖选后应保留非空选区，实得 {sel:?}");
        assert_eq!(wp.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "Hello, world!", "readonly 不得改动文本");
    }

    /// 嵌套 Code 双击选词：Splitter 把双击转发到面板内 Code，回报 @cursorchange/@select。
    /// 回归：设计器编辑区为 Splitter→Tab→Code 两层嵌套，双击链此前缺 Splitter 转发臂。
    #[test]
    fn splitter_forwards_dbclick_to_code_word_selection() {
        use crate::component::widget::code::Code;

        let mut s = new_splitter();
        s.build_children(&[comp("Code", 3501)]);
        let wp = s.find_widget_by_id(3501).expect("Code 应作为面板子件存在");
        let (click_x, click_y) = {
            let mut g = wp.lock().unwrap();
            let code = g.as_any_mut().downcast_mut::<Code>().unwrap();
            code.readonly = false;
            code.line_height = 21.0;
            code.set_text("pub fn greet() {}");
            code.render(&mut NoopRender); // 捕获缓存等宽几何
            let (cx, cy) = code.get_position();
            // gutter_w = 1*8 + 14 = 22；内容起点 +4；"greet" 在列 7..12
            (cx + 22.0 + 4.0 + 9.5 * 8.0, cy + 10.0)
        };
        let evs = s.handle_content_dbclick(click_x, click_y);
        assert!(evs.iter().any(|e| e.event_type == EventType::CursorChange
            && e.widget_id == 3501 && e.value.as_ref().and_then(|v| v.as_str()) == Some("0:12")),
            "应回报光标到词尾，实得 {evs:?}");
        assert!(evs.iter().any(|e| e.event_type == EventType::Select
            && e.widget_id == 3501 && e.value.as_ref().and_then(|v| v.as_str()) == Some("greet")),
            "应回报选中词，实得 {evs:?}");
    }

    /// SplitterPanel 内 Code 鼠标拖选必须跟手扩展选区、抬起保留非空选区并冒泡 @select，
    /// 供「运行选中」执行选中区域的 SQL。
    #[test]
    fn splitter_panel_code_drag_selects_text() {
        use crate::component::widget::code::Code;
        use huiyu_gui_graphics::render::Render;

        let mut s = new_splitter();
        s.build_children(&[comp("Code", 3561)]);
        let wp = s.find_widget_by_id(3561).expect("Code 应作为面板子件存在");
        let mut render = NoopRender;
        let (x0, x1, y) = {
            let mut g = wp.lock().unwrap();
            let code = g.as_any_mut().downcast_mut::<Code>().unwrap();
            code.readonly = false;
            code.set_text("SELECT VERSION();");
            code.render(&mut render);
            let char_w = render.get_text_width_font("0", code.font_size, &code.font_family, false, false);
            let digits = code.text.split('\n').count().max(1).to_string().len() as f32;
            let gutter = if code.show_line_numbers { digits * char_w + code.font_size } else { 0.0 };
            let (cx, cy) = code.get_position();
            (cx + gutter + 4.0 + 1.0 * char_w, cx + gutter + 4.0 + 16.0 * char_w, cy + 10.0)
        };
        assert!(s.hit_content_child(x0, y, &mut render), "按下应命中 Code");
        assert!(s.has_active_content_drag(), "Code 起拖后应登记拖拽态");
        assert!(s.handle_content_drag(x1, y, &mut render), "拖动应扩展选区");
        s.handle_content_mouse_release(x1, y);
        let evs = s.take_pending_events();
        assert!(evs.iter().any(|e| e.event_type == EventType::Select
            && e.widget_id == 3561
            && e.value.as_ref().and_then(|v| v.as_str()).is_some_and(|t| !t.is_empty())),
            "抬起应冒泡非空 @select，实得 {evs:?}");
        let sel = wp.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().get_selected_text();
        assert!(sel.as_deref().is_some_and(|t| !t.is_empty()), "拖选后应保留非空选区，实得 {sel:?}");
    }

    /// 0.1.16 回归：SplitterPanel 内的 Code 点击必须聚焦并登记为聚焦子件，
    /// 否则字符/按键沿 Splitter→Code 下钻链断掉（实机「不能编辑 SQL」）。
    #[test]
    fn splitter_panel_code_press_focuses_for_editing() {
        use crate::component::widget::code::Code;

        let mut s = new_splitter();
        s.build_children(&[comp("Code", 3551)]);
        let wp = s.find_widget_by_id(3551).expect("Code 应作为面板子件存在");
        {
            let mut g = wp.lock().unwrap();
            let code = g.as_any_mut().downcast_mut::<Code>().unwrap();
            code.readonly = false;
            code.set_text("SELECT 1;");
        }
        let (cx, cy) = {
            let g = wp.lock().unwrap();
            let code = g.as_any().downcast_ref::<Code>().unwrap();
            (code.x + 32.0, code.y + 10.0)
        };
        let mut render = NoopRender;
        assert!(s.hit_content_child(cx, cy, &mut render));
        assert!(wp.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().is_focused);
        assert!(s.has_focused_input(), "Splitter 必须登记 Code 为聚焦输入件以接收字符");
        assert!(s.handle_char_input('X'), "字符应能下钻到面板内 Code");
        assert!(wp.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().text.contains('X'));
    }

    /// 通用悬浮说明：Splitter 面板内 Code 开启 `code-hover-hints` 后，移动经宿主下钻命中
    /// 注入的说明；离开矩形或关闭开关即收起。默认关闭时零浮层、不标脏。
    #[test]
    fn splitter_panel_code_hover_hints_drill_and_dismiss() {
        use crate::component::widget::code::Code;

        use huiyu_gui_graphics::render::Render;

        let mut s = new_splitter();
        s.build_children(&[comp("Code", 3577)]);
        let wp = s.find_widget_by_id(3577).expect("Code 应作为面板子件存在");
        let mut render = NoopRender;
        let (hx, hy) = {
            let mut g = wp.lock().unwrap();
            let code = g.as_any_mut().downcast_mut::<Code>().unwrap();
            code.set_attr("code-hover-hints", "true");
            code.set_hover_hints([("devices", vec!["id INT", "name TEXT"])]);
            code.set_text("SELECT devices FROM main");
            code.render(&mut render);
            let char_w = render.get_text_width_font("0", code.font_size, &code.font_family, false, false);
            let digits = code.text.split('\n').count().max(1).to_string().len() as f32;
            let gutter = if code.show_line_numbers { digits * char_w + code.font_size } else { 0.0 };
            (code.x + gutter + 4.0 + 10.0 * char_w, code.y + 10.0)
        };
        assert!(s.handle_content_code_hover(hx, hy), "命中注入词应产生说明卡跃变");
        assert!(wp.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().is_hover_open());
        assert!(s.handle_content_code_hover(-1.0, -1.0), "移出 Code 应收起说明卡");
        assert!(!wp.lock().unwrap().as_any().downcast_ref::<Code>().unwrap().is_hover_open());

        wp.lock().unwrap().as_any_mut().downcast_mut::<Code>().unwrap()
            .set_attr("code-hover-hints", "false");
        assert!(!s.handle_content_code_hover(hx, hy), "关闭开关后不应再显示");
    }

    /// advice #44：面板内 Select 点击应展开并冒泡 Overlay 注册/注销与 @change，
    /// 且 `find_widget_by_id` 能反查内层指针供 `overlay_inner_sources` 登记（请求方法/类型下拉）。
    #[test]
    fn splitter_panel_select_expands_and_bubbles_overlay() {
        use crate::component::widget::scrollview::InnerSelectOverlayReq;
        use crate::component::widget::select::Select;

        let mut sel = comp("Select", 4401);
        sel.attributes.insert("width".into(), AttrValue::Number(116.0, Some("px".into())));
        sel.attributes.insert("height".into(), AttrValue::Number(36.0, Some("px".into())));
        for (label, value) in [("GET", "GET"), ("POST", "POST")] {
            let mut opt = comp("Option", 0);
            opt.attributes.insert("label".into(), AttrValue::String(label.into()));
            opt.attributes.insert("value".into(), AttrValue::String(value.into()));
            sel.children.push(opt);
        }
        let mut s = new_splitter();
        s.build_children(&[sel]);
        s.viewport_width = 600.0;
        s.viewport_height = 400.0;
        let ptr = s.find_widget_by_id(4401).expect("面板内 Select 应可达");
        {
            let mut g = ptr.lock().unwrap();
            let select = g.as_any_mut().downcast_mut::<Select>().unwrap();
            select.set_position(100.0, 100.0);
            select.set_size(116.0, 36.0);
        }
        let (x, y) = (158.0, 118.0);
        assert!(s.hit_content_child(x, y, &mut NoopRender));
        assert!(ptr.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded);
        assert!(matches!(s.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]));
        assert!(s.find_widget_by_id(4401).is_some());

        // 再次点击主体收起 → 注销 Overlay
        assert!(s.hit_content_child(x, y, &mut NoopRender));
        assert!(!ptr.lock().unwrap().as_any().downcast_ref::<Select>().unwrap().is_expanded);
        assert!(matches!(s.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Unregister(4401)]));
    }

    /// advice #49：Splitter→Tab 嵌套链路须把页内 Select 的 Overlay 请求冒泡到面板宿主，
    /// 否则 Body/Auth 类型下拉虽展开箭头，浮层却不注册、不可见。
    #[test]
    fn splitter_bubbles_tab_page_select_overlay() {
        use crate::component::widget::scrollview::InnerSelectOverlayReq;
        use crate::component::widget::select::Select;
        use crate::component::widget::tab::TabControl;

        let mut sel = comp("Select", 4901);
        sel.attributes.insert("width".into(), AttrValue::Number(160.0, Some("px".into())));
        sel.attributes.insert("height".into(), AttrValue::Number(32.0, Some("px".into())));
        for (label, value) in [("none", "none"), ("JSON", "json")] {
            let mut opt = comp("Option", 0);
            opt.attributes.insert("label".into(), AttrValue::String(label.into()));
            opt.attributes.insert("value".into(), AttrValue::String(value.into()));
            sel.children.push(opt);
        }
        let mut tab_comp = comp("Tab", 4900);
        tab_comp.attributes.insert("tab-height".into(), AttrValue::Number(36.0, Some("px".into())));
        let mut s = new_splitter();
        s.viewport_width = 600.0;
        s.viewport_height = 400.0;
        s.build_children(&[tab_comp]);
        let tab_ptr = s.find_widget_by_id(4900).expect("Tab 应可达");
        let (x, y) = {
            let mut g = tab_ptr.lock().unwrap();
            let tab = g.as_any_mut().downcast_mut::<TabControl>().unwrap();
            tab.viewport_width = 600.0;
            tab.viewport_height = 400.0;
            tab.add_page_with_template("Body", sel);
            let (cx, cy, _, _) = tab.content_rect();
            let sel_ptr = tab.find_widget_by_id(4901).expect("页内 Select 应可达");
            {
                let mut sg = sel_ptr.lock().unwrap();
                let select = sg.as_any_mut().downcast_mut::<Select>().unwrap();
                select.set_position(cx + 10.0, cy + 10.0);
                select.set_size(160.0, 32.0);
            }
            (cx + 90.0, cy + 26.0)
        };
        assert!(s.hit_content_child(x, y, &mut NoopRender));
        assert!(matches!(s.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]));
        // advice #51：Overlay 命中链须能从 Splitter 反查到 Tab 页内 Select 指针
        assert!(s.find_widget_by_id(4901).is_some(), "Splitter 应下钻 Tab 页内 Select");
    }

    /// 局部脏区：条悬停态跃变只自述旧/新条带（约 1px 宽 × 整条高），不是整个 Splitter 矩形；
    /// 取走后再次询问为 `None`，避免同一区域在连续帧重复提交。
    #[test]
    fn hover_bar_records_only_strip_dirty_region() {
        use crate::operation::hoverable::Hoverable;

        let mut s = new_splitter();
        let (bx, by, bw, bh) = s.bar_rect_at(0);
        assert!(s.dirty_region_hint().is_none(), "未悬停时不应有任何局部脏区");

        s.handle_mouse_move(bx + bw / 2.0, by + bh / 2.0);
        assert_eq!(s.hovered_bar, Some(0));
        let rects = s.dirty_region_hint().expect("悬停跃变应给出局部脏区");
        assert_eq!(rects.len(), 1, "旧态无条无需重绘，只需提交新悬停条带");
        assert_eq!(rects[0], s.bar_hit_region(0));
        for &(_, _, w, h) in &rects {
            assert!(w <= bw + 8.0, "条脏区宽度应局限于条带附近，实得 {w}");
            assert!((h - (bh + 8.0)).abs() < 0.01, "条脏区高度应覆盖整条，实得 {h}");
        }
        assert!(s.dirty_region_hint().is_none(), "局部脏区应一次性取走");
    }

    /// 拖拽改变所有面板几何与子件位置，必须退回 `None` 走完整重绘，并清空悬停/动画残留脏区。
    #[test]
    fn dragging_disables_partial_dirty_hint() {
        use crate::operation::clickable::Clickable;
        use crate::operation::hoverable::Hoverable;

        let mut s = new_splitter();
        let (bx, by, bw, bh) = s.bar_rect_at(0);
        s.handle_mouse_move(bx + bw / 2.0, by + bh / 2.0);
        assert!(s.dirty_region_hint().is_some());
        s.anim_dirty_rects.borrow_mut().push((10.0, 10.0, 20.0, 20.0));

        assert!(s.handle_mouse_click(bx + bw / 2.0, by + bh / 2.0));
        assert!(s.is_dragging);
        assert!(s.dirty_region_hint().is_none(), "拖拽帧不得走局部提交");
        assert!(s.hover_dirty_rects.borrow().is_empty(), "拖拽应清空悬停残留");
        assert!(s.anim_dirty_rects.borrow().is_empty(), "拖拽应清空动画残留");
    }

    /// 抬起只返回真实复位了按下态的子件盒；未按下时抬起不应登记任何脏区。
    #[test]
    fn mouse_release_returns_only_changed_child_rect() {
        use crate::component::widget::button::Button;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut btn_comp = Component::new("Button".to_string());
        btn_comp.id = 8701;
        btn_comp.attributes.insert("id".to_string(), AttrValue::String("btn".to_string()));
        let mut s = new_splitter();
        s.build_children(&[btn_comp]);
        let ptr = s.find_widget_by_id(8701).expect("Button 应可达");
        {
            let mut g = ptr.lock().unwrap();
            let btn = g.as_any_mut().downcast_mut::<Button>().unwrap();
            btn.set_position(20.0, 20.0);
            btn.set_size(120.0, 36.0);
            btn.is_pressed = true;
        }
        let rects = s.handle_content_mouse_release(80.0, 38.0);
        assert_eq!(rects, vec![(20.0, 20.0, 120.0, 36.0)], "仅复位了按下态的子件盒应入脏区");
        assert!(s.handle_content_mouse_release(80.0, 38.0).is_empty(), "重复抬起无状态变化，不应再落脏");
    }

    /// 面板内 Table 的 Tooltip/列宽拖拽/表头换序需宿主下钻与 DnD 能力上报闭环。
    #[test]
    fn panel_table_hover_resize_and_dnd_caps_drill_through_splitter() {
        use crate::component::widget::table::{Table, TableColumn};
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut tc = Component::new("Table".to_string());
        tc.id = 8801;
        tc.attributes.insert("id".to_string(), AttrValue::String("ctl_result_table".to_string()));
        tc.attributes.insert("draggable".to_string(), AttrValue::Bool(true));
        tc.attributes.insert("column-resizable".to_string(), AttrValue::Bool(true));
        let mut s = new_splitter();
        s.build_children(&[tc]);
        assert!(
            s.content_dnd_caps.contains(&(8801, true, true)),
            "面板内 Table 应上报 draggable 与自身落点能力（表头换序 DnD 坐标命中）"
        );
        let ptr = s.find_widget_by_id(8801).expect("Table 应可达");
        {
            let mut g = ptr.lock().unwrap();
            let t = g.as_any_mut().downcast_mut::<Table>().unwrap();
            t.set_position(0.0, 0.0);
            t.set_size(300.0, 200.0);
            t.set_header_height(30.0);
            t.set_columns(vec![TableColumn::new("value", "value", 100.0)]);
            t.set_data(vec![1i32]);
        }
        // hover 下钻：进入数据行应使 Table 悬停态变化，供 Tooltip 自绘
        assert!(s.handle_content_table_hover(20.0, 45.0), "面板内 Table hover 应被下钻");
        assert!(!s.handle_content_table_hover(20.0, 45.0), "同一悬停格不应重复标脏");
        // 列右缘按下进入调宽拖拽态，活动拖拽判定应覆盖 Table
        let mut render = NoopRender;
        assert!(s.hit_content_child(100.0, 15.0, &mut render), "表头列右缘应命中面板内 Table");
        assert!(s.has_active_content_drag(), "Table 列宽拖拽应计入宿主活动拖拽");
        assert!(s.handle_content_drag(160.0, 15.0, &mut render), "列宽拖拽应随鼠标移动续传");
        let width = ptr.lock().unwrap()
            .as_any().downcast_ref::<Table>().unwrap().columns()[0].width;
        assert!((width - 160.0).abs() < 1.0, "列宽应随拖拽增长，实得 {width}");
        let rects = s.handle_content_mouse_release(160.0, 15.0);
        assert!(!rects.is_empty(), "抬起复位应登记脏区");
        assert!(!s.has_active_content_drag(), "抬起后不得残留拖拽态");
        // 通用双击：面板内 Table 须回报 row,col，供业务层复制/编辑
        let dbl = s.handle_content_dbclick(20.0, 45.0);
        assert!(
            dbl.iter().any(|e| e.event_type == EventType::DoubleClick
                && e.value.as_ref().is_some_and(|v| v.to_string() == "0,0")),
            "面板内 Table 双击应回报 0,0，实得 {dbl:?}"
        );
    }
}
