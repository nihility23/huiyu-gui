#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::render::Render;
    use huiyu_gui_graphics::shape::Shape;
    use huiyu_gui_ui::tree::locate::locate;
    use huiyu_gui_ui::tree::tokenizer::{parse_layout, Component};
    use crate::component::widget::widget_trait::{apply_inherited_bg, compute_inherited_bg_map, create_widget};

    /// 背景探针渲染器：只记录矩形图元的填充样式。
    /// Loading 的矩形图元仅背景铺底一笔（弧段是描边、文本是 `Shape::Text`），故列表即背景清单。
    struct BgProbeRender {
        fills: Vec<ColorStyle>,
    }
    impl Render for BgProbeRender {
        fn draw_shape(&mut self, shape: Shape) {
            if let Shape::Rectangle(sa) = &shape
                && let Some(f) = sa.1.fill_attr.as_ref() {
                    self.fills.push(f.color_style.clone());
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

    /// 经 `create_widget` 建出 DSL 里的 Loading（组件树前序第 1 个是根容器、第 2 个是 Loading）。
    fn build_loading(dsl: &str) -> crate::component::widget::widget_trait::WidgetPtr {
        let comps = parse_layout(dsl);
        let layouts = locate(&comps);
        let child = &comps[0].children[0];
        // `locate` 返回树形顶层列表：Loading 是根容器第一个孩子，布局在 children[0]。
        let child_layout = &layouts[0].children[0];
        create_widget(child, child_layout, 1.0).expect("Loading 应可被工厂创建")
    }

    /// DSL 静态属性读取：显式 `background-color` 与 `transparent` 都应在创建期落到字段。
    #[test]
    fn static_background_color_and_transparent_are_read_at_create() {
        let ptr = build_loading(r#"VLayout { Loading { width: 60px height: 60px background-color: #e8f3ff } }"#);
        let w = ptr.lock().unwrap();
        let l = w.as_any().downcast_ref::<Loading>().expect("应可 downcast 回 Loading");
        assert_eq!(
            l.background_color,
            Some(ColorStyle::Color(Color::rgb(232, 243, 255))),
            "静态 background-color 应在 create_widget 期读取"
        );
        drop(w);

        let ptr = build_loading(r#"VLayout { Loading { width: 60px height: 60px background-color: transparent } }"#);
        let w = ptr.lock().unwrap();
        let l = w.as_any().downcast_ref::<Loading>().expect("应可 downcast 回 Loading");
        match &l.background_color {
            Some(ColorStyle::Color(c)) => assert_eq!(c.alpha, 0, "transparent 应解析为 alpha=0 纯色"),
            other => panic!("transparent 应解析为纯色，实际 {:?}", other),
        }
    }

    /// 未声明背景时，铺底擦除色 = 主题 surface 色（不再烘死深灰 `rgba(30,30,35)`）。
    #[test]
    fn unset_background_erases_with_theme_surface() {
        let mut l = Loading::new(0.0, 0.0, 60.0, 60.0);
        l.show_text = false;
        let mut probe = BgProbeRender { fills: Vec::new() };
        l.render(&mut probe);
        assert_eq!(
            probe.fills,
            vec![ColorStyle::Color(crate::theme::get_theme().surface_color)],
            "未声明背景应铺主题面底色"
        );
    }

    /// 声明 transparent（或无背景）但有继承源时，擦除色取继承纯色——
    /// 视觉上等于露出父级底色，同时物理上清掉上一帧弧段。
    #[test]
    fn transparent_background_erases_with_inherited_color() {
        let mut l = Loading::new(0.0, 0.0, 60.0, 60.0);
        l.show_text = false;
        l.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 0)));
        l.inherited_bg = Some(BgSource::Explicit(Color::rgb(10, 20, 30)));
        let mut probe = BgProbeRender { fills: Vec::new() };
        l.render(&mut probe);
        assert_eq!(probe.fills, vec![ColorStyle::Color(Color::rgb(10, 20, 30))]);
    }

    /// 显式非透明背景优先于继承源（显式 > 继承 > 主题的三级口径）。
    #[test]
    fn explicit_background_wins_over_inherited() {
        let mut l = Loading::new(0.0, 0.0, 60.0, 60.0);
        l.show_text = false;
        l.background_color = Some(ColorStyle::Color(Color::rgb(1, 2, 3)));
        l.inherited_bg = Some(BgSource::Explicit(Color::rgb(10, 20, 30)));
        let mut probe = BgProbeRender { fills: Vec::new() };
        l.render(&mut probe);
        assert_eq!(probe.fills, vec![ColorStyle::Color(Color::rgb(1, 2, 3))]);
    }

    /// 端到端继承注入：父容器带纯色背景 → 无背景 Loading 经 `apply_inherited_bg` 注入 `Explicit`。
    #[test]
    fn inherited_bg_is_injected_from_ancestor_solid_bg() {
        let comps = parse_layout(r#"VLayout {
            width: 300px height: 100px
            background-color: #303133
            Loading { width: 60px height: 60px }
        }"#);
        let layouts = locate(&comps);
        let child: &Component = &comps[0].children[0];
        // `locate` 返回树形顶层列表：Loading 是根容器第一个孩子，布局在 children[0]。
        let child_layout = &layouts[0].children[0];
        let ptr = create_widget(child, child_layout, 1.0).expect("Loading 应可被工厂创建");

        let mut map = std::collections::HashMap::new();
        compute_inherited_bg_map(&comps, None, &mut map);
        apply_inherited_bg(&ptr, child, &map);

        let w = ptr.lock().unwrap();
        let l = w.as_any().downcast_ref::<Loading>().expect("应可 downcast 回 Loading");
        match l.inherited_bg {
            Some(BgSource::Explicit(c)) => assert_eq!(c, Color::rgb(48, 49, 51)),
            other => panic!("无背景 Loading 应注入父级纯色，实际 {:?}", other),
        }
    }
}
