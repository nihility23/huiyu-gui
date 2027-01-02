#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::shape::Shape;

    /// 记录全部绘制图元，用于断言箭头朝向/颜色/折行真正落到了绘制指令上
    struct Recorder {
        shapes: Vec<Shape>,
    }
    type TrianglePts = ((i32, i32), (i32, i32), (i32, i32));
    type RectFill = (i32, i32, i32, i32, (u8, u8, u8));
    impl Recorder {
        fn new() -> Self {
            Self { shapes: Vec::new() }
        }
        fn triangles(&self) -> Vec<TrianglePts> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Triangle(ShapeAttr(t, _)) => Some(((t.p1.x, t.p1.y), (t.p2.x, t.p2.y), (t.p3.x, t.p3.y))),
                _ => None,
            }).collect()
        }
        fn stroke_lines(&self) -> usize {
            self.shapes.iter().filter(|s| matches!(s, Shape::Line(_))).count()
        }
        fn rect_fills(&self) -> Vec<RectFill> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Rectangle(ShapeAttr(r, attr)) => match &attr.fill_attr {
                    Some(f) => match &f.color_style {
                        ColorStyle::Color(c) => Some((r.x, r.y, r.width, r.height, (c.red, c.green, c.blue))),
                        _ => None,
                    },
                    None => None,
                },
                _ => None,
            }).collect()
        }
        fn texts(&self) -> Vec<(String, String, FontWeight)> {
            self.shapes.iter().filter_map(|s| match s {
                Shape::Text(ShapeAttr(t, _)) => Some((t.content.clone(), t.font.family.clone(), t.font.weight)),
                _ => None,
            }).collect()
        }
    }
    impl Render for Recorder {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes.push(shape);
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
            text.chars().count() as f32 * font_size * 0.58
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

    /// 目标锚点区固定在 (100,100)-(160,120)，与 tooltip.ui 里的演示尺寸同量级
    fn fixture(text: &str, direction: TooltipDirection) -> Tooltip {
        let mut t = Tooltip::new();
        t.text = text.to_string();
        t.direction = direction;
        t.x = 100.0;
        t.y = 100.0;
        t.target_width = 60.0;
        t.target_height = 20.0;
        t.is_visible = true;
        t.fade_in_progress = 1.0;
        t
    }

    /// 箭头顶点必须朝目标伸出（旧实现顶点贴着气泡边缘、底边凸向外，整体倒置）
    #[test]
    fn arrow_apex_points_at_the_target() {
        let t = fixture("上方弹出的提示", TooltipDirection::Top);
        let p = t.plan();
        let s = p.arrow_shape().expect("默认应绘制箭头");
        // 顶点（第二个点）要比底边两点更靠目标一侧：目标在气泡下方 → 顶点 y 更大
        assert!(s.tri[1].1 > s.tri[0].1, "箭头顶点应朝目标伸出，不得倒置");
        // 顶点落在目标上边缘 - gap 处（而不是贴着气泡边）
        assert!((s.tri[1].1 - (t.y - t.gap)).abs() < 1.0, "顶点应指向目标而非停在气泡边缘");
        // 底边内缩一个线宽，正好盖住气泡底边那段边框（消除接缝）
        assert!((s.tri[0].1 - (p.y + p.h - p.border_width)).abs() < 1.0);
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        assert_eq!(r.stroke_lines(), 2, "箭头应补 2 条描边斜边");

        // 左右向同样不得倒置：Left 时气泡在目标左侧，箭头在右边、顶点朝右
        let t2 = fixture("左侧弹出的提示", TooltipDirection::Left);
        let p2 = t2.plan();
        let s2 = p2.arrow_shape().unwrap();
        assert!(s2.tri[1].0 > s2.tri[0].0, "Left 方向的箭头顶点应朝右指向目标");
    }

    /// 角落变体的箭头落点应跟着目标走，并被夹到圆角之外
    #[test]
    fn corner_arrow_follows_target_and_avoids_rounded_corner() {
        let t = fixture("右上角对齐弹出", TooltipDirection::TopRight);
        let p = t.plan();
        let s = p.arrow_shape().unwrap();
        let target_right = t.x + t.target_width;
        assert!((s.tri[1].0 - (target_right - ARROW_CORNER)).abs() < 1.0,
            "角落箭头应落在目标右边缘内侧 16px，而非气泡自算的位置");

        // 圆角很大时（pad = 30 + 3 > 16）落点被夹到圆角外，不会咬掉圆角
        let mut big = fixture("右上角对齐弹出", TooltipDirection::TopRight);
        big.border_radius = 30.0;
        let bp = big.plan();
        let bs = bp.arrow_shape().unwrap();
        let hi = bp.x + bp.w - bp.radius - bp.arrow_size * 0.5;
        assert!((bs.tri[1].0 - hi).abs() < 1.0, "落点应被夹住以免压到圆角");
    }

    /// arrow-color 缺省跟随气泡底色，显式配置后生效
    #[test]
    fn arrow_color_follows_bg_unless_configured() {
        let mut t = fixture("提示", TooltipDirection::Right);
        t.bg_color = Color::rgb(10, 20, 30);
        assert_eq!(t.plan().arrow, Color::rgb(10, 20, 30), "未写 arrow-color 时箭头应跟随底色");
        t.arrow_color = Some(Color::rgb(200, 0, 0));
        assert_eq!(t.plan().arrow, Color::rgb(200, 0, 0));
    }

    /// 关闭箭头后既不画图元，也不在定位上预留那 6px
    #[test]
    fn hiding_arrow_reclaims_its_reserved_space() {
        let mut t = fixture("提示", TooltipDirection::Top);
        let with = t.plan();
        t.show_arrow = false;
        let without = t.plan();
        assert!((without.y - (with.y + t.arrow_size)).abs() < 1.0, "关闭箭头后气泡应贴回 gap 处");
        let mut r = Recorder::new();
        render_bubble(&mut r, &without, 255);
        assert!(r.triangles().is_empty(), "show-arrow: false 不应画出三角形");
        assert_eq!(r.stroke_lines(), 0);
    }

    /// 长文本必须真正折行并逐行绘制（渲染层单个 Text 只有一行高）
    #[test]
    fn long_text_is_wrapped_and_drawn_line_by_line() {
        let mut t = fixture(&"A".repeat(80), TooltipDirection::Top);
        t.max_width = 100.0;
        let p = t.plan();
        assert!(p.lines.len() >= 5, "超宽文本应折行，实际 {} 行", p.lines.len());
        for line in &p.lines {
            assert!(Tooltip::measure_text(line, t.font_size) <= 100.0 + 1e-3, "折行不得超出 max-width");
        }
        assert!(p.h > t.font_size * 2.0, "气泡高度应随行数增长");
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        assert_eq!(r.texts().len(), p.lines.len(), "每行都要单独画一次");
    }

    /// `\n` 应作为硬换行保留
    #[test]
    fn newline_makes_a_hard_break() {
        let t = fixture("第一行\n第二行", TooltipDirection::Top);
        let p = t.plan();
        assert_eq!(p.lines, vec!["第一行".to_string(), "第二行".to_string()]);
    }

    /// 边框用「外层铺边框色 + 内层铺底色」而非 stroke，避免整数截断毛边
    #[test]
    fn bubble_body_uses_layered_rects_for_border() {
        let t = fixture("提示", TooltipDirection::Bottom);
        let p = t.plan();
        let mut r = Recorder::new();
        render_bubble(&mut r, &p, 255);
        let fills = r.rect_fills();
        assert_eq!(fills.len(), 2, "应为外层边框色 + 内层底色");
        assert_eq!(fills[0].4, (t.border_color.red, t.border_color.green, t.border_color.blue));
        assert_eq!(fills[1].4, (t.bg_color.red, t.bg_color.green, t.bg_color.blue));
        assert_eq!(fills[1].0, (p.x + p.border_width) as i32, "内层应内缩一个线宽");
        assert_eq!(fills[0].4, (90, 90, 105), "缺省边框色");
    }

    /// `border-width: 0` 时应只铺一层底色，不再多铺一层边框色
    #[test]
    fn zero_border_width_draws_single_fill() {
        let mut t = fixture("提示", TooltipDirection::Top);
        t.border_width = 0.0;
        let mut r = Recorder::new();
        render_bubble(&mut r, &t.plan(), 255);
        assert_eq!(r.rect_fills().len(), 1);
    }

    /// Overlay 刷新区应紧贴气泡 + 箭头，不再把 gap 那段空白也算进去
    #[test]
    fn overlay_bounds_cover_arrow_but_not_gap() {
        let t = fixture("提示", TooltipDirection::Top);
        let p = t.plan();
        let (bx, by, bw, bh) = p.overlay_bounds();
        assert_eq!((bx, by), (p.x, p.y));
        assert_eq!(bw, p.w);
        assert!((bh - (p.h + p.arrow_size)).abs() < 1e-3);
        assert!(bh < p.h + p.arrow_size + t.gap, "不应包含 gap 空白");
    }

    /// DSL 样式属性必须由工厂臂消费（此前颜色/字体全部写死，一个都读不到）
    #[test]
    fn dsl_style_attrs_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::locate::locate;
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Tooltip {
            text: "样式提示" direction: bottom bg-color: #2b6cb0 border-color: #90cdf4
            border-width: 2px text-color: #e6fffa arrow-color: #f56565 border-radius: 10px
            arrow-size: 9px show-arrow: false font-family: "SimSun" font-weight: bold
            padding-h: 14px padding-v: 8px max-width: 160px gap: 12 delay: 200
            width: 80px height: 24px
        }"#;
        let comps = parse_layout(src);
        let layouts = locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Tooltip 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let tip = guard.as_any_mut().downcast_mut::<Tooltip>().expect("应为 Tooltip");
        assert_eq!(tip.bg_color, Color::rgb(0x2b, 0x6c, 0xb0));
        assert_eq!(tip.border_color, Color::rgb(0x90, 0xcd, 0xf4));
        assert_eq!(tip.text_color, Color::rgb(0xe6, 0xff, 0xfa));
        assert_eq!(tip.arrow_color, Some(Color::rgb(0xf5, 0x65, 0x65)));
        assert_eq!(tip.border_width, 2.0);
        assert_eq!(tip.border_radius, 10.0);
        assert_eq!(tip.arrow_size, 9.0);
        assert!(!tip.show_arrow, "DSL `show-arrow: false` 应关掉箭头");
        assert_eq!(tip.font_family, "SimSun");
        assert_eq!(tip.font_weight, FontWeight::Bold);
        assert_eq!(tip.padding_h, 14.0);
        assert_eq!(tip.padding_v, 8.0);
        assert_eq!(tip.max_width, 160.0);
        assert_eq!(tip.gap, 12.0);
        assert_eq!(tip.delay_ms, 200);
        assert_eq!(tip.direction, TooltipDirection::Bottom);
    }

    /// `{{}}` 绑定与设计器实时改属性走 `set_attr`：trait 默认实现只认 width/height，
    /// 不 override 会让设计器里 `Tooltip { text: {{undo_text}} }` 静默失效。
    #[test]
    fn set_attr_applies_bindings_and_keeps_common_attrs() {
        let mut t = Tooltip::new();
        t.set_attr("text", "绑定后的提示");
        t.set_attr("direction", "right-top");
        t.set_attr("bg-color", "#ff0000");
        t.set_attr("font-weight", "bold");
        t.set_attr("show-arrow", "false");
        t.set_attr("border-radius", "12px");
        t.set_attr("width", "120px");
        assert_eq!(t.text, "绑定后的提示");
        assert_eq!(t.direction, TooltipDirection::RightTop);
        assert_eq!(t.bg_color, Color::rgb(255, 0, 0));
        assert_eq!(t.font_weight, FontWeight::Bold);
        assert!(!t.show_arrow);
        assert_eq!(t.border_radius, 12.0);
        assert_eq!(t.target_width, 120.0, "width 应仍由公共属性路径落到目标区宽度");

        // arrow-color 传空串 → 恢复跟随底色
        t.set_attr("arrow-color", "");
        assert_eq!(t.arrow_color, None);
    }
}
