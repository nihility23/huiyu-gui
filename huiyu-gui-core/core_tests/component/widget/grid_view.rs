#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    /// 渲染探针：只记录矩形与文本，用于断「本帧真的只遍历了可视区间」。
    struct CellProbe {
        rects: Vec<(i32, i32, i32, i32)>,
        texts: Vec<(i32, i32, String)>,
    }

    impl CellProbe {
        fn new() -> Self {
            Self { rects: Vec::new(), texts: Vec::new() }
        }

        fn has_rect(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
            self.rects.contains(&(x, y, w, h))
        }
    }

    impl huiyu_gui_graphics::render::Render for CellProbe {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(ShapeAttr(rect, _)) => self.rects.push((rect.x, rect.y, rect.width, rect.height)),
                Shape::Text(ShapeAttr(text, _)) => self.texts.push((text.x, text.y, text.content)),
                _ => {}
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

    /// 4 列 / 单元 100×50 / 无间距的 12 格样本。
    fn grid() -> GridView {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_data(vec!["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"].into_iter().map(String::from).collect());
        g
    }

    /// 列数：显式 `columns` 优先；自动档按 `min-cell-width` 反推；任何非法输入都退化成 1 列
    /// （返 0 会让基座给空区间 ⇒ 整块不画，是最难排查的形状）。
    #[test]
    fn column_count_never_zero_and_prefers_explicit() {
        let g = grid();
        assert_eq!(g.column_count(), 4, "显式 columns 说了算");
        assert_eq!(g.cell_w(), 100.0);

        let mut g = GridView::new(0.0, 0.0, 500.0, 200.0);
        g.min_cell_width = 120.0;
        g.cell_gap = 10.0;
        // n 列要占 `n*120 + (n-1)*10`：4 列 = 510 > 500 放不下 ⇒ 只认 3 列（3*120+2*10 = 380）
        assert_eq!(g.column_count(), 3, "n = floor((500+10)/(120+10)) = 3");
        assert!(g.cell_w() >= 1.0, "均分后不得出现零宽");

        for width in [0.0, -10.0, f32::NAN, f32::INFINITY] {
            let mut g = GridView::new(0.0, 0.0, width, 100.0);
            g.min_cell_width = 120.0;
            assert_eq!(g.column_count(), 1, "非法宽度必须退化成单列而不是 0 列");
        }
    }

    /// 判据 1：一万单元只遍历屏幕上那几行。断的是**遍历次数**（区间长度）与**落盘绘制数**，
    /// 而不是只断区间——区间对了但循环没用它，等于虚拟化没生效。
    #[test]
    fn ten_thousand_cells_only_walk_the_visible_range() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(10_000);
        assert_eq!(g.row_count(), 2_500);
        assert_eq!(g.content_height(), 2_500.0 * 50.0);

        let rows = g.visible_cells();
        // 视口 100 / 行步进 50 ⇒ 可视 2 行 + 1 缓冲行上界，折算单元数远小于一万
        assert!(
            (rows.len() as f64) < 4.0 * 4.0,
            "可视区间应收窄到个位数行，实际单元数 {}",
            rows.len()
        );

        let mut probe = CellProbe::new();
        g.render(&mut probe);
        // 每个单元恰好一格底纹 ⇒ 矩形数（含铺底 + 外框 + 可能的滑块）必须是一百的量级，不可能是万级
        assert!(
            probe.rects.len() < 64,
            "一帧画出的矩形数 {} 说明区间没起作用",
            probe.rects.len()
        );
        assert_eq!(probe.texts.len(), rows.len(), "落屏文本数应等于遍历到的单元数");
    }

    ///  的**对外读数口**：`virtual_stats()` 与 [`GridView::visible_cells`] 逐字段同源，
    /// 且 `total` 报的是**单元数**（不是逻辑行数）——这两条口径写在这里，页面侧就不必再猜。
    #[test]
    fn virtual_stats_mirror_the_single_visible_range_formula() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(2_000);

        let top = g.virtual_stats();
        let cells = g.visible_cells();
        assert_eq!((top.total, top.walked, top.first), (2_000, cells.len(), cells.start));
        assert_eq!(top.extent, g.content_height());
        assert_eq!(top.max_offset, g.get_max_scroll_offset());
        assert_eq!(top.offset, 0.0);
        // 2000 单元 / 4 列 = 500 逻辑行，视口只放得下 3 行（含缓冲）⇒ 比值应在 0.6% 量级。
        assert!(top.walk_ratio() < 0.01, "两千格只该走十几格，实得比值 {}", top.walk_ratio());
        assert!(top.walked <= g.column_count() * 4, "区间单元数失控：{}", top.walked);

        // 深滚一格又一格：起点平移、单元数仍是常数级。
        g.restore_scroll_offset(6_000.0);
        let deep = g.virtual_stats();
        assert!(deep.first > top.first, "深滚后区间起点应随 offset 平移");
        assert!(deep.walked <= g.column_count() * 4, "深滚后单元数失控：{}", deep.walked);
        assert_eq!(deep.offset, g.scroll_offset);

        // 空态：比值 0 而非 NaN。
        let mut empty = GridView::new(0.0, 0.0, 400.0, 100.0);
        empty.columns = 4;
        assert_eq!(empty.virtual_stats().walk_ratio(), 0.0);
    }

    /// 滚到底必须画得出最后一个单元：内容总高、滑块、区间三者同源的组件侧读数
    /// （基座侧由 `scrolled_to_bottom_the_last_row_is_always_in_range` 钉住数学面）。
    #[test]
    fn scrolled_to_bottom_paints_the_last_cell_row() {
        let mut g = grid();
        g.height = 60.0;
        // 12 单元 / 4 列 = 3 行 × 50 = 150，视口 60 ⇒ 可滚 90
        assert_eq!(g.content_height(), 150.0);
        assert_eq!(g.get_max_scroll_offset(), 90.0);

        g.scroll_offset = g.get_max_scroll_offset();
        let cells = g.visible_cells();
        assert_eq!(cells.end, 12, "滚到底必须覆盖最后一个单元");
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        assert!(probe.texts.iter().any(|(_, _, t)| t == "l"), "末行单元文本没上屏");
        assert!(probe.has_rect(0, 0, 400, 60), "铺底矩形仍应铺满视口");
    }

    /// 命中：坐标 → 单元号要按「行 × 列 + 列」折回去，且越过内容边界不命中。
    #[test]
    fn hit_test_resolves_row_and_column() {
        let g = grid();
        assert_eq!(g.cell_index_at(10.0, 10.0), Some(0), "第 1 行第 1 列");
        assert_eq!(g.cell_index_at(350.0, 10.0), Some(3), "第 1 行末列");
        assert_eq!(g.cell_index_at(110.0, 60.0), Some(5), "第 2 行第 2 列");
        assert_eq!(g.cell_index_at(10.0, 200.0), None, "越过组件下缘");
        assert_eq!(g.cell_index_at(500.0, 10.0), None, "越过右缘");

        // 带间距：落在 gap 里算作上一单元的外延（与 List 的行间距口径一致）
        let mut g = grid();
        g.cell_gap = 10.0;
        g.columns = 4;
        // 单元宽 = (400 - 3*10)/4 = 92.5，步进 x = 102.5 ⇒ x=95 落进第一条缝隙，仍归第 0 列
        assert_eq!(g.cell_index_at(95.0, 5.0), Some(0), "缝隙算作左侧单元的外延");
        // 纵向：行步进 = 50 + 10 = 60 ⇒ y=55 落在第一行之后，仍归第 0 行
        assert_eq!(g.cell_index_at(10.0, 55.0), Some(0), "行缝隙不再误命中第二行");
        assert_eq!(g.cell_index_at(10.0, 60.0), Some(4), "第二行顶缘在 60");
    }

    /// 空态与非法几何：不该出现滑块，也不该出现任何单元底纹（只铺底 + 外框）。
    #[test]
    fn empty_or_degenerate_geometry_draws_no_cells_and_no_thumb() {
        let g = grid();
        assert!(g.scrollbar_rect().is_some(), "12 格 / 视口 100 溢出了 ⇒ 该有滑块");

        let mut empty = GridView::new(0.0, 0.0, 400.0, 100.0);
        empty.columns = 4;
        assert_eq!(empty.content_height(), 0.0);
        assert_eq!(empty.get_max_scroll_offset(), 0.0);
        assert!(empty.scrollbar_rect().is_none(), "没有内容就不该有滑块");
        assert!(empty.visible_cells().is_empty());
        assert_eq!(empty.cell_index_at(10.0, 10.0), None, "空网格不该答得出一行");

        // 零行步进（cell-height 与 gap 同为 0）⇒ 区间空，而不是把一万格叠画在同一像素上
        let mut flat = GridView::new(0.0, 0.0, 400.0, 100.0);
        flat.columns = 4;
        flat.cell_height = 0.0;
        flat.set_item_count(1000);
        assert_eq!(flat.row_pitch(), 0.0);
        assert!(flat.visible_cells().is_empty(), "非法几何一律算「没有内容」");
        assert_eq!(flat.content_height(), 0.0);
    }

    /// 点击提交的是**源数据下标**（与 List 的  口径同源），且按在滑块上不产生选中。
    #[test]
    fn click_commits_source_index_and_scrollbar_press_selects_nothing() {
        let mut g = grid();
        // 单元宽 100 / 列数 4 ⇒ x=210 落在第 1 行第 3 列 = 视图单元 2 = 源数据 "c"
        g.handle_mouse_pressed(210.0, 10.0);
        assert_eq!(g.get_hovered_index(), Some(2), "按下即把悬停钉到命中格");
        let events = g.build_pending_click_events(7);
        let ev = events.first().expect("应派发一条 @click");
        assert_eq!(ev.item_index, Some(2));
        assert_eq!(ev.item_data.as_deref(), Some("c"));
        assert_eq!(g.get_selected_index(), Some(2));

        // 滚到底后按在滑块上：进入 1:1 拖拽，不得提交任何点击
        let mut g = grid();
        g.height = 60.0;
        g.scroll_offset = g.get_max_scroll_offset();
        let (sx, sy, _) = g.scrollbar_rect().expect("溢出时应有滑块");
        g.handle_mouse_pressed(sx + 2.0, sy + 2.0);
        assert!(g.is_scrolling());
        assert!(!g.has_pending_press(), "按滑块不该顺带选中一格");
        assert!(g.build_pending_click_events(7).is_empty());
    }

    /// DSL 端到端：tag 与几何属性真的经工厂臂落到字段（② 工厂臂 + ③ catalog 的联动面）。
    #[test]
    fn dsl_grid_attrs_reach_fields() {
        let g = grid_from_dsl(
            r#"GridView { width: 400px height: 200px columns: 5 cell-height: 64px cell-gap: 8px
                           min-cell-width: 100px cell-background-color: #ffffff border: false }"#,
        );
        assert_eq!(g.columns, 5);
        assert_eq!(g.cell_height, 64.0);
        assert_eq!(g.cell_gap, 8.0);
        assert_eq!(g.min_cell_width, 100.0);
        assert_eq!(g.border_color.as_deref(), None);
        assert_eq!(g.show_border, Some(false), "`border: false` 应关掉外框");
        assert_eq!(g.cell_bg_color.as_deref(), Some("#ffffff"));
    }

    /// 委托模板：`GridItemLayout { VLayout { Image; Label } }` 的单元必须真的画出插值后的文本，
    /// 而不是模板字面量（漏了插值就会把 `$name` 画上屏， 同款事故）。
    #[test]
    fn delegate_cells_render_interpolated_text() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
        let mut row = Component::new("VLayout".to_string());
        row.children.push(label);

        let mut g = grid();
        g.set_delegate_template(row);
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let painted: Vec<String> = probe.texts.iter().map(|(_, _, t)| t.clone()).collect();
        assert!(painted.contains(&"a".to_string()) && painted.contains(&"l".to_string()), "委托文本没上屏: {painted:?}");
        assert!(!painted.iter().any(|t| t.contains("$name")), "模板字面量泄漏到界面");
    }

    /// 自绘档容器描边（§25 建议 3）：`border` + `border-radius` 必须真的画出来，
    /// 而不是被「只铺底」的旧臂静默吃掉（词卡 `border: 1px solid #f1e3d2` 同款）。
    #[test]
    fn self_draw_container_paints_border_and_radius() {
        fn card(radius: Option<f32>) -> Component {
            let mut row = Component::new("VLayout".to_string());
            row.attributes
                .insert("background-color".to_string(), AttrValue::String("#faf3e6".to_string()));
            row.attributes
                .insert("border".to_string(), AttrValue::String("1px solid #f1e3d2".to_string()));
            if let Some(r) = radius {
                row.attributes.insert("border-radius".to_string(), AttrValue::Number(r, Some("px".to_string())));
            }
            row
        }

        // 直角：四条 1px 描边矩形（与外框 draw_border 同一口径）
        let mut g = grid();
        g.set_delegate_template(card(None));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        assert!(probe.has_rect(0, 0, 100, 1), "上边框缺失");
        assert!(probe.has_rect(0, 49, 100, 1), "下边框缺失");
        assert!(probe.has_rect(0, 0, 1, 50), "左边框缺失");
        assert!(probe.has_rect(99, 0, 1, 50), "右边框缺失");

        // 圆角：铺底 + 圆角描边各一笔，同一单元矩形至少出现两次
        let mut g = grid();
        g.set_delegate_template(card(Some(14.0)));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let count = probe.rects.iter().filter(|r| **r == (0, 0, 100, 50)).count();
        assert!(count >= 2, "圆角描边未落屏（同格矩形仅 {count} 笔）");
    }

    /// 自绘档 Label 多行（§25 建议 3）：`multiline: true` 按单元宽软换行、`max-lines` 截断
    /// 且末行带省略号——此前只画一行 Shape::Text，释义行会被截成一行。
    #[test]
    fn self_draw_label_multiline_wraps_and_elides() {
        fn label(text: &str, max_lines: Option<usize>, elide: Option<&str>) -> Component {
            let mut c = Component::new("Label".to_string());
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
            c.attributes.insert("font-size".to_string(), AttrValue::Number(14.0, Some("px".to_string())));
            if let Some(n) = max_lines {
                c.attributes.insert("max-lines".to_string(), AttrValue::Number(n as f32, None));
            }
            if let Some(e) = elide {
                c.attributes.insert("elide".to_string(), AttrValue::String(e.to_string()));
            }
            c
        }

        // CellProbe.get_text_width = 8px/字 ⇒ 100px 单元每行 12 字；24 字文本折 2 行。
        // 12 个单元都在画同一模板 ⇒ 先按单元 0（x<100、y<40）过滤再断言。
        let text = "一二三四五六七八九十甲乙丙丁戊己庚辛壬癸";
        let mut g = grid();
        g.set_delegate_template(label(text, None, None));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let cell0: Vec<(i32, i32, String)> = probe
            .texts
            .iter()
            .filter(|(x, y, _)| *x < 100 && *y < 40)
            .cloned()
            .collect();
        assert_eq!(cell0.len(), 2, "24 字应软换行成 2 行，实际 {}", cell0.len());
        // 贴顶起排：行高 = 14 + 4 = 18
        assert_eq!(cell0[0].1, 0, "首行贴单元顶");
        assert_eq!(cell0[1].1, 18, "第二行按行高推进");

        // max-lines: 1 ⇒ 截成 1 行且带省略号
        let mut g = grid();
        g.set_delegate_template(label(text, Some(1), Some("end")));
        let mut probe = CellProbe::new();
        g.render(&mut probe);
        let cell0: Vec<(i32, i32, String)> = probe
            .texts
            .iter()
            .filter(|(x, y, _)| *x < 100 && *y < 40)
            .cloned()
            .collect();
        assert_eq!(cell0.len(), 1, "max-lines=1 应只画一行");
        assert!(cell0[0].2.ends_with('…'), "截断行应带省略号: {}", cell0[0].2);
    }

    /// 变高档（§25 建议 4）：模板高度 `{{h}}` 按行插值——两档行高（20/40）时可视区间、
    /// 单元矩形、命中、内容总高全部跟着顶缘前缀表走；同行的矮卡不裁（矩形高取行高）。
    #[test]
    fn variable_row_heights_drive_range_rect_and_hit() {
        struct HItem {
            h: f32,
            name: String,
        }
        impl crate::component::widget::list::ListItemData for HItem {
            fn get_value(&self, field: &str) -> Option<String> {
                match field {
                    "h" => Some(self.h.to_string()),
                    "name" => Some(self.name.clone()),
                    _ => None,
                }
            }
            fn display_value(&self) -> String {
                self.name.clone()
            }
            fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
                Box::new(HItem { h: self.h, name: self.name.clone() })
            }
            fn clone_box(&self) -> Box<dyn crate::component::widget::list::ListItemData> {
                Box::new(HItem { h: self.h, name: self.name.clone() })
            }
        }

        fn make_label() -> Component {
            let mut label = Component::new("Label".to_string());
            label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
            label
        }

        let mut card = Component::new("VLayout".to_string());
        // 与真实 tokenizer 同形态：`{{h}}` 存成无花括号的 Interpolation("h")
        card.attributes.insert("height".to_string(), AttrValue::Interpolation("h".to_string()));
        card.children.push(make_label());

        // 3 列 × 4 行：行高 20/40 交替（同行三格同值），gap 4 ⇒ 行步进 24/44
        let mut g = GridView::new(0.0, 0.0, 300.0, 100.0);
        g.columns = 3;
        g.cell_gap = 4.0;
        let data: Vec<HItem> = (0..12)
            .map(|i| HItem {
                h: if (i / 3) % 2 == 0 { 20.0 } else { 40.0 },
                name: format!("it{i}"),
            })
            .collect();
        g.set_data(data);
        g.set_delegate_template(card);

        assert!(g.var_height_enabled(), "插值模板必须进变高档");
        // 内容总高 = (20+4) + (40+4) + (20+4) + (40+4) - 尾 gap 4 = 132
        assert!((g.content_height() - 132.0).abs() < 1e-4, "内容总高 {}", g.content_height());

        // 视口 100：顶缘 0/24/68/92，第 3 行顶 92 高 40 露头到 132 ⇒ 4 行全入区间（12 格）
        let cells = g.visible_cells();
        assert_eq!((cells.start, cells.end), (0, 12), "可视区间 {}", cells.len());

        // 单元矩形：第 1 行（顶 24，高 40）第 0 格 y = 24、高 = 40（矮卡不裁：行高取行内最大）
        let (x, y, w, h) = g.cell_rect(3);
        assert_eq!((x, y), (0.0, 24.0), "第一格 {:?}", (x, y, w, h));
        assert!((h - 40.0).abs() < 1e-4, "行高应取行内最大 40，实际 {h}");

        // 命中：内容系 y=70 落在第 2 行（顶缘 68，步进 24/44 交替）——屏幕 y = 70 - offset
        g.scroll_offset = 0.0;
        assert_eq!(g.cell_index_at(10.0, 70.0), Some(6), "y=70 应命中第 2 行第 0 格");
        // 深滚后命中随顶缘表平移：offset=68 ⇒ 屏幕 y=2 对应内容 70 ⇒ 仍是第 2 行
        g.scroll_offset = 68.0;
        assert_eq!(g.cell_index_at(10.0, 2.0), Some(6), "滚动后命中应随顶缘表平移");

        // 数据换掉 ⇒ 缓存失效重算（全 40 高）
        g.set_data((0..12).map(|i| HItem { h: 40.0, name: format!("n{i}") }).collect::<Vec<_>>());
        let total = g.content_height();
        assert!((total - (44.0 * 4.0 - 4.0)).abs() < 1e-4, "换数据后总高应重算，实际 {total}");

        // 等距档零回归：模板高度是字面量 ⇒ 走原算式
        let mut card2 = Component::new("VLayout".to_string());
        card2.attributes.insert("height".to_string(), AttrValue::Number(30.0, Some("px".to_string())));
        card2.children.push(make_label());
        let mut g2 = GridView::new(0.0, 0.0, 300.0, 100.0);
        g2.columns = 3;
        g2.cell_gap = 4.0;
        g2.set_item_count(12);
        g2.set_delegate_template(card2);
        assert!(!g2.var_height_enabled());
        assert!((g2.content_height() - content_extent(4, 34.0, 4.0)).abs() < 1e-4);
        // 视口 100 / 步进 34 ⇒ ceil(100/34)+1 = 4 行 × 3 列 = 12 格
        assert_eq!(g2.visible_cells().len(), 12);
    }

    /// 登记面守卫：本件的悬停与内嵌交互**全靠宿主按类型把它放进待处理集合**——
    /// registry 的 `mouse_handled_ids` 少这条腿，本文件的 hover 臂就永远走不到（该列表是
    /// `handle_mouse_move` 的唯一遍历入口，而 `is_interactive()` 默认 false 也接不住）；
    /// ScrollView 的 `is_interactive_tag` 少这条腿，嵌在页面滚动容器里的网格既点不动也不滚。
    /// 两处失效都是**静默**的（不报错、不白屏，只是没反应），故用源码字面量钉住。
    #[test]
    fn host_registers_grid_in_mouse_paths() {
        fn fn_body(src: &str, sig: &str) -> String {
            let start = src.find(sig).unwrap_or_else(|| panic!("源码里找不到 {sig}"));
            let rest = &src[start..];
            // 方法体以「行首 4 空格的 }」结束（本仓 widget impl 的统一缩进）
            let end = rest.find("\n    }").unwrap_or(rest.len());
            rest[..end].to_string()
        }
        let registry = include_str!("../../../src/component/widget/widget_trait.rs");
        let scrollview = include_str!("../../../src/component/widget/scrollview.rs");
        assert!(
            fn_body(registry, "fn mouse_handled_ids").contains("grid_view::GridView"),
            "mouse_handled_ids 未登记 GridView ⇒ 单元悬停高亮是死代码"
        );
        assert!(
            fn_body(scrollview, "fn is_interactive_tag").contains("\"GridView\""),
            "ScrollView::is_interactive_tag 未登记 GridView ⇒ 内嵌网格收不到按下/悬停/滚轮转发"
        );
    }

    /// 结构模板标签守卫：`GridItemLayout` 不是可创建组件（catalog 的 RESERVED_TAGS 已拦），
    /// 它只是被 `create_widget("GridView")` 取走的委托模板。因此它在 widget_factory 的
    /// **每一条**「模板标签跳过臂」里都必须与 `ListItemLayout` 并列——漏一处的后果是静默的：
    /// 构建侧会对它调 create_widget 落未知分支、并把模板里的 Label/Image 当真实件建进主表
    /// （画出一格 `$name` 字面量）；渲染侧则落 registry.get 空 → render_default 画出带标签名
    /// 的深灰幽灵块。两类失效都不 panic、不报错，只能按函数体逐个点名。
    #[test]
    fn factory_skips_delegate_template_tag() {
        let factory = include_str!("../../../src/component/widget/../../ui/widget_factory.rs");
        for sig in [
            "fn build_widgets_recursive",
            "fn register_scrollview_inner_bindings",
            "fn register_dialog_inner_bindings",
            "fn register_badge_inner_bindings",
            "fn render_widgets_recursive",
        ] {
            // 方法体以「行首 4 空格的 }」收尾（本仓 impl 块的统一缩进，嵌套块都更深不会误截）
            let start = factory.find(sig).unwrap_or_else(|| panic!("源码里找不到 {sig}"));
            let rest = &factory[start..];
            let body = &rest[..rest.find("\n    }").unwrap_or(rest.len())];
            assert!(
                body.contains("\"GridItemLayout\""),
                "{sig} 的模板跳过臂漏了 GridItemLayout ⇒ 单元模板会被建成真实件 / 画出幽灵块"
            );
        }
    }

    /// 真实件档的判据面：烘窗与可视窗重合时，跨出可视区才重烘、未跨出只做亚行平移、自绘档永远 Idle。
    /// 这三档是「滑出回收」的全部触发条件，写错一档就表现为「滚不动」或「每帧都在重建」。
    #[test]
    fn widget_delegate_rebakes_when_visible_leaves_baked_window() {
        // 400 格 / 100 行：视口 100 只放得下 2 行（+1 缓冲），才有「跨行」可言
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(400);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "自绘档不参与注入判据");
        g.set_delegate_mode(DelegateMode::Widgets);
        assert_eq!(g.sync_action(), GridSyncAction::Rebake, "新实例没有注入件，必须重烘");

        let win = g.visible_cells();
        assert_eq!((win.start, win.end), (0, 12), "先钉住样本几何（3 行 12 格），再谈三档判据");
        g.set_baked_window(win.start, win.end);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "刚落位且窗口一致 ⇒ 无事可做");

        // 亚行位移：滚 20px（不足一行），窗口边界不变 ⇒ 只平移，绝不整树重建
        g.scroll_offset = 20.0;
        assert!(g.visible_cells().same_as(&win), "20px 不该把区间推出行边界");
        assert_eq!(g.sync_action(), GridSyncAction::Translate(-20.0), "增量 = 旧落位 - 新落位");
        g.commit_translate();
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "平移记账后应回到静默");

        // 跨行：滚过一行，可视区间终点推进一格 ⇒ 重烘
        g.scroll_offset = 60.0;
        assert_ne!(g.visible_cells().end, win.end, "基座应已把区间推进一行");
        assert_eq!(g.sync_action(), GridSyncAction::Rebake);
    }

    /// 缓冲窗：可视区上下各多烘 2 行 ⇒ 跨行滚动只要还在缓冲里就只平移，越出才重烘。
    ///
    /// 这一条是「滚动不再每跨一行重建一次」的唯一判据来源：判据写成相等（而不是包含）就会
    /// 退化成每行一次整树重建，写成无边界又会永远平移、把新行画成空白。
    #[test]
    fn widget_delegate_translates_inside_bake_buffer() {
        let mut g = GridView::new(0.0, 0.0, 400.0, 100.0);
        g.columns = 4;
        g.cell_height = 50.0;
        g.set_item_count(400);
        g.set_delegate_mode(DelegateMode::Widgets);

        let vis = g.visible_cells();
        let bake = g.bake_window();
        assert!(bake.start <= vis.start && bake.end >= vis.end, "烘窗必须覆盖可视窗");
        assert!(
            bake.len() > vis.len(),
            "烘窗必须比可视窗宽（上下各 2 行）：{bake:?} vs {vis:?}"
        );
        g.set_baked_window(bake.start, bake.end);
        assert_eq!(g.sync_action(), GridSyncAction::Idle, "刚烘完、位置未动 ⇒ 静默");

        // 跨一行：可视区间已变，但仍在烘窗内 ⇒ 只平移
        g.scroll_offset = 60.0;
        // 起点带 1 行 overscan，跨一行后起点仍是 0 ⇒ 用**终点**判「区间确实动了」。
        assert_ne!(g.visible_cells().end, vis.end, "60px 应已跨过一行");
        assert!(
            matches!(g.sync_action(), GridSyncAction::Translate(_)),
            "缓冲内的跨行只该平移，不该整树重建"
        );
        g.commit_translate();

        // 滚出烘窗 ⇒ 必须重烘（否则可视区会漏格）
        g.scroll_offset = 900.0;
        assert_eq!(g.sync_action(), GridSyncAction::Rebake);

        // 末尾：烘窗被 item_count 钳住，不得给出越界单元
        g.set_baked_window(396, 400);
        g.scroll_offset = g.get_max_scroll_offset();
        let b = g.bake_window();
        assert!(b.start <= 400 && b.end <= 400, "烘窗越过 item_count: {b:?}");
    }

    /// 真实件档**被工厂接管之后**不画单元：一帧里既没有格底纹也没有单元文本，只有铺底一块。
    /// 漏了这道早退就表现为「卡片底下透出 `$name` 字面量」的双层叠画。
    ///
    /// 早退条件带 `injected_window.is_some()` 是刻意的：**没被接管就继续自绘**。嵌在 ScrollView /
    /// Dialog / Tab 等宿主自持容器里的网格永远拿不到注入（注入件进不了主注册表），只看档位的早退
    /// 会让它画成一片空白——比它本该暴露的「delegate-mode 没生效」难查得多。降级后功能完整，
    /// 只是丢掉「模板内任意 tag」这一项能力。
    #[test]
    fn widget_delegate_render_paints_no_cells() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), AttrValue::String("$name".to_string()));
        let mut g = grid();
        g.set_delegate_template(label);

        let mut draw = CellProbe::new();
        g.render(&mut draw);
        assert!(!draw.texts.is_empty(), "自绘档应把单元画上屏");

        g.set_delegate_mode(DelegateMode::Widgets);
        // 档位已切、还没人注入（首帧，或本件压根进不了主表）⇒ 退回自绘，绝不留白。
        let mut pending = CellProbe::new();
        g.render(&mut pending);
        assert!(
            !pending.texts.is_empty(),
            "尚未注入单元时必须退回自绘档，不能画成空白: {:?}",
            pending.texts
        );

        g.set_baked_window(0, 12);
        let mut widgets = CellProbe::new();
        g.render(&mut widgets);
        assert!(widgets.texts.is_empty(), "真实件档不该自绘单元文本: {:?}", widgets.texts);
        assert_eq!(widgets.rects.len(), 1, "真实件档只铺一块底，实得 {} 个矩形", widgets.rects.len());
        assert!(widgets.has_rect(0, 0, 400, 100), "铺底仍需铺满视口");
    }

    /// 注入标记往返：几何由 `cell_rect` 说了算，marker 只是它的字面量外壳（locate 不得重算）。
    #[test]
    fn cell_marker_round_trips_cell_rect() {
        let mut g = grid();
        g.cell_gap = 10.0;
        for index in [0usize, 1, 4, 7, 11] {
            let (x, y, w, h) = g.cell_rect(index);
            let raw = bake_cell_marker(x, y, w, h);
            assert_eq!(parse_cell_marker(&raw), Some((x, y, w, h)), "{index} 号单元标记没走回来");
        }
        // 缺字段 / 多字段 / 非数一律不认（宁可退回母版路径，也不猜半截几何）
        assert_eq!(parse_cell_marker("1,2,3"), None);
        assert_eq!(parse_cell_marker("1,2,3,4,5"), None);
        assert_eq!(parse_cell_marker("1,2,3,abc"), None);
    }

    /// DSL 端到端：`delegate-mode: widgets` 真经工厂臂落到档位字段（缺省仍是自绘档 ⇒ 零回归）。
    #[test]
    fn dsl_delegate_mode_reaches_field() {
        let g = grid_from_dsl("GridView { width: 400px height: 200px columns: 4 }");
        assert_eq!(g.delegate_mode(), DelegateMode::Draw, "缺省必须留在自绘档");
        let g = grid_from_dsl("GridView { width: 400px height: 200px columns: 4 delegate-mode: widgets }");
        assert_eq!(g.delegate_mode(), DelegateMode::Widgets);
        // 非法取值退回自绘档：不 panic，也不许反向理解成 widgets
        let g = grid_from_dsl("GridView { width: 400px height: 200px delegate-mode: whatever }");
        assert_eq!(g.delegate_mode(), DelegateMode::Draw);
    }

    /// 走完整链路（DSL → 工厂臂 → 实例），验证 `GridView` tag 可构造。
    fn grid_from_dsl(src: &str) -> GridView {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("GridView 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let g = guard.as_any_mut().downcast_mut::<GridView>().expect("应为 GridView");
        std::mem::replace(g, GridView::new(0.0, 0.0, 0.0, 0.0))
    }
}
