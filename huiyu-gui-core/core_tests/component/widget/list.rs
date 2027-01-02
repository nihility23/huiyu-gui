#[cfg(test)]
mod tests {
    use super::*;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn text(s: &str) -> AttrValue {
        AttrValue::String(s.to_string())
    }

    /// 复刻 `list_tree.ui` 的行模板：40px HLayout 内放 28px「查看」按钮。
    fn row_template(child_v_align: Option<&str>, row_v_align: Option<&str>) -> Component {
        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), text("查看"));
        button.attributes.insert("width".to_string(), px(60.0));
        button.attributes.insert("height".to_string(), px(28.0));
        button.attributes.insert("@click".to_string(), text("click_list_item"));
        if let Some(a) = child_v_align {
            button.attributes.insert("v-align".to_string(), text(a));
        }

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        if let Some(a) = row_v_align {
            row.attributes.insert("v-align".to_string(), text(a));
        }
        row.children.push(button);
        row
    }

    fn list_with_row(row: Component) -> List {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row);
        list.set_item_count(3);
        list
    }

    /// 交叉轴对齐：28px 子件落在 40px 行内，center 偏移 6、bottom 偏移 12、top 与未声明为 0；
    /// 子件自身 v-align 覆盖行模板，行模板覆盖默认值。
    #[test]
    fn child_y_follows_child_then_row_v_align() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);

        let row = row_template(Some("center"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 106.0);
        let row = row_template(Some("bottom"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 112.0);
        let row = row_template(Some("top"), Some("center"));
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "center"), 100.0,
                   "子件显式 top 应覆盖行模板的 center");

        // 子件不声明 → 继承行模板
        let row = row_template(None, Some("center"));
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 106.0);
        // 两处都不声明 → 保持旧的叶子贴顶
        let row = row_template(None, None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"), 100.0);
        // 等高子件无论对齐都不会产生偏移
        let row = row_template(Some("center"), None);
        assert_eq!(list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 40.0, "top"), 100.0);
    }

    ///  金标·List：行模板写双轴简写 `gravity: center` 必须与逐轴 `v-align: center`
    /// 等价。简写只有主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉——
    /// 「同一份声明在顶层生效、在行模板里静默无效」正是本项要消灭的缺陷类。
    #[test]
    fn row_gravity_shorthand_shifts_child_cross_axis() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);

        // 行模板 gravity: center ⇒ 28px 子件在 40px 行内偏 6px
        let mut row = row_template(None, None);
        row.attributes.insert("gravity".to_string(), text("center"));
        assert_eq!(
            list.child_y_in_row(&row, &row.children[0], 100.0, 40.0, 28.0, "top"),
            106.0,
            "行模板 gravity: center 应把 28px 子件垂直居中"
        );

        // 子件自己的简写优先于行模板声明
        let mut kid = row.children[0].clone();
        kid.attributes.insert("gravity".to_string(), text("bottom"));
        assert_eq!(list.child_y_in_row(&row, &kid, 100.0, 40.0, 28.0, "top"), 112.0);

        // 两处都没声明 ⇒ 贴行顶，逐像素不变（零回归基线）
        let bare = row_template(None, None);
        assert_eq!(list.child_y_in_row(&bare, &bare.children[0], 100.0, 40.0, 28.0, "top"), 100.0);
    }

    ///  金标·List（主轴档）：行模板的 `justify-content` 与主引擎 G1 是**同一道算题**——
    /// 400px 行 + 三枚 100px 子件 + 无 `space` ⇒ 余量恒 100px，落位数字可与 `locate.rs` 的
    /// `justify_content_distributes_main_axis_free_space` 逐位对照，容器侧不另立算式。
    /// 另钉「互斥」这条边界在容器里同样成立：有 `weight` 子件时余量已被它吃满，
    /// 再分布等于把同一段空间算两次。
    #[test]
    fn row_justify_content_distributes_main_axis_slack() {
        fn row_justifying(justify: &str, weighted: bool) -> Component {
            let mut row = Component::new("HLayout".to_string());
            row.attributes.insert("width".to_string(), AttrValue::MatchParent);
            row.attributes.insert("height".to_string(), px(40.0));
            row.attributes.insert("space".to_string(), px(0.0));
            row.attributes.insert("justify-content".to_string(), text(justify));
            for i in 0..3 {
                let mut kid = Component::new("Label".to_string());
                if weighted && i == 2 {
                    kid.attributes.insert("width".to_string(), px(0.0));
                    kid.attributes.insert("weight".to_string(), AttrValue::Weight(1));
                } else {
                    kid.attributes.insert("width".to_string(), px(100.0));
                }
                row.children.push(kid);
            }
            row
        }

        let list = List::new(0.0, 0.0, 400.0, 200.0);
        let xs = |row: &Component| {
            list.calc_hlayout_child_positions(row, 0.0, 40.0, 0)
                .into_iter()
                .map(|(x, _, _)| x)
                .collect::<Vec<f32>>()
        };

        // center ⇒ 前置 50、间距维持顺序流的 100；space-between ⇒ 前置 0、每缝追加 50
        assert_eq!(xs(&row_justifying("center", false)), [50.0, 150.0, 250.0]);
        assert_eq!(xs(&row_justifying("space-between", false)), [0.0, 150.0, 300.0]);
        // 互斥：末位换成 weight 子件 ⇒ 200px 余量归它，三件一律不位移
        assert_eq!(xs(&row_justifying("center", true)), [0.0, 100.0, 200.0]);
        // 未声明 ⇒ (0, 0)，行模板逐像素等于改造前
        let mut bare = row_justifying("center", false);
        bare.attributes.remove("justify-content");
        assert_eq!(xs(&bare), [0.0, 100.0, 200.0]);
    }

    /// 命中区与绘制同口径：按钮本体落在行内 6..34，行顶 0..6 与底部留白不再可点，
    /// 行索引按行高平移。
    #[test]
    fn centered_button_click_hit_area_follows_v_align() {
        let list = list_with_row(row_template(Some("center"), None));
        assert_eq!(list.row_height(), 40.0, "行高取自模板 height");

        assert!(list.get_clicked_child(10.0, 20.0, 0).is_some(), "按钮中部（行内 y=20）应命中");
        assert!(list.get_clicked_child(10.0, 8.0, 0).is_some(), "按钮上沿（行内 y=6 起）应命中");
        assert!(list.get_clicked_child(10.0, 2.0, 0).is_none(), "按钮上方的行顶留白不应命中");
        assert!(list.get_clicked_child(10.0, 36.0, 0).is_none(), "按钮下方留白不应命中");
        assert!(list.get_clicked_child(10.0, 60.0, 1).is_some(), "第二行按钮中部（40+20）应命中");
    }

    /// 复刻 `list_tree.ui` 行模板的水平分配：`padding-left: 8` + `space: 8` 下
    /// 「序号 30 / 名称 weight / 按钮 60」应刚好铺满 List 宽度，行末按钮不再被裁 8px。
    ///
    /// 旧实现只在固定宽子件后面累加 space，收尾又只减一次，漏算了 weight 子件两侧的两个
    /// gap → 剩余宽度多出 16px，整行内容越界，按钮右端被 List 自身裁剪切掉。
    #[test]
    fn row_template_spaces_fit_inside_list_width() {
        let mut idx = Component::new("Label".to_string());
        idx.attributes.insert("text".to_string(), text("{{index}}"));
        idx.attributes.insert("width".to_string(), px(30.0));

        let mut name = Component::new("Label".to_string());
        name.attributes.insert("text".to_string(), text("$name"));
        name.attributes.insert("width".to_string(), px(0.0));
        name.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), text("查看"));
        button.attributes.insert("width".to_string(), px(60.0));
        button.attributes.insert("height".to_string(), px(28.0));
        button.attributes.insert("@click".to_string(), text("click_list_item"));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.attributes.insert("space".to_string(), px(8.0));
        row.attributes.insert("padding-left".to_string(), px(8.0));
        row.children.push(idx);
        row.children.push(name);
        row.children.push(button);

        let mut list = List::new(0.0, 0.0, 794.0, 200.0);
        list.set_item_layout_template(row);
        let row = list.item_layout_template.clone().expect("行模板应已装入");
        let pos = list.calc_hlayout_child_positions(&row, 0.0, 40.0, 0);

        assert_eq!(pos.len(), 3);
        assert_eq!((pos[0].0, pos[0].1), (8.0, 30.0), "首个子件从 padding-left 起、宽 30");
        assert_eq!((pos[1].0, pos[1].1), (46.0, 680.0), "weight 子件宽 = 794-8-90(固定)-16(两个 gap)");
        assert_eq!((pos[2].0, pos[2].1), (734.0, 60.0));
        assert_eq!(pos[2].0 + pos[2].1, list.width, "行末按钮右端应与 List 右边界齐平");

        // 命中区同口径：按钮覆盖 734..794，越过右边界不再命中
        assert!(list.get_clicked_child(793.0, 20.0, 0).is_some());
        assert!(list.get_clicked_child(795.0, 20.0, 0).is_none());
    }

    /// 行线默认不画（List 旧行为即无行线）：任何一族属性被点名后开启，`row-line: false` 优先关闭。
    #[test]
    fn row_line_opens_only_when_named() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        assert!(!list.row_line_visible(), "未写任何行线属性 → 保持旧行为（不画）");
        assert!(list.row_line_paint().is_none());

        list.row_line_color = Some("#ebeef5".to_string());
        assert!(list.row_line_visible(), "只配颜色也构成画线意图");
        assert_eq!(list.row_line_paint().map(|(w, _)| w), Some(1.0), "宽度默认 1px");

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.row_line_width = Some(2.0);
        assert!(list.row_line_visible(), "只配宽度也构成画线意图");
        assert_eq!(list.row_line_attrs().0, 2.0);

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.show_row_line = Some(true);
        assert!(list.row_line_visible(), "显式 row-line: true 开启");

        // 开关显式 false 优先：配了颜色/宽度也不画
        list.row_line_color = Some("#ebeef5".to_string());
        list.row_line_width = Some(2.0);
        list.show_row_line = Some(false);
        assert!(!list.row_line_visible());
    }

    /// 渲染探针：记录所有矩形 `(x, y, w, h)` 与文本 `(x, y, 内容)`，
    /// 用于验证行线/外框/空态提示真的落到绘制指令上。
    struct RectProbe {
        rects: Vec<(i32, i32, i32, i32)>,
        texts: Vec<(i32, i32, String)>,
    }

    impl RectProbe {
        fn new() -> Self {
            Self { rects: Vec::new(), texts: Vec::new() }
        }

        /// 是否画过 `$字段` 形态的文字（模板源码泄漏到界面的判据）。
        fn leaks_field_source(&self) -> bool {
            self.texts.iter().any(|(_, _, t)| {
                let bytes = t.as_bytes();
                bytes
                    .iter()
                    .enumerate()
                    .any(|(i, b)| *b == b'$' && matches!(bytes.get(i + 1), Some(c) if c.is_ascii_alphabetic()))
            })
        }

        /// 是否存在一条「横向铺满 `x..x+w`、高 `h`、下缘落在 `bottom_y`」的横线。
        fn has_hline(&self, x: i32, w: i32, bottom_y: i32, h: i32) -> bool {
            self.rects.iter().any(|&(rx, ry, rw, rh)| rx == x && rw == w && rh == h && ry + rh == bottom_y)
        }

        fn has_rect(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
            self.rects.contains(&(x, y, w, h))
        }
    }

    impl huiyu_gui_graphics::render::Render for RectProbe {
        fn draw_shape(&mut self, shape: Shape) {
            match shape {
                Shape::Rectangle(ShapeAttr(rect, _)) => {
                    self.rects.push((rect.x, rect.y, rect.width, rect.height));
                }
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
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 行线落到绘制指令上：未点名不画；点名后每行底缘一条；宽度/颜色可改；关外框不连带关行线。
    #[test]
    fn render_draws_row_lines_only_when_enabled() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.set_item_count(4);

        // 旧行为：没有行线属性 → 不画行线（只有行背景与四周外框）
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(!probe.has_hline(0, 300, 50, 1), "未点名行线时不应出现行分隔线");
        assert!(probe.has_rect(0, 0, 1, 200), "默认仍画左侧外框（旧口径）");

        // `row-line: true` → 每行底缘一条 1px 横线，铺满 List 宽度
        list.show_row_line = Some(true);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        for row in 1..=3 {
            assert!(
                probe.has_hline(0, 300, 50 * row, 1),
                "第 {row} 行底缘应有一条 1px 行线"
            );
        }

        // 自定义宽度：下缘仍对齐行底，线宽变 2
        list.row_line_width = Some(2.0);
        list.row_line_color = Some("#ebeef5".to_string());
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_hline(0, 300, 100, 2), "row-line-width 应改变线宽");

        // `border: false` 只关四周一圈，行线照旧
        list.show_border = Some(false);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_hline(0, 300, 100, 2), "关外框不应连带关掉行线");
        assert!(!probe.has_rect(0, 0, 1, 200), "`border: false` 应去掉左侧外框");
        assert!(!probe.has_rect(0, 0, 300, 1), "`border: false` 应去掉上外框");
    }

    /// 走一遍完整链路（DSL → 工厂臂 → List 实例），验证属性真的落到字段上。
    fn list_from_dsl(src: &str) -> List {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("List 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let list = guard.as_any_mut().downcast_mut::<List>().expect("应为 List");
        std::mem::replace(list, List::new(0.0, 0.0, 0.0, 0.0))
    }

    /// DSL 端到端：`row-line*` 与 `border`（开关 / `1px solid #x` 简写）经工厂臂落到 List 字段。
    #[test]
    fn dsl_row_line_and_border_attrs_reach_fields() {
        let list = list_from_dsl(
            r#"List { width: 300px height: 200px item-count: 4
                      row-line: true row-line-width: 2px row-line-color: #ebeef5
                      border: false }"#,
        );
        assert_eq!(list.show_row_line, Some(true));
        assert_eq!(list.row_line_width, Some(2.0));
        assert_eq!(list.row_line_color.as_deref(), Some("#ebeef5"));
        assert_eq!(list.show_border, Some(false), "`border: false` 应关掉外框");
        assert!(list.row_line_visible());

        // `border: 1px solid #ccc` 简写填宽度与颜色（List 默认画框，故开关保持开启）
        let list = list_from_dsl(r#"List { width: 300px height: 100px border: 1px solid #cccccc }"#);
        assert_eq!(list.border_width, Some(1.0));
        assert_eq!(list.border_color.as_deref(), Some("#cccccc"));
        assert_eq!(list.show_border, Some(true));

        // 什么都没写：行线不画、外框沿用旧口径（恒画）
        let list = list_from_dsl(r#"List { width: 300px height: 100px }"#);
        assert_eq!(list.show_row_line, None);
        assert_eq!(list.show_border, None);
        assert!(!list.row_line_visible());
    }

    /// 行间距只加宽行与行之间的**缝隙**：行高不变、行步进 = 行高 + gap、
    /// 内容总高 = 行数 × 步进 - gap（末行之后不留），命中按步进反算。
    #[test]
    fn row_gap_offsets_rows_without_growing_them() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.row_gap = 10.0;
        list.set_item_count(3);

        assert_eq!(list.row_height(), 50.0, "行高不受行间距影响");
        assert_eq!(list.row_pitch(), 60.0);
        assert_eq!(list.content_height(), 170.0, "3×60-10：末行之后不再补 gap");

        // 命中按步进反算：落在这 10px 缝隙里仍归上一行
        assert_eq!(list.get_clicked_item_index(10.0, 49.0), Some(0));
        assert_eq!(list.get_clicked_item_index(10.0, 55.0), Some(0), "缝隙算作上一行的延伸");
        assert_eq!(list.get_clicked_item_index(10.0, 60.0), Some(1), "第二行顶缘在 60");
        assert_eq!(list.get_clicked_item_index(10.0, 125.0), Some(2));
        assert_eq!(list.get_clicked_item_index(10.0, 180.0), None, "越过内容底部不再命中");

        // 零间距时回到逐行紧贴的旧口径
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 50.0;
        list.set_item_count(3);
        assert_eq!(list.content_height(), 150.0);
        assert_eq!(list.get_clicked_item_index(10.0, 50.0), Some(1));
    }

    /// 绘制同样按步进推进：行背景仍高 = 行高（缝隙露出 List 底色），行线也仍贴行底缘。
    #[test]
    fn render_steps_rows_by_pitch_with_row_gap() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.row_gap = 10.0;
        list.show_row_line = Some(true);
        list.set_item_count(3);

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        for i in 0..3 {
            let y = 60 * i;
            assert!(probe.has_rect(0, y, 300, 50), "第 {i} 行背景应从 {y} 起、高仍是行高 50");
            assert!(
                probe.has_hline(0, 300, y + 50, 1),
                "第 {i} 行行线贴行底缘（{})，不随 gap 下移",
                y + 50
            );
        }
        assert!(!probe.has_rect(0, 50, 300, 50), "行间距内不应被行背景覆盖");
    }

    /// 行内子件的绘制/命中同一口径：整行（含子件）随步进下移，缝隙不属于任何行内容。
    #[test]
    fn row_gap_shifts_child_hit_area() {
        let mut list = list_with_row(row_template(Some("center"), None));
        list.row_gap = 8.0;
        assert_eq!(list.row_height(), 40.0);
        assert_eq!(list.row_pitch(), 48.0);

        assert!(list.get_clicked_child(10.0, 20.0, 0).is_some(), "第一行按钮未受影响");
        // 第二行从 48 起，行内居中的 28px 按钮落 54..82
        assert!(list.get_clicked_child(10.0, 60.0, 1).is_some(), "第二行按钮随整行下移一个 gap");
        assert!(list.get_clicked_child(10.0, 44.0, 1).is_none(), "行间距不属于行内容");
    }

    /// DSL 端到端：`row-gap` 经工厂臂落到字段；负值会把行压盖并破坏命中反算，直接忽略。
    #[test]
    fn dsl_row_gap_reaches_field_and_ignores_negative() {
        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 row-gap: 12px }"#);
        assert_eq!(list.row_gap, 12.0);
        assert_eq!(list.row_pitch(), list.row_height() + 12.0);

        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 }"#);
        assert_eq!(list.row_gap, 0.0, "未写 row-gap 时保持零间距");

        let list = list_from_dsl(r#"List { width: 300px height: 200px item-count: 3 row-gap: -8px }"#);
        assert_eq!(list.row_gap, 0.0, "负间距应被忽略");
    }

    /// 空数据默认画 **0 行**，且绝不把行模板里的 `$字段` 原文画上屏。
    ///
    /// 改造前是**无条件**兜底 5 行：无数据 + 有行模板 ⇒ `resolve_template` 在 `data` 为空时
    /// 整段跳过字段插值，屏上出现 5 行「`$info　$time`」，带行线与悬停高亮，
    /// 看着像乱码、也像开发残留，用户会当成真消息。
    #[test]
    fn empty_data_draws_no_rows_and_never_leaks_template_source() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), text("$info $time"));
        label.attributes.insert("width".to_string(), px(120.0));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.children.push(label);

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row);

        assert_eq!(list.effective_row_count(), 0, "空数据默认 0 行（与 Table / Tree 同口径）");
        assert_eq!(list.content_height(), 0.0, "无内容 ⇒ 不出现滑块");
        assert_eq!(
            list.get_clicked_item_index(10.0, 20.0),
            None,
            "空列表不得再命中一行根本不存在的数据"
        );

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.texts.is_empty(), "无数据 + 有行模板不应画任何模板文字");
        assert!(!probe.leaks_field_source(), "模板源码 `$字段` 不得泄漏到界面");
        assert!(!probe.has_rect(0, 0, 300, 40), "不应出现行背景");
        assert!(probe.has_rect(0, 0, 300, 200), "空态仍铺底 + 保外框，界面不因空数据掉框");
    }

    /// `demo-when-empty: true` 是旧的 5 行预览唯一的保留通道（文档示例用），
    /// 行高/命中/绘制的口径必须同步跟上，否则开关本身又是一个新 bug。
    #[test]
    fn demo_when_empty_restores_preview_rows_only_when_asked() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_item_layout_template(row_template(None, None));

        assert_eq!(list.effective_row_count(), 0, "未开开关时保持新的 0 行口径");
        list.demo_when_empty = true;
        assert_eq!(list.effective_row_count(), DEMO_EMPTY_ROWS);
        assert_eq!(list.content_height(), 40.0 * DEMO_EMPTY_ROWS as f32, "5 行 × 行高 40");
        assert_eq!(list.get_clicked_item_index(10.0, 15.0), Some(0), "预览行可命中（与绘制同口径）");
        assert_eq!(list.get_clicked_item_index(10.0, 199.0), Some(4), "第 5 行底缘仍在内容范围内");

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.has_rect(0, 0, 300, 40), "开了开关才画预览行背景");
        assert!(probe.has_rect(0, 160, 300, 40), "第 5 行从 160 起");
    }

    /// `empty-text`：空态画**一行居中**提示（水平按真实字宽、垂直按字号）；有数据时一笔不画。
    ///
    /// 探针的字宽口径是 `字符数 × 8` ⇒ 「暂无数据」= 32px，居中 x = (300-32)/2 = 134；
    /// y = (200-14)/2 = 93。
    #[test]
    fn empty_text_draws_one_centered_hint_only_for_empty_data() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.empty_text = "暂无数据".to_string();

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert_eq!(
            probe.texts,
            vec![(134, 93, "暂无数据".to_string())],
            "空态只画一行居中提示"
        );
        assert!(probe.has_rect(0, 0, 300, 200), "铺底照旧，提示叠在底色上");

        // 有数据：提示退场，不影响行绘制
        list.set_item_count(2);
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(
            probe.texts.iter().all(|(_, _, t)| t != "暂无数据"),
            "非空数据不得再画空态提示"
        );

        // 纯空白等同于未声明（不画框外的隐形文字）
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.empty_text = "   ".to_string();
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        assert!(probe.texts.is_empty(), "空白串不构成空态文案");
        assert!(!probe.has_rect(0, 0, 300, 200), "既无行又无提示 ⇒ 回到旧的提前退场（不铺底不画框）");
    }

    /// DSL 端到端：`empty-text` / `demo-when-empty` 经工厂臂落到字段，且不写时保持新默认口径。
    #[test]
    fn dsl_empty_state_attrs_reach_fields() {
        let list = list_from_dsl(
            r#"List { width: 300px height: 200px empty-text: "暂无数据" demo-when-empty: true }"#,
        );
        assert_eq!(list.empty_text, "暂无数据");
        assert!(list.demo_when_empty, "demo-when-empty: true 应开启预览行");

        let list = list_from_dsl(r#"List { width: 300px height: 200px }"#);
        assert!(list.empty_text.is_empty(), "未写 empty-text 时不画提示");
        assert!(
            !list.demo_when_empty,
            "默认关：旧的无条件 5 行兜底正是模板源码泄漏的源头"
        );

        let list = list_from_dsl(r#"List { width: 300px height: 200px demo-when-empty: false }"#);
        assert!(!list.demo_when_empty, "显式 false 优先");
    }

    // ---- （真机走查发现）：命令式灌入的行集必须跨过整树重建存活 ----
    //
    // 缺陷原貌：消息抽屉的行经 `with_widget_by_id_in_view::<List, _>` 命令式灌入（DSL 无 `data:`
    // 绑定、模型里也没这份集合），而 resize / 动态建窗都会再走一次整树重建 ⇒ 新实例零行、抽屉整块空白。

    fn row_texts(list: &List) -> Vec<String> {
        list.data.iter().map(|d| d.display_value()).collect()
    }

    #[test]
    fn imperative_rows_survive_rebuild() {
        let mut old = List::new(0.0, 0.0, 300.0, 200.0);
        old.set_data(vec!["甲".to_string(), "乙".to_string()]);
        let st = old.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");

        let mut fresh = List::new(0.0, 0.0, 300.0, 200.0);
        assert_eq!(fresh.item_count, 0, "重建后的新实例无行");
        fresh.restore_runtime_state(st);
        assert_eq!(row_texts(&fresh), vec!["甲".to_string(), "乙".to_string()], "行集按原序回来");
        assert_eq!(fresh.item_count, 2, "行数口径与行集同源，命中/滚动条才不会错位");
    }

    #[test]
    fn bound_rows_are_left_to_the_model() {
        let mut old = List::new(0.0, 0.0, 300.0, 200.0);
        old.set_data(vec!["旧".to_string()]);
        assert!(
            old.runtime_state_snapshot(&["data".to_string()]).is_none(),
            "已绑 `data:` ⇒ 行集归模型，不认领"
        );
        // 回注侧的第二道守卫：新实例已有模型刚推下的行时，旧行不得盖掉它。
        let st = old.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = List::new(0.0, 0.0, 300.0, 200.0);
        fresh.set_data(vec!["新".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(row_texts(&fresh), vec!["新".to_string()], "模型行优先");
    }

    #[test]
    fn empty_list_hands_over_nothing() {
        let list = List::new(0.0, 0.0, 300.0, 200.0);
        assert!(list.runtime_state_snapshot(&[]).is_none(), "空列表无态可搬，不多一次回注与标脏");
    }

    // ===== ：行循环上界改由 `virtual_view` 基座给出（判据 1 / 判据 2 的组件侧读数）=====

    /// 判据 1（本仓形态）：一万行、视口 400、行步进 50 ⇒ 真正遍历并落进绘制指令的行数只有
    /// 「可视行数 + 缓冲」，不是 10000。旧的 `for i in 0..count { if 越界 { continue } }` 只省绘制、
    /// 不省循环，本例同时钉住「区间」与「绘制行数 == 区间行数」两层（后者才证明上界真的收窄了）。
    #[test]
    fn ten_thousand_rows_only_walk_the_visible_range() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.set_item_count(10_000);

        // 顶部：露 8 行 + 末行露头 1 行；上缓冲 1 行在第一行处被 count 钳掉 ⇒ 9 行。
        let top = list.visible_row_range();
        assert_eq!((top.start, top.end), (0, 9), "offset=0 时首行之上没有可缓冲的行");

        // 深滚到中段：区间随 offset 平移，行数仍是「可视 + 缓冲」量级。
        list.scroll_offset = 5_000.0;
        let mid = list.visible_row_range();
        assert_eq!((mid.start, mid.end), (99, 109), "第 100 行顶到视口上缘：上缓冲 1 行、下露头 1 行");
        assert!(mid.len() <= (400.0 / 50.0) as usize + 3, "区间行数失控：{}", mid.len());

        // 落到绘制指令上的行数 == 区间行数（行背景矩形是唯一 `w=300 && h=50` 的一族）。
        let mut probe = RectProbe::new();
        list.render(&mut probe);
        let painted = probe.rects.iter().filter(|&&(_, _, w, h)| w == 300 && h == 50).count();
        assert_eq!(painted, mid.len(), "绘制行数应逐行等于基座区间行数");
        assert!(painted < 20, "全量遍历没被消掉：{painted} 行");
    }

    /// 零回归金标：基座区间必须**覆盖**旧 `continue` 判据会画的所有行——少一行就表现为滚动时
    /// 丢一条行线/丢一格行背景（`gap = 0` 时上一行的底缘线恰好压在视口顶，正是最容易漏的形状）。
    /// 扫一片几何组合（行高 / 行间距 / 视口 / 滚动偏移），只要求「旧画 ⇒ 新在」，不要求等价：
    /// 区间允许多出裁剪区外的行（它们被 `push_clip` 吃掉，逐像素不可见），换取不需要逐行判可见。
    #[test]
    fn visible_range_covers_every_row_the_old_clip_drew() {
        for &gap in &[0.0f32, 10.0] {
            for &h in &[24.0f32, 40.0, 50.0] {
                for &extent in &[100.0f32, 200.0, 400.0] {
                    for &offset in &[0.0f32, 1.0, 7.5, 137.0, 1_000.0] {
                        let mut list = List::new(0.0, 0.0, 300.0, extent);
                        list.item_height = h;
                        list.row_gap = gap;
                        list.set_item_count(60);
                        list.scroll_offset = offset;
                        let pitch = list.row_pitch();
                        let range = list.visible_row_range();
                        assert!(range.end <= 60 && range.start <= range.end, "区间越出数据边界：{range:?}");
                        for i in 0..60usize {
                            let item_y = list.y + i as f32 * pitch - offset;
                            let old_drew = !(item_y + h < list.y || item_y > list.y + extent);
                            assert!(
                                !old_drew || range.contains(i),
                                "gap={gap} h={h} extent={extent} offset={offset}：旧判据会画第 {i} 行（y={item_y}），新区间漏了"
                            );
                        }
                    }
                }
            }
        }
    }

    /// 内容总高与基座同源：滚动条滑块长度、可滚上限、绘制区间共用一条算式，
    /// 分叉的代价是「快滑时整体错峰（命中到相邻行）」。
    #[test]
    fn content_height_matches_the_base_content_extent() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 40.0;
        list.row_gap = 8.0;
        list.set_item_count(7);
        assert_eq!(list.content_height(), crate::component::virtual_view::content_extent(7, list.row_pitch(), list.row_gap));
        list.set_item_count(0);
        assert_eq!(list.content_height(), crate::component::virtual_view::content_extent(0, list.row_pitch(), list.row_gap));
    }

    ///  的**对外读数口**：`virtual_stats()` 必须与上面那条唯一算式逐字段相等。
    /// 断的不是「值等于几」而是「是否同源」——演示页 / 业务侧拿它写「万行本帧只走 N 行」，
    /// 只要它与 `render` 分叉，就等于把裁剪算式抄了第二份（硬约束在消费侧的那一半）。
    #[test]
    fn virtual_stats_mirror_the_single_visible_range_formula() {
        let mut list = List::new(0.0, 0.0, 300.0, 400.0);
        list.item_height = 50.0;
        list.row_gap = 4.0;
        list.set_item_count(10_000);

        let top = list.virtual_stats();
        let range = list.visible_row_range();
        assert_eq!((top.total, top.walked, top.first), (10_000, range.len(), range.start), "读数应与基座区间逐字段同源");
        assert_eq!(top.extent, list.content_height());
        assert_eq!(top.max_offset, list.get_max_scroll_offset());
        assert_eq!(top.offset, 0.0);
        assert!(top.walk_ratio() < 0.001, "万行只走九行 ⇒ 比值应在 1e-3 量级，实得 {}", top.walk_ratio());

        // 深滚：区间起点随 offset 平移、行数仍是常数级（判据 1 的「常数」那一半就在这两条上）。
        list.restore_scroll_offset(5_000.0);
        let deep = list.virtual_stats();
        let deep_range = list.visible_row_range();
        assert_eq!((deep.first, deep.walked), (deep_range.start, deep_range.len()));
        assert!(deep.first > top.first, "深滚后区间起点应平移");
        assert!(deep.walked <= 12, "深滚后行数失控：{}", deep.walked);
        assert_eq!(deep.offset, list.scroll_offset);
        assert!(deep.first + deep.walked <= deep.total, "区间不得越出视图行数");

        // 空表：比值是 0 而不是 NaN（`total == 0` 是「该走 0 行」，不是「比值无定义」）。
        let mut empty = List::new(0.0, 0.0, 300.0, 400.0);
        empty.item_height = 40.0;
        assert_eq!((empty.virtual_stats().total, empty.virtual_stats().walked), (0, 0));
        assert_eq!(empty.virtual_stats().walk_ratio(), 0.0);
    }

    // ===== ：排序 / 过滤代理接线（判据 3 的状态口径 + 判据 5 的映射折算）=====

    /// 乱序样本，同时踩到基座 [`SortKey`] 的两档：`"9"` / `"10"` 走数值档（按文本比会反），
    /// `"Bob"` / `"alice"` 走文本档（`String::cmp` 大小写敏感，`B` 段排在 `a` 前）。
    fn proxy_list() -> List {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.item_height = 40.0;
        list.set_data(vec![
            "charlie".to_string(),
            "alice".to_string(),
            "Bob".to_string(),
            "9".to_string(),
            "10".to_string(),
            "dave".to_string(),
        ]);
        list
    }

    /// 视图序（第 0..n 行分别显示哪条数据）。
    fn view_order(list: &List) -> Vec<String> {
        (0..list.effective_row_count())
            .map(|i| list.get_item_display_value(i).unwrap_or_default())
            .collect()
    }

    /// `Vec<String>` 侧的字面量帮手（`row_texts` 返回的是 owned 串）。
    fn strs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    /// 零回归前提：不写 `sort-by` / `filter-text` ⇒ 代理恒等、**不分配映射表**、行数与取值逐位不变；
    /// 且清空参数必须退回恒等档（而不是留一张已过期的表继续生效）。
    #[test]
    fn proxy_stays_identity_until_asked_and_releases_the_table() {
        let list = proxy_list();
        assert!(list.proxy.is_identity(), "未写排序/过滤属性时不得建表");
        assert!(list.proxy.order().is_empty(), "恒等档不应分配 Vec<usize>");
        assert_eq!(list.effective_row_count(), 6);
        assert_eq!(list.get_item_display_value(2).as_deref(), Some("Bob"));

        let mut list = proxy_list();
        list.set_sort("value", "asc");
        assert!(!list.proxy.is_identity(), "写了 sort-by 就该建表");
        list.set_sort("", "");
        assert!(list.proxy.is_identity(), "清空 sort-by 须退回恒等，否则旧表继续改写行序");
        assert_eq!(view_order(&list), vec!["charlie", "alice", "Bob", "9", "10", "dave"]);
    }

    /// 排序腿：映射表要真的作用到「第 N 行取的是哪条数据」，且**数据本身一行都不动**
    /// （Roadmap 的分工线：重排数据会与  的整表 clone 叠加，这里只付一张 `Vec<usize>`）。
    #[test]
    fn sort_by_maps_view_rows_without_touching_the_data() {
        let mut list = proxy_list();
        list.set_sort("value", "asc");
        assert_eq!(
            view_order(&list),
            vec!["9", "10", "Bob", "alice", "charlie", "dave"],
            "数值档整体排在文本档前，文本档按 String::cmp"
        );
        assert_eq!(list.proxy.order(), &[3usize, 4, 2, 1, 0, 5][..], "视图位 → 源下标");
        assert_eq!(
            row_texts(&list),
            strs(&["charlie", "alice", "Bob", "9", "10", "dave"]),
            "数据本身不得被重排（只改映射表）"
        );

        list.set_sort("value", "desc");
        assert_eq!(
            view_order(&list),
            vec!["dave", "charlie", "alice", "Bob", "10", "9"],
            "升降档是整体翻转，等键行仍保持原序"
        );
        assert_eq!(row_texts(&list), strs(&["charlie", "alice", "Bob", "9", "10", "dave"]));
    }

    /// 过滤腿：视图行数收窄后，内容总高与可滚上限必须同步（否则搜完还剩一段拖得动的空白），
    /// 且被滤掉的源行**没有视图行号**（判据 5 的单射侧）；清空关键词回到全量而不是白屏。
    #[test]
    fn filter_narrows_rows_and_scroll_geometry_together() {
        let mut list = proxy_list();
        list.set_filter("value", "a");
        assert_eq!(list.effective_row_count(), 3, "含 a 的只有 charlie / alice / dave");
        assert_eq!(view_order(&list), vec!["charlie", "alice", "dave"]);
        assert_eq!(list.get_item_display_value(3), None, "视图里已没有第四行");
        assert_eq!(list.view_index_of(4), None, "源第 5 项(\"10\")被滤掉 ⇒ 无视图行号");
        assert_eq!(list.content_height(), 120.0, "总高按视图行数算，不按源行数");
        assert_eq!(list.get_max_scroll_offset(), 0.0, "三行不足一屏 ⇒ 不该还能滚");
        assert!(list.visible_row_range().end <= 3, "绘制区间不得越出视图行数");

        list.set_filter("value", "");
        assert_eq!(list.effective_row_count(), 6, "清空关键词 = 回到全量");
        assert!(list.proxy.is_identity(), "空关键词不该留一张恒等表");
    }

    /// 组合次序（`rebuild_proxy` 里定死的「先排序、后过滤」）：过滤是在排好的序列上挑人要看的行，
    /// 所以结果内部仍保持排序序，而不是回落到数据原序。
    #[test]
    fn sort_then_filter_keeps_sorted_order_inside_the_filtered_set() {
        let mut list = proxy_list();
        list.set_sort("value", "asc");
        list.set_filter("value", "a");
        assert_eq!(view_order(&list), vec!["alice", "charlie", "dave"], "排序序应在过滤结果里保留");
        assert_eq!(list.proxy.order(), &[1usize, 0, 5][..], "compose_orders 出来的那张表");
        // 双射/单射性质由基座金标钉住，这里只断接线后仍成立（映射没在传递中被写坏）。
        for view in 0..list.effective_row_count() {
            let src = list.source_index(view).expect("视图行必须能折回源下标");
            assert_eq!(list.view_index_of(src), Some(view), "视图 {view} → 源 {src} 应可原路折回");
        }
    }

    /// 判据 5 的组件侧读数 + 判据 3 的状态口径：点击过滤集里的某一行，@click 报的 index 与数据
    /// 必须是**源表**里的那一项；`selected_index` 同按源下标落定 ⇒ 之后换排序，高亮跟着数据走，
    /// 而按视图行号编址的悬停则作废（两个口径的分工在此钉死）。
    #[test]
    fn click_reports_source_index_and_selection_follows_the_data_not_the_row() {
        let mut list = proxy_list();
        list.set_filter("value", "a"); // 视图：charlie(源0) alice(源1) dave(源5)
        let view_row = list.get_clicked_item_index(10.0, 60.0).expect("y=60 应命中第二行");
        assert_eq!(view_row, 1, "命中的是视图行号");
        list.pending_press = Some((view_row, 10.0, 60.0));

        let events = list.build_pending_click_events(0);
        let ev = events.first().expect("应派发一条 @click");
        assert_eq!(ev.item_index, Some(1), "回调报源下标 1（alice），不是屏幕行号");
        assert_eq!(ev.item_data.as_deref(), Some("alice"));
        assert_eq!(list.get_selected_index(), Some(1));

        // 换排序：选中跟着「alice」这条数据走，而不是留在第 2 个屏幕位置上。
        list.set_sort("value", "desc");
        assert_eq!(list.get_selected_index(), Some(1), "选中仍是同一条数据");
        assert_eq!(list.view_index_of(1), Some(2), "alice 在 desc 序的过滤集里落到第 3 行");
        assert_eq!(
            list.hovered_index, None,
            "悬停是鼠标位置的投影，按视图行号编址 ⇒ 参数一变必须作废，否则原位置那行白亮着"
        );
    }

    /// 端到端：代理必须真的改到**绘制**上（此前各条断的是取值口）。用 `$name` 行模板看落屏文本序。
    #[test]
    fn render_paints_rows_in_the_proxied_order() {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), text("$name"));
        label.attributes.insert("width".to_string(), px(120.0));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row.attributes.insert("height".to_string(), px(40.0));
        row.children.push(label);

        let mut list = proxy_list();
        list.set_item_layout_template(row);
        list.set_sort("value", "asc");

        let mut probe = RectProbe::new();
        list.render(&mut probe);
        let painted: Vec<String> = probe.texts.drain(..).map(|(_, _, t)| t).collect();
        assert_eq!(
            painted,
            vec!["9", "10", "Bob", "alice", "charlie", "dave"],
            "落屏的行序应与映射表一致（代理没生效就还是数据原序）"
        );
    }

    /// advice §64 门禁①：行结构体带 `name` 字段时，`$name` / `{{name}}` 必须解析到**该字段**，
    /// 不再被保留 token 换成 `display_value()`（后者对无 `value`/空字段名的类型恒空串，
    /// 正是「收藏夹列表整列空白」的成因）。
    #[test]
    fn name_token_resolves_real_name_field_first() {
        #[derive(Clone)]
        struct NamedRow {
            name: String,
            mark: String,
        }
        impl FieldGettable for NamedRow {
            fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
                match name {
                    "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                    "mark" => Some(huiyu_gui_common::Value::String(self.mark.clone())),
                    _ => None,
                }
            }
        }

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.id = "collect_list".into();
        list.set_data(vec![NamedRow { name: "科内收藏夹".into(), mark: "M1".into() }]);

        assert_eq!(list.resolve_template("$name", 0), "科内收藏夹", "`$name` 必须取真实 name 字段");
        assert_eq!(list.resolve_template("{{name}}", 0), "科内收藏夹", "`{{name}}` 同上");
        // 建议 1 的门禁③：非保留名字段一并保住，防重排把逐字段解析挤掉
        assert_eq!(list.resolve_template("$mark", 0), "M1");
    }

    /// advice §64 门禁②：`Vec<String>` 等无 `name` 字段的数据仍走 `display_value()` 旧语义
    /// （钉住零回归——`String::get_value("name")` 恒 `None`，让位后由兜底那一档接管）。
    #[test]
    fn name_token_keeps_display_value_for_plain_strings() {
        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.set_data(vec!["纯文本行".to_string()]);
        assert_eq!(list.resolve_template("$name", 0), "纯文本行");
        assert_eq!(list.resolve_template("{{name}}", 0), "纯文本行");
    }

    /// 行模板显式作用域前缀 `$row.field` 与 `$field` 等价；未知字段/字面 `$100` 保留原文。
    #[test]
    fn dollar_row_prefix_matches_field_form_and_preserves_unknown() {
        #[derive(Clone)]
        struct Row {
            title: String,
            price: String,
        }
        impl FieldGettable for Row {
            fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
                match name {
                    "title" => Some(huiyu_gui_common::Value::String(self.title.clone())),
                    "price" => Some(huiyu_gui_common::Value::String(self.price.clone())),
                    _ => None,
                }
            }
        }

        let mut list = List::new(0.0, 0.0, 300.0, 200.0);
        list.id = "row_scope_list".into();
        list.set_data(vec![Row { title: "苹果".into(), price: "¥12".into() }]);

        assert_eq!(list.resolve_template("$title", 0), "苹果");
        assert_eq!(list.resolve_template("$row.title", 0), "苹果", "`$row.field` 应与 `$field` 等价");
        assert_eq!(list.resolve_template("$row.price", 0), "¥12");
        assert_eq!(
            list.resolve_template("$row.missing", 0),
            "$row.missing",
            "未知字段应保留原文，不吞字面文本"
        );
        assert_eq!(list.resolve_template("$missing", 0), "$missing");
        assert_eq!(list.resolve_template("价格 $100", 0), "价格 $100", "`$100` 等字面量不受影响");

        // 共享扫描器本身（Table 复用同一条路径）同样覆盖等价与保留。
        assert_eq!(
            resolve_dollar_fields_with("A=$a B=$row.b C=$row.none", |name| match name {
                "a" => Some("1".to_string()),
                "b" => Some("2".to_string()),
                _ => None,
            }),
            "A=1 B=2 C=$row.none"
        );
        assert_eq!(
            resolve_row_prefixed_fields("$a|$row.a|$row.b", |name| match name {
                "a" => Some("1".to_string()),
                "b" => Some("2".to_string()),
                _ => None,
            }),
            "$a|1|2",
            "Tree 专用扫描器只替换 `$row.` 前缀形态"
        );
    }

    /// 行模板含 `{{...}}` 时只告警一次（按 作用域+模板 去重），且不改变既有插值行为。
    #[test]
    fn braces_in_row_template_warns_once_without_changing_resolution() {
        let scope = "braces_warn_once_test_scope";
        let template = "{{name}} - {{mark}}";
        warn_braces_in_row_template(scope, template);
        warn_braces_in_row_template(scope, template);
        warn_braces_in_row_template(scope, template);

        let warned = ROW_TEMPLATE_BRACES_WARNED.get().expect("告警表应已初始化");
        let guard = warned.lock().unwrap();
        let key = format!("{scope}\u{1}{template}");
        assert!(guard.contains(&key), "首次出现应登记告警键");
        let count = guard.iter().filter(|k| k.starts_with(&format!("{scope}\u{1}"))).count();
        assert_eq!(count, 1, "同一 作用域+模板 重复调用只应记一次");

        // 不含 `{{` 的模板不登记。
        let plain_scope = "braces_warn_plain_scope";
        warn_braces_in_row_template(plain_scope, "$name");
        assert!(
            !guard.iter().any(|k| k.starts_with(&format!("{plain_scope}\u{1}"))),
            "无 `{{{{` 的模板不应告警"
        );
    }
}
