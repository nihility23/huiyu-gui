#[cfg(test)]
mod tests {
    use super::*;

    /// 验证 `h-align`/`v-align` 与四向 `padding-*` 经 `BindableWidget` 宏接线回填，且带 px 的值被 `parse_f32` 剥离。
    /// 这是 home.ui 左导航按钮「图标+文字」对齐与工具条图标按钮四周留白生效的前提。
    #[test]
    fn h_align_and_padding_left_are_bound() {
        let mut b = Button::new(0.0, 0.0, 200.0, 32.0, "示例与教程");
        // 默认零回归：未指定即空串/0.0（render 走居中分支）。
        assert_eq!(b.h_align, "");
        assert_eq!(b.v_align, "");
        assert_eq!(b.padding_left, 0.0);
        assert_eq!(b.padding_right, 0.0);
        assert_eq!(b.padding_top, 0.0);
        assert_eq!(b.padding_bottom, 0.0);
        // DSL kebab 属性名应命中宏生成的 match 分支。
        assert!(b.set_bound_attr("h-align", "left"));
        assert_eq!(b.h_align, "left");
        assert!(b.set_bound_attr("v-align", "top"));
        assert_eq!(b.v_align, "top");
        // padding-* 带 px：parse_f32 应剥离单位为对应数值（与 font-size:13px 同路径）。
        assert!(b.set_bound_attr("padding-left", "10px"));
        assert_eq!(b.padding_left, 10.0);
        assert!(b.set_bound_attr("padding-right", "8px"));
        assert_eq!(b.padding_right, 8.0);
        assert!(b.set_bound_attr("padding-top", "4px"));
        assert_eq!(b.padding_top, 4.0);
        assert!(b.set_bound_attr("padding-bottom", "6px"));
        assert_eq!(b.padding_bottom, 6.0);
    }

    /// 换肤重放经 `set_widget_attr` 下发伪类运行期键（style::PSEUDO_STYLE_PROPS 的第 4 列）。
    /// 未给这些字段加 `#[bind]` 时，切换主题只会重建静态底色，Button 的 `:hover` 色仍停在
    /// 首次建件时的旧皮肤色——实测「切完主题后悬浮进入按钮不整体变色」即此根因。
    #[test]
    fn pseudo_class_style_attrs_replay_at_runtime() {
        use crate::component::widget::widget_trait::Widget;

        let mut b = Button::new(0.0, 0.0, 100.0, 30.0, "进入 →");
        b.set_attr("hover-bg-color", "#2f6fed");
        b.set_attr("hover-border-color", "#2f6fed");
        b.set_attr("hover-text-color", "#ffffff");
        assert_eq!(b.hover_bg_color.as_deref(), Some("#2f6fed"));
        assert_eq!(b.hover_border_color.as_deref(), Some("#2f6fed"));
        assert_eq!(b.hover_text_color.as_deref(), Some("#ffffff"));
        b.set_attr("pressed-bg-color", "#1d56d0");
        assert_eq!(b.pressed_bg_color.as_deref(), Some("#1d56d0"));
    }

    /// DSL **静态腿**（经 `create_widget` 工厂臂）：Button 臂此前从未读过 `h-align`/`v-align`，
    /// 于是静态写法静默无效、而 `{{}}` 绑定却能通（`String` 字段走派生宏白名单）——
    /// 「同一属性一条腿通一条腿断」比两条都断更难查。本测试钉住补上的那条腿。
    ///
    /// 同时钉住**缺省即居中**的判据：未声明时两轴留空串，由 render 的 center 分支兜住
    /// （故既有页面逐像素不变）。顺带验 `gravity`/`align` 双轴简写在本件上等价生效。
    #[test]
    fn dsl_align_attrs_reach_the_button_and_default_to_center() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| -> (String, String) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
            (b.h_align.clone(), b.v_align.clone())
        };

        let (h, v) = build(r#"Button { text: "提交" width: 120px height: 36px }"#);
        assert_eq!(
            (h.as_str(), v.as_str()),
            ("", ""),
            "未声明对齐应留空串，交给 render 的 center 分支（缺省居中的判据）"
        );

        assert_eq!(build(r#"Button { h-align: left }"#).0, "left", "静态 h-align 应落到字段");
        assert_eq!(build(r#"Button { v-align: top }"#).1, "top", "静态 v-align 应落到字段");
        // 双轴简写只覆盖声明到的那一轴，未声明轴保持缺省空串
        let (gh, gv) = build(r#"Button { gravity: right }"#);
        assert_eq!(
            (gh.as_str(), gv.as_str()),
            ("right", ""),
            "gravity 声明水平轴时不应把垂直轴拽成某个方位"
        );
    }

    /// 对齐属性的**渲染实证**（字段写对不等于画对）：缺省整块内容水平垂直居中；
    /// `left`/`right` 关于居中位严格对称——该对称式与边框宽无关，故不依赖
    /// `actual_border_width` 的具体取值，主题换边框也不会误断。
    #[test]
    fn render_centers_content_by_default_and_honors_align() {
        // 无图标 ⇒ group 宽即文字宽；RecordingRender 按 chars*8 度量，"示例" = 16。
        let pos = |h: Option<&str>, v: Option<&str>| -> (i32, i32) {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            if let Some(a) = h {
                b.set_attr("h-align", a);
            }
            if let Some(a) = v {
                b.set_attr("v-align", a);
            }
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元")
        };

        let (cx, cy) = pos(None, None);
        assert_eq!(cx, (200 - 16) / 2, "缺省应水平居中起排，且该值与边框宽无关");

        let (lx, _) = pos(Some("left"), None);
        let (rx, _) = pos(Some("right"), None);
        assert!(lx < cx && cx < rx, "left/center/right 三档应依次右移: {lx} < {cx} < {rx}");
        assert_eq!(lx + rx, 2 * cx, "left 与 right 应关于居中位对称");

        let (_, ty) = pos(None, Some("top"));
        let (_, by) = pos(None, Some("bottom"));
        assert!(ty < cy && cy < by, "垂直三档应依次下移且缺省居中: {ty} < {cy} < {by}");
    }

    /// 静态 padding 腿的**字段实证**：走 `parse_layout → locate → create_widget` 全链，
    /// 覆盖四边声明、CSS 简写回落与下划线别名（三者都由主引擎 `get_padding` 单点负责）。
    #[test]
    fn dsl_padding_attrs_reach_the_button() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let built = |src: &str| -> (f32, f32, f32, f32) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
            (b.padding_left, b.padding_top, b.padding_right, b.padding_bottom)
        };

        assert_eq!(
            built(r#"Button { text: "提" width: 120px height: 36px }"#),
            (0.0, 0.0, 0.0, 0.0),
            "未声明四边必须保持 0——render 的 left_edge 落回边框宽，既有按钮逐像素不变（零回归判据）"
        );
        assert_eq!(built(r#"Button { padding-left: 10px }"#), (10.0, 0.0, 0.0, 0.0), "静态 padding-left 应落到字段");
        assert_eq!(built(r#"Button { padding-bottom: 6 }"#).3, 6.0, "不带单位的值同样应识别");
        assert_eq!(built(r#"Button { padding_left: 8px }"#).0, 8.0, "下划线别名与 kebab 同口径");
        assert_eq!(built(r#"Button { padding: 12px }"#), (12.0, 12.0, 12.0, 12.0), "简写单值四边同值");
        assert_eq!(built(r#"Button { padding: 6px 12px }"#), (12.0, 6.0, 12.0, 6.0), "简写双值 = [垂直, 水平]");
        assert_eq!(built(r#"Button { padding-top: 4px padding: 20px }"#).1, 4.0, "四边声明优先于简写");
    }

    /// padding 的**渲染实证**：内缘取 `max(边框宽, padding)`，故断言一律用「两次 padding 的差值」
    /// —— 边框宽在两次间恒定，差值里自然抵消，结论不依赖主题取多少描边。
    #[test]
    fn dsl_padding_shifts_the_rendered_content() {
        let draw_x = |h: &str, pl: f32, pr: f32| -> i32 {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            b.set_attr("h-align", h);
            b.padding_left = pl;
            b.padding_right = pr;
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元").0
        };
        let draw_y = |v: &str, pt: f32, pb: f32| -> i32 {
            let mut b = Button::new(0.0, 0.0, 200.0, 40.0, "示例");
            b.set_attr("v-align", v);
            b.padding_top = pt;
            b.padding_bottom = pb;
            let mut r = RecordingRender::new();
            b.render(&mut r);
            r.text_pos.expect("应画过一个文本图元").1
        };

        assert_eq!(draw_x("left", 30.0, 0.0) - draw_x("left", 10.0, 0.0), 20, "贴左时 padding-left 差值应逐像素转化为内容位移");
        assert_eq!(draw_x("right", 0.0, 30.0) - draw_x("right", 0.0, 10.0), -20, "贴右时 padding-right 应把内容往回顶");
        assert_eq!(draw_y("top", 30.0, 0.0) - draw_y("top", 10.0, 0.0), 20, "贴顶时 padding-top 应生效");
        assert_eq!(draw_y("bottom", 0.0, 24.0) - draw_y("bottom", 0.0, 8.0), -16, "贴底时 padding-bottom 应生效");

        // 对称内缩只收窄可用区、不移中心：这是「padding 不会莫名破坏默认居中」的护栏。
        assert_eq!(
            draw_x("center", 20.0, 20.0),
            draw_x("center", 0.0, 0.0),
            "左右等值 padding 不应移动居中位"
        );
        assert_eq!(
            draw_y("center", 12.0, 12.0),
            draw_y("center", 0.0, 0.0),
            "上下等值 padding 不应移动居中位"
        );
    }

    /// `type` / `plain` / `round` / `circle` 经派生宏接线回填；`round`/`circle` 覆盖 `border-radius`
    /// 取短边一半（胶囊/正圆），关闭后恢复按 `border-radius` 取圆角且不超短边一半。
    #[test]
    fn type_plain_round_circle_are_bound_and_drive_radius() {
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "主要按钮");
        // 缺省零回归：不填任何新属性时为空串 / false。
        assert_eq!(b.btn_type, "");
        assert!(!b.is_plain && !b.is_round && !b.is_circle);

        assert!(b.set_bound_attr("type", "primary"));
        assert_eq!(b.btn_type, "primary");
        assert!(b.set_bound_attr("plain", "true"));
        assert!(b.is_plain);
        assert!(b.set_bound_attr("round", "1"));
        assert!(b.is_round);
        assert!(b.set_bound_attr("circle", "true"));
        assert!(b.is_circle);

        b.border_radius = 6.0;
        assert_eq!(b.effective_radius(), 20.0, "round/circle 应取短边一半");
        b.is_circle = false;
        b.is_round = false;
        assert_eq!(b.effective_radius(), 6.0, "关闭后回落到 border-radius");
        b.border_radius = 100.0;
        assert_eq!(b.effective_radius(), 20.0, "border-radius 不得超过短边一半");
    }

    /// 语义色对齐 Element UI：实心 = 主色 + 白字；plain = light-9 浅底 + 主色文字；
    /// plain 悬停反转为实心；未指定 type 时不做任何推导（零回归）。
    #[test]
    fn type_palette_matches_element() {
        let rgb = |c: Color| (c.red, c.green, c.blue);

        let solid = ButtonType::Primary.colors(false, BtnTypeState::Normal).unwrap();
        assert_eq!(rgb(solid.bg), (64, 158, 255));
        assert_eq!(rgb(solid.border), (64, 158, 255));
        assert_eq!(rgb(solid.text), (255, 255, 255));

        let plain = ButtonType::Success.colors(true, BtnTypeState::Normal).unwrap();
        assert_eq!(rgb(plain.bg), (240, 249, 235), "plain 常规态取 Element light-9");
        assert_eq!(rgb(plain.text), (103, 194, 58), "plain 常规态文字为主色");

        let plain_hover = ButtonType::Success.colors(true, BtnTypeState::Hover).unwrap();
        assert_eq!(rgb(plain_hover.bg), (103, 194, 58), "plain 悬停反转为实心");
        assert_eq!(rgb(plain_hover.text), (255, 255, 255));

        // 禁用态：实心淡化为主色 light-5 + 白字；plain 保留极浅底、文字为主色淡化后的颜色。
        let solid_disabled = ButtonType::Primary.colors(false, BtnTypeState::Disabled).unwrap();
        assert_eq!(rgb(solid_disabled.bg), (159, 206, 255));
        assert_eq!(rgb(solid_disabled.text), (255, 255, 255));
        let plain_disabled = ButtonType::Primary.colors(true, BtnTypeState::Disabled).unwrap();
        assert_eq!(rgb(plain_disabled.bg), (236, 245, 255), "plain 禁用保持 Element light-9 底");
        assert_eq!(rgb(plain_disabled.text), (159, 206, 255), "plain 禁用文字为主色淡化后颜色");

        // 未知取值 / 空串均按「未指定」处理，不影响历史外观。
        assert!(ButtonType::from_dsl("").is_none());
        assert!(ButtonType::from_dsl("whatever").is_none());
        assert!(ButtonType::None.colors(false, BtnTypeState::Normal).is_none());
    }

    /// 换肤：`type: "primary"` 与 `type: "default"` 悬停强调色随主题 primary_color 联动。
    #[test]
    fn type_palette_follows_theme_primary() {
        let green = Color::rgb(24, 160, 88);
        let normal = ButtonType::Primary.colors_with_primary(false, BtnTypeState::Normal, green).unwrap();
        assert_eq!((normal.bg.red, normal.bg.green, normal.bg.blue), (24, 160, 88));
        let hover = ButtonType::Primary.colors_with_primary(false, BtnTypeState::Hover, green).unwrap();
        assert!(hover.bg.green > normal.bg.green, "悬停应向白提亮主色");
        let def_hover = ButtonType::Default.colors_with_primary(false, BtnTypeState::Hover, green).unwrap();
        assert_eq!((def_hover.text.red, def_hover.text.green, def_hover.text.blue), (24, 160, 88));
        let plain = ButtonType::Primary.colors_with_primary(true, BtnTypeState::Normal, green).unwrap();
        assert_eq!((plain.text.red, plain.text.green, plain.text.blue), (24, 160, 88));
    }

    /// 记录首个矩形绘制的填充/描边/圆角，用于验证 type 配色与形状真正落到绘制指令上。
    struct RecordingRender {
        fill: Option<ColorStyle>,
        stroke_width: Option<u32>,
        radius_px: Option<i32>,
        /// 首个**文本**图元的填充色（选中态底色与字色必须联动，光看矩形分不出来）
        text_fill: Option<ColorStyle>,
        /// 首个**文本**图元的落点（对齐属性的生效与否最终要看这个坐标，而非字段值）
        text_pos: Option<(i32, i32)>,
        /// 首个矩形的描边色（仅圆角合并绘制路径下会拿到， 验边框与底色同源）
        stroke_color: Option<ColorStyle>,
    }
    impl RecordingRender {
        fn new() -> Self {
            Self { fill: None, stroke_width: None, radius_px: None, text_fill: None, text_pos: None, stroke_color: None }
        }
        fn fill_rgb(&self) -> (u8, u8, u8) {
            match self.fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("首个矩形应为纯色填充"),
            }
        }
        /// 含 alpha 的取色： 要断言「不画」（alpha=0）与「铺实底」（alpha=255）的差别，
        /// 只看 rgb 分不出这两者（`transparent` 解析成 `rgba(0,0,0,0)`）。
        fn fill_rgba(&self) -> (u8, u8, u8, u8) {
            match self.fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue, c.alpha),
                _ => panic!("首个矩形应为纯色填充"),
            }
        }
        /// 文字色（取首个文本图元）。
        fn text_rgb(&self) -> (u8, u8, u8) {
            match self.text_fill.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("应画过一个纯色填充的文本图元（text 为空时不会有）"),
            }
        }
        /// 描边色（仅 `border_radius > 0` 的合并路径会记到）。
        fn stroke_rgb(&self) -> (u8, u8, u8) {
            match self.stroke_color.as_ref() {
                Some(ColorStyle::Color(c)) => (c.red, c.green, c.blue),
                _ => panic!("应记到纯色描边（圆角合并路径）"),
            }
        }
    }
    impl Render for RecordingRender {
        fn draw_shape(&mut self, shape: Shape) {
            // 文本图元：只记首个（按钮只有一行文字），底色矩形另记，互不干扰。
            if let Shape::Text(ShapeAttr(text, attr)) = shape {
                if self.text_pos.is_none() {
                    self.text_pos = Some((text.x, text.y));
                }
                if self.text_fill.is_none()
                    && let Some(f) = attr.fill_attr {
                        self.text_fill = Some(f.color_style);
                    }
                return;
            }
            // 按钮的背景恒为首个矩形，后续（左侧竖条/文字）无需记录。
            if self.fill.is_some() {
                return;
            }
            if let Shape::Rectangle(ShapeAttr(rect, attr)) = shape {
                if let Some(f) = attr.fill_attr {
                    self.fill = Some(f.color_style);
                }
                if let Some(s) = attr.stroke_attr {
                    self.stroke_width = Some(s.line_width);
                    self.stroke_color = Some(s.color_style);
                }
                self.radius_px = rect.radius.map(|r| match r.top_left {
                    huiyu_gui_ui::style::unit::Unit::Px(v) => v,
                    _ => -1,
                });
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

    /// 验 type 配色/形状真落到绘制指令：实心主色、plain 浅底、circle 半短边半径，
    /// 且显式 background-color 压过 type 推导。
    #[test]
    fn render_applies_type_colors_and_shapes() {
        let mut solid = Button::new(0.0, 0.0, 120.0, 40.0, "主要按钮");
        solid.btn_type = "primary".to_string();
        solid.border_radius = 4.0;
        let mut r = RecordingRender::new();
        solid.render(&mut r);
        assert_eq!(r.fill_rgb(), (64, 158, 255), "实心主要按钮背景应为 #409EFF");
        assert_eq!(r.stroke_width, Some(1), "type 按钮缺省 1px 描边");
        assert_eq!(r.radius_px, Some(4));

        let mut plain = Button::new(0.0, 0.0, 120.0, 40.0, "成功按钮");
        plain.btn_type = "success".to_string();
        plain.is_plain = true;
        let mut r = RecordingRender::new();
        plain.render(&mut r);
        assert_eq!(r.fill_rgb(), (240, 249, 235), "plain 成功按钮取 Element light-9 底色");

        let mut circle = Button::new(0.0, 0.0, 40.0, 40.0, "");
        circle.btn_type = "danger".to_string();
        circle.is_plain = true;
        circle.is_circle = true;
        let mut r = RecordingRender::new();
        circle.render(&mut r);
        assert_eq!(r.radius_px, Some(20), "circle 取短边一半，忽略 border-radius");

        let mut custom = Button::new(0.0, 0.0, 120.0, 40.0, "自定义");
        custom.btn_type = "primary".to_string();
        custom.bg_color = Some("#123456".to_string());
        let mut r = RecordingRender::new();
        custom.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x12, 0x34, 0x56), "显式 background-color 优先于 type");

        // 未指定 type：保留历史缺省（2px 描边），不触发任何 type 推导。
        let legacy = Button::new(0.0, 0.0, 120.0, 40.0, "普通");
        let mut r = RecordingRender::new();
        legacy.render(&mut r);
        assert_eq!(r.stroke_width, Some(2));

        // 禁用态：主色向白淡化 50%（Element disabled 观感）。
        let mut disabled = Button::new(0.0, 0.0, 120.0, 40.0, "禁用按钮");
        disabled.btn_type = "primary".to_string();
        disabled.is_disabled = true;
        disabled.border_radius = 4.0;
        let mut r = RecordingRender::new();
        disabled.render(&mut r);
        assert_eq!(r.fill_rgb(), (159, 206, 255), "禁用态应取主色 lighten 50%");
    }

    /// `create_widget` 应消费 `type`/`plain`/`round`/`circle` 与 `disabled`；未写 `border-radius` 时
    /// type 按钮缺省 4px 圆角（与 Element 观感一致）。
    #[test]
    fn dsl_type_attrs_are_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Button { type: "danger" plain: true disabled: true width: 100px height: 32px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.btn_type, "danger");
        assert!(b.is_plain);
        assert!(b.is_disabled, "DSL `disabled: true` 应由工厂臂落到 is_disabled");
        assert!(!b.is_enabled());
        assert_eq!(b.border_radius, 4.0, "type 按钮未写 border-radius 时应缺省 4px");

        // 未写 type 时保持历史方角（border-radius 缺省 0）。
        let comps = parse_layout(r#"Button { text: "普通" width: 80px height: 30px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.btn_type, "");
        assert_eq!(b.border_radius, 0.0);
    }

    /// `:hover` / `:active` 伪类块存在但未声明 `background-color` 时，工厂应默认注入 `transparent`，
    /// 而非让该状态回落主题底色（把自定义/透明底盖成主题白底，此前须手写 `transparent`）。
    /// 显式声明的底色、以及完全没有伪类块的情形均不受影响（零回归）。
    #[test]
    fn pseudo_block_without_bg_defaults_to_transparent() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Button 应创建成功");
            let mut guard = ptr.lock().unwrap();
            guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button").hover_bg_color.clone()
        };

        // hover 块只改文字色、未写背景 → 背景默认透明
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :hover { color: #ffffff } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        assert_eq!(b.hover_bg_color.as_deref(), Some("transparent"), ":hover 未写背景应默认透明");

        // active 块只改文字色、未写背景 → 背景默认透明
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :active { color: #ffffff } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        assert_eq!(b.active_bg_color.as_deref(), Some("transparent"), ":active 未写背景应默认透明");

        // hover 显式写了命名色背景（走 AttrValue::String）→ 不得被透明默认覆盖
        let explicit = build(r#"Button { :hover { background-color: gray } }"#);
        assert_eq!(explicit.as_deref(), Some("gray"), "显式 :hover 背景不得被覆盖为透明");

        // 完全没有 :hover 块 → 保持 None（沿用主题 hover 反馈，零回归）
        let none_block = build(r#"Button { text: "普通" }"#);
        assert_eq!(none_block, None, "无 :hover 块时不应注入透明（保留主题 hover 反馈）");
    }

    /// 门禁：**取消选中后必须擦掉上一帧的选中底色**。
    ///
    /// 病例（ecg-mis 统计分析页 `active-group` 标签条）：常态 `background-color: transparent`，
    /// 增量帧只重画脏件、无人替它清底 ⇒ 切走的那个标签仍留着上一帧的高亮底，看上去「两个标签
    /// 同时亮」。修复口径与 Label/CheckBox 一致：本帧底色解析成「不画」时，用构建期沿父链算出的
    /// 继承纯色铺满自身矩形（全量帧下该矩形本就是祖先色铺成，逐像素不变）。
    #[test]
    fn transparent_bg_erases_previous_frame_with_inherited_backdrop() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.active_bg_color = Some("#409eff".to_string());
        b.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(255, 255, 255))));

        // 选中帧：底色非「不画」，清底逻辑一律不介入
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (64, 158, 255, 255), "选中态底色不得被继承底色覆盖");

        // 取消选中帧（病例现场）：常态 transparent 现按祖先白底铺满，旧高亮被擦除
        b.is_active = false;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (255, 255, 255, 255), "取消选中后须以祖先纯色擦掉上一帧底色");
    }

    /// 零回归：没有可继承的祖先纯色（未走工厂构建路径、或祖先全透明）时保持「不画」，
    /// 不得凭空把按钮铺成主题白底——那会在渐变/图片容器上挖出实块。
    #[test]
    fn transparent_bg_without_inherited_backdrop_stays_unpainted() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba().3, 0, "无继承底色时仍须「不画」");
    }

    /// 继承来源的两臂：`ThemeSurface` 是「祖先链被渐变/图片打断」的标记位，铺纯色比残留更糟 ⇒ 不擦；
    /// `ThemeBackground` 是「无底 Window」的主题兜底播种，此处整页背景本就是该色 ⇒ 照擦。
    #[test]
    fn inherited_backdrop_arms_respect_gradient_and_theme() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.set_inherited_bg(Some(BgSource::ThemeSurface));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba().3, 0, "祖先为渐变/图片时不得铺实底");

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("transparent".to_string());
        b.set_inherited_bg(Some(BgSource::ThemeBackground));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        let theme = crate::theme::get_theme();
        let c = theme.background_color;
        assert_eq!(
            r.fill_rgba(),
            (c.red, c.green, c.blue, c.alpha),
            "无底 Window 下的按钮应按主题背景色擦除"
        );
    }

    /// 半透明底色（0 < alpha < 255）不参与改写：它确实在与下层合成，换成祖先纯色会把
    /// 「半透明玻璃底」变成实底，属于观感回归。
    #[test]
    fn semi_transparent_bg_is_not_rewritten() {
        use crate::component::widget::label::BgSource;

        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "半透");
        b.bg_color = Some("#80808080".to_string());
        b.set_inherited_bg(Some(BgSource::Explicit(Color::rgb(255, 255, 255))));
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgba(), (0x80, 0x80, 0x80, 0x80), "半透明底色须原样保留");
    }

    /// （/-2）门禁：只写 `active` / `active-group`、整条没写 `:active` 块时，
    /// 选中态不得再兜底成「常态灰底 + 常态白字」（那就是报障截图里的「浅灰底白字、几乎看不清」），
    /// 而应拿到一套自洽的强调色：**primary 底 + primary 边 + on-primary 字**（三者联动、不能各回各档）。
    #[test]
    fn active_without_active_block_falls_back_to_coherent_primary_pair() {
        let theme = crate::theme::get_theme();

        // 病例原样：常态「蓝底白字」的开关按钮，未写任何 `:active`
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "班次");
        b.bg_color = Some("#409eff".to_string());
        b.text_color = Some("#ffffff".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);

        let p = theme.primary_color;
        let o = theme.on_primary_color;
        assert_eq!(r.fill_rgb(), (p.red, p.green, p.blue), "缺 `:active` 块时选中底色应取主题 primary（而非灰）");
        assert_eq!(r.stroke_rgb(), (p.red, p.green, p.blue), "边框与底色同源，否则蓝块外圈露一圈灰边");
        assert_eq!(r.text_rgb(), (o.red, o.green, o.blue), "底色来自兜底 primary 时字色必须联动取 on-primary");
    }

    /// 零回归（的反面）：底色**不是**兜底来的（DSL 显式写了 `:active { background-color }`）
    /// 时不得动字色链路——仍沿用常态 `color`。否则就是擅自改掉作者写好的配色方案。
    #[test]
    fn explicit_active_bg_keeps_normal_text_color() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.text_color = Some("#303133".to_string());
        b.active_bg_color = Some("#1b1e26".to_string());
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x1b, 0x1e, 0x26), "显式 `:active` 底色优先于一切兜底");
        assert_eq!(r.text_rgb(), (0x30, 0x31, 0x33), "底色为显式时不得劫走字色（沿用常态 color）");
    }

    /// 显式 `:active` 的三色均仍优先（改造后仅接管「一个都没写」那一档）。
    #[test]
    fn explicit_active_colors_still_win() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "标签");
        b.bg_color = Some("#ffffff".to_string());
        b.text_color = Some("#606266".to_string());
        b.active_bg_color = Some("#123456".to_string());
        b.active_border_color = Some("#abcdef".to_string());
        b.active_text_color = Some("#f0f0f0".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x12, 0x34, 0x56));
        assert_eq!(r.stroke_rgb(), (0xab, 0xcd, 0xef));
        assert_eq!(r.text_rgb(), (0xf0, 0xf0, 0xf0));
    }

    /// `type` 按钮自带成套配色，不参与本次兜底（零回归）。该用例同时钉住
    /// `active_bg_is_fallback` 的判据含「无 type」——否则会把 on-primary 误压到 plain 按钮的浅底上。
    #[test]
    fn type_button_active_state_is_untouched_by_fallback() {
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "主要");
        b.btn_type = "primary".to_string();
        b.is_plain = true;
        b.text_color = Some("#606266".to_string());
        b.border_radius = 4.0;
        b.is_active = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        let t = ButtonType::Primary.colors(true, BtnTypeState::Active).unwrap();
        assert_eq!(r.fill_rgb(), (t.bg.red, t.bg.green, t.bg.blue), "type 推导底色优先于兜底 primary");
        // 常态 `color` 压在 type 推导字色之上是改造前就存在的链路（本次不得改动它）；
        // 要钉的是「不会被 on-primary 劫走」。
        assert_eq!(r.text_rgb(), (0x60, 0x62, 0x66), "兜底联动不得介入 type 档");

        // 不写常态 `color` 时，type 推导字色照旧生效（同样不被兜底覆盖）。
        let mut bare = Button::new(0.0, 0.0, 120.0, 40.0, "主要");
        bare.btn_type = "primary".to_string();
        bare.is_plain = true;
        bare.border_radius = 4.0;
        bare.is_active = true;
        let mut r = RecordingRender::new();
        bare.render(&mut r);
        assert_eq!(r.text_rgb(), (t.text.red, t.text.green, t.text.blue), "无显式字色时 type 推导字色仍生效");
    }

    /// 未选中档逐像素不变（兜底只发生在 active 臂）。
    #[test]
    fn normal_state_rendering_is_unchanged() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "班次");
        b.bg_color = Some("#409eff".to_string());
        b.text_color = Some("#ffffff".to_string());
        b.active_bg_color = Some("#123456".to_string());
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x40, 0x9e, 0xff), "常态仍画 DSL 底色");
        assert_eq!(r.text_rgb(), (0xff, 0xff, 0xff), "常态仍画 DSL 字色");
    }

    /// `:hover` 伪类块的底色/边框/文字此前只匹配 `AttrValue::String`，导致 hex 字面量（词法解析为
    /// `AttrValue::Color`）被静默忽略、回落主题色。改用 `pseudo_color`（同时兼容 Color 与 String）后，
    /// `:hover { background-color: #xxxxxx }` 等应正常落到对应字段。
    #[test]
    fn hover_pseudo_colors_accept_hex_literals() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(
            r#"Button { width: 100px; height: 40px; :hover { background-color: #3a4050; border-color: #6ba1ff; color: #ffffff } }"#,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().expect("应为 Button");
        assert_eq!(b.hover_bg_color.as_deref(), Some("#3a4050"), ":hover hex 底色应生效");
        assert_eq!(b.hover_border_color.as_deref(), Some("#6ba1ff"), ":hover hex 边框色应生效");
        assert_eq!(b.hover_text_color.as_deref(), Some("#ffffff"), ":hover hex 文字色应生效");
    }

    /// 渲染侧验证：提取到 hex `:hover` 底色后，悬停时应真正绘制为该颜色（而非回落主题色）。
    #[test]
    fn hex_hover_bg_is_painted_on_hover() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        let comps = parse_layout(r#"Button { background-color: #1b1e26; :hover { background-color: #3a4050 } }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0).unwrap();
        let mut guard = ptr.lock().unwrap();
        let b = guard.as_any_mut().downcast_mut::<Button>().unwrap();
        b.is_hovered = true;
        let mut r = RecordingRender::new();
        b.render(&mut r);
        assert_eq!(r.fill_rgb(), (0x3a, 0x40, 0x50), "悬停时应绘制 hex :hover 底色 #3a4050");
    }

    /// 端到端验证真实 designer 资源：`:hover { background-color: #hex }` 现能被工厂提取为 hex 串。
    /// 改造前 hex 被词法解析成 `AttrValue::Color`、而 hover 只认 `AttrValue::String` ⇒ 静默回落主题色。
    #[test]
    fn designer_ui_hex_hover_colors_are_extracted() {
        use huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue, Component};

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("huiyu-gui-designer")
            .join("assets")
            .join("ui")
            .join("designer.ui");
        let src = std::fs::read_to_string(&path).expect("应能读取 designer.ui");
        let roots = parse_layout(&src);

        fn collect<'a>(c: &'a Component, out: &mut Vec<&'a Component>) {
            if c.tag == "Button" {
                out.push(c);
            }
            for ch in &c.children {
                collect(ch, out);
            }
        }
        let mut buttons = Vec::new();
        for r in &roots {
            collect(r, &mut buttons);
        }

        let mut checked = 0;
        for b in &buttons {
            if let Some(AttrValue::Color(hex)) = b.hover_attributes.get("background-color") {
                let single = vec![(*b).clone()];
                let layouts = huiyu_gui_ui::tree::locate::locate(&single);
                let ptr = crate::component::widget::widget_trait::create_widget(&single[0], &layouts[0], 1.0)
                    .expect("Button 应创建成功");
                let mut guard = ptr.lock().unwrap();
                let widget = guard.as_any_mut().downcast_mut::<Button>().unwrap();
                assert_eq!(
                    widget.hover_bg_color.as_deref(),
                    Some(hex.as_str()),
                    "designer 里 hex :hover 背景应被提取（改造前被忽略）"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "designer.ui 应至少含一个声明 hex :hover 背景的按钮");
    }

    /// `id:` 经 `create_widget` 统一回填到 `Widget::dsl_id`，使 Button 可被
    /// `WidgetRegistry::with_widget_by_id::<Button, _>` 按字符串 id 命中并命令式改写。
    #[test]
    fn dsl_id_is_backfilled_and_addressable_by_id() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(r#"Button { id: "btn_save" text: "保存" width: 80px height: 30px }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Button 应创建成功");
        assert_eq!(ptr.lock().unwrap().dsl_id(), "btn_save", "create_widget 应回填 id");

        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        reg.insert(7, ptr);
        // 空 id 不误命中（所有未声明 id 的 Button 其 dsl_id 亦为空串）。
        assert!(!reg.with_widget_by_id::<Button, _>("", |_| {}), "空 id 不应命中任何组件");
        assert!(
            reg.with_widget_by_id::<Button, _>("btn_save", |b| b.label = "已保存".into()),
            "带 id 的 Button 应被通配门面命中"
        );
        assert!(reg.with_widget_by_id::<Button, _>("btn_save", |b| {
            assert_eq!(b.label, "已保存", "回调应拿到同一个实例");
        }));
    }

    /// `size` 预设统一设置 height/font-size/icon/border-radius；
    /// 空串/未知取值不改动任何属性（零回归）；显式属性优先覆盖 size 预设。
    #[test]
    fn size_preset_drives_height_font_icon_radius() {
        // ButtonSize::from_str 解析
        assert!(ButtonSize::from_dsl("").is_none());
        assert!(ButtonSize::from_dsl("unknown").is_none());
        assert_eq!(ButtonSize::from_dsl("small"), ButtonSize::Small);
        assert_eq!(ButtonSize::from_dsl("middle"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("medium"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("default"), ButtonSize::Middle);
        assert_eq!(ButtonSize::from_dsl("large"), ButtonSize::Large);

        // apply_size: small
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "小按钮");
        b.btn_size = "small".to_string();
        b.apply_size();
        assert_eq!(b.height, 32.0);
        assert_eq!(b.font_size, 12.0);
        assert_eq!(b.icon_width, 14.0);
        assert_eq!(b.icon_height, 14.0);
        assert_eq!(b.border_radius, 2.0);

        // apply_size: large
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "大按钮");
        b.btn_size = "large".to_string();
        b.apply_size();
        assert_eq!(b.height, 48.0);
        assert_eq!(b.font_size, 16.0);
        assert_eq!(b.icon_width, 18.0);
        assert_eq!(b.icon_height, 18.0);
        assert_eq!(b.border_radius, 4.0);

        // apply_size: 空串不改动
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "默认");
        b.apply_size();
        assert_eq!(b.height, 40.0, "未指定 size 时 height 不变");
        assert_eq!(b.font_size, 14.0, "未指定 size 时 font_size 不变");

        // set_attr 动态绑定 size
        let mut b = Button::new(0.0, 0.0, 120.0, 40.0, "动态");
        b.set_attr("size", "small");
        assert_eq!(b.height, 32.0);
        assert_eq!(b.font_size, 12.0);
    }

    /// 整树重建（resize / 热重载 / 属性变更触发的 `build_widgets_for_view_sync`）后，
    /// `active-group` 的选中项必须存活。
    ///
    /// 病例：统计分析页多个子标签（同挂 `active-group: "stattab"`）点第二项——内容切过去了、
    /// 高亮仍停第一项。链路：@click 回调改模型字段 → 属性绑定同步 → `hidden:` 变更走整树重建
    /// 新实例的 `is_active` 重新由 DSL 静态 `active: true` 烘出。`is_active` 是 `#[bind(skip)]`
    /// 字段、不吃绑定重放，只能靠重建前的快照回注。
    #[test]
    fn active_group_selection_survives_full_rebuild() {
        use crate::component::widget::widget_trait::{create_widget, WidgetRegistry};
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        // 与 rail 按钮同构：第一项声明 `active: true` 初值，其余只带 group/value
        let keys = ["workload", "critical", "income"];
        let srcs: Vec<String> = keys
            .iter()
            .enumerate()
            .map(|(i, key)| format!(
                r#"Button {{ text: "标签{}" width: 80px height: 30px active-group: "stattab" active-value: "{}"{} }}"#,
                i,
                key,
                if i == 0 { " active: true" } else { "" }
            ))
            .collect();

        // 一次「重建」= clear() + 逐个 create_widget：新实例、id 沿用 component.id（与真实重建一致）
        let rebuild = |ids: &[u64; 3]| -> WidgetRegistry {
            let mut reg = WidgetRegistry::new();
            for (slot, src) in srcs.iter().enumerate() {
                let comps = parse_layout(src);
                let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
                let ptr = create_widget(&comps[0], &layouts[0], 1.0).expect("Button 应创建成功");
                reg.insert(ids[slot], ptr);
            }
            reg
        };
        let active = |reg: &WidgetRegistry, id: u64| -> bool {
            let w = reg.get(id).expect("按钮应存在");
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<Button>().expect("应为 Button").is_active
        };

        let ids = [11u64, 12, 13];
        let mut reg = rebuild(&ids);
        assert!(active(&reg, 11) && !active(&reg, 12), "DSL 初值：仅第一项 active");

        // 用户点第二项：单选落定（handle_mouse_click 命中带 active-group 的按钮后走的正是这个方法）
        reg.apply_active_radio("stattab", 12);
        assert!(active(&reg, 12) && !active(&reg, 11), "点击后高亮应落到第二项");

        // 回调改模型 → hidden 变更 → 整树重建：先快照、再重建、后回注
        let saved = reg.get_all_active_selections();
        assert_eq!(
            saved,
            vec![("stattab".to_string(), "critical".to_string())],
            "快照应记 (组名, active-value) 而非 widget id——重建后实例全新，只有值能跨过 id 找回"
        );

        let mut reg2 = rebuild(&ids);
        assert!(active(&reg2, 11), "重建后、回注前应退回 DSL 初值（即原缺陷的表现）");
        reg2.restore_active_selections(&saved);
        assert!(active(&reg2, 12) && !active(&reg2, 11), "回注后高亮应回到重建前的第二项");
        assert!(
            reg2.get_dirty_widgets().contains(&12) && reg2.get_dirty_widgets().contains(&11),
            "高亮变更的两个按钮都须标脏重绘"
        );

        // 守卫用例：热重载改了 active-value（新树查不到该 key）时不得把整组清零，须保留 DSL 初值。
        // 裸调 set_active_by_key 正是会清零（它按「是否等于 key」整体设值）。
        let stale = vec![("stattab".to_string(), "gone".to_string())];
        let mut reg3 = rebuild(&ids);
        reg3.restore_active_selections(&stale);
        assert!(
            active(&reg3, 11) && !active(&reg3, 12) && !active(&reg3, 13),
            "新树不含该 key 时整组不得被动过"
        );

        // 未声明 active-value 的 active 项不入快照：没有可按值找回的 key，只能交给 DSL 初值
        let comps = parse_layout(r#"Button { text: "无名" width: 80px height: 30px active: true }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let mut reg4 = WidgetRegistry::new();
        reg4.insert(21, create_widget(&comps[0], &layouts[0], 1.0).unwrap());
        assert!(reg4.get_all_active_selections().is_empty(), "无 active-value 时应交回 DSL 初值");
    }

    /// `is_clicked`（点击锁定态）由通用点击分发链每次点击 `toggle_clicked()` 翻转，
    /// 而字段是 `#[bind(skip)]`、也不在 `set_attr` 手工分支里 ⇒ 既无绑定通道也不存于 DSL。
    /// 工具栏成组开关类按钮必踩：点一下锁定高亮，随后任何属性变更引发整树重建就弹回未锁定。
    #[test]
    fn clicked_flag_survives_snapshot_restore_roundtrip() {
        let mut b = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        assert!(b.runtime_state_snapshot(&[]).is_none(), "未锁定不交载荷");

        b.toggle_clicked();
        let st = b.runtime_state_snapshot(&[]).expect("锁定态应交出载荷");
        assert!(st.downcast_ref::<ButtonRuntimeState>().unwrap().is_clicked);

        let mut fresh = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        fresh.restore_runtime_state(st);
        assert!(fresh.is_clicked, "重建后锁定高亮应保持");

        // 载荷类型不符（热重载换了 tag）静默忽略，绝不 panic
        let mut other = Button::new(0.0, 0.0, 80.0, 30.0, "开关");
        other.restore_runtime_state(Box::new(7usize));
        assert!(!other.is_clicked);
    }
}
