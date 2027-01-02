#[cfg(test)]
mod tests {
    use super::*;

    /// 空操作渲染器：仅满足 `handle_mouse_click` 的 `&mut dyn Render` 形参
    /// （本组测试无内容子件，命中判定不依赖绘制）。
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

    /// 可见面板：300×200 位于原点。
    fn visible_float() -> FloatLayout {
        let mut f = FloatLayout::new(0.0, 0.0, 300.0, 200.0);
        f.show();
        f
    }

    /// 收起球命中中心：collapse_center = (x+width-R-6, y+R+6)，命中半径 R+2
    fn ball_hit() -> (f32, f32) {
        (300.0 - COLLAPSE_R - 6.0, COLLAPSE_R + 6.0)
    }

    /// 默认可收起：点球收起为悬浮球（钉住默认值，防回归）。
    #[test]
    fn default_ball_collapses_panel() {
        let mut f = visible_float();
        let mut r = NoopRender;
        let (bx, by) = ball_hit();
        assert!(f.handle_mouse_click(bx, by, &mut r), "默认点收起球应命中面板");
        assert!(f.collapsed, "点击收起球后面板应收起为悬浮球");
    }

    /// `collapsible: false`：收起球禁用，点球区放行为拖拽移动，面板保持展开。
    #[test]
    fn collapsible_false_blocks_ball_click_and_falls_to_drag() {
        let mut f = visible_float();
        f.collapsible = false;
        let mut r = NoopRender;
        let (bx, by) = ball_hit();
        assert!(f.handle_mouse_click(bx, by, &mut r), "球区在面板内，点击仍算面板命中");
        assert!(!f.collapsed, "collapsible=false 点球不应收起");
        assert!(f.is_dragging, "球区放行后应落入拖拽移动分支");
    }

    /// `collapsible: false` 只关「收起」入口：已收起态点球仍应复展（否则无法还原）。
    #[test]
    fn collapsible_false_still_expands_from_ball() {
        let mut f = visible_float();
        f.collapsible = false;
        f.collapse(); // 程序化收起（如上一次会话遗留的收起态）
        let (bx, by) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
        let mut r = NoopRender;
        assert!(f.handle_mouse_click(bx, by, &mut r), "收起态点球应复展");
        assert!(!f.collapsed, "点球后面板应复展");
        assert!((f.width - 300.0).abs() < 1e-4, "复展后应还原面板宽度");
    }

    /// 内容模板的 `padding-*` / `space` / `hidden` 与主布局同口径：
    /// 四边内边距生效（此前只认 `padding` 简写），hidden 兄弟不占位也不占 gap。
    #[test]
    fn content_honors_side_padding_space_and_skips_hidden() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64, h: f32) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(h));
            c
        }

        let mut hidden = label(622, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 920;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(621, 20.0));
        v.children.push(hidden);
        v.children.push(label(623, 30.0));

        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(v);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);

        let rect = |id: u64| {
            let w = f.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(621), (10.0, 6.0, 306.0, 20.0), "内容框 = 浮窗 - 四边 padding");
        assert_eq!(rect(623).1, 38.0, "6 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(f.find_widget_by_id(622).is_none(), "hidden 子件不应建件");

        // `weight` 只由 key=="weight" 产生：此前误读成宽/高键，权重子件被当 32px 固定高。
        let mut grow = Component::new("VLayout".to_string());
        grow.id = 930;
        grow.children.push(label(631, 20.0));
        let mut weight_label = Component::new("Label".to_string());
        weight_label.id = 632;
        weight_label.attributes.insert("weight".to_string(), AttrValue::Weight(1));
        grow.children.push(weight_label);

        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        let mut host2 = Component::new("FloatLayout".to_string());
        host2.children.push(grow);
        f2.build_content_children(&host2, 0.0, 0.0, 320.0, 220.0);
        let g = f2.find_widget_by_id(632).expect("权重子件应已建件");
        let g = g.lock().unwrap();
        let (gx, gy) = g.get_position();
        let (_, gh) = g.get_size();
        assert_eq!((gx, gy), (0.0, 20.0));
        assert!((gh - 200.0).abs() < 0.01, "weight:1 应吃掉剩余高 220 - 20，实际 {gh}");
    }

    ///  金标·FloatLayout：容器级 `gravity` 两条路径都要生效——多子隐式竖排取**宿主节点**
    /// 的声明（`build_content_children` 曾只收子件切片，这类声明无处可取），单子容器取容器自身。
    /// 简写词表只在主引擎 `locate.rs::gravity_pair` 一处，本容器不得再解析一次属性值。
    #[test]
    fn host_and_container_gravity_shift_content_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn narrow(id: u64) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("width".to_string(), px(100.0));
            c.attributes.insert("height".to_string(), px(20.0));
            c
        }

        // 隐式竖排（交叉轴 = 水平）：宿主 gravity: center ⇒ x = (320-100)/2 = 110
        let mut host = Component::new("FloatLayout".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(731));
        host.children.push(narrow(732));
        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        let w = f.find_widget_by_id(731).expect("隐式竖排子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 110.0, "宿主 gravity: center ⇒ x = (320-100)/2");

        // 单子 HLayout（交叉轴 = 垂直）：容器 gravity: center ⇒ y = (220-20)/2 = 100
        let mut short = Component::new("Label".to_string());
        short.id = 733;
        short.attributes.insert("width".to_string(), px(60.0));
        short.attributes.insert("height".to_string(), px(20.0));
        let mut row = Component::new("HLayout".to_string());
        row.id = 940;
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(short);
        let mut row_host = Component::new("FloatLayout".to_string());
        row_host.children.push(row);
        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f2.build_content_children(&row_host, 0.0, 0.0, 320.0, 220.0);
        let w = f2.find_widget_by_id(733).expect("横排容器内子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().1, 100.0, "HLayout gravity: center 应把矮子件垂直居中");

        // 零回归：不声明 ⇒ 贴内容框左上角，逐像素等于改造前。
        let mut bare = Component::new("FloatLayout".to_string());
        bare.children.push(narrow(734));
        bare.children.push(narrow(735));
        let mut f3 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f3.build_content_children(&bare, 0.0, 0.0, 320.0, 220.0);
        let w = f3.find_widget_by_id(734).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position(), (0.0, 0.0));
    }

    /// FloatLayout 同样必须注入继承底色（三类宿主同批，不分头修）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        use crate::component::widget::label::{BgSource, Label};
        let bg_of = |f: &FloatLayout, id: u64| -> (i32, u8, u8, u8, u8) {
            let w = f.find_widget_by_id(id).expect("内容 Label 应已建件");
            let g = w.lock().unwrap();
            let l = g.as_any().downcast_ref::<Label>().expect("应为 Label");
            match l.inherited_bg {
                Some(BgSource::Explicit(c)) => (0, c.red, c.green, c.blue, c.alpha),
                Some(BgSource::ThemeSurface) => (1, 0, 0, 0, 0),
                Some(BgSource::ThemeBackground) => (2, 0, 0, 0, 0),
                Some(BgSource::ThemeDialogBg) => (3, 0, 0, 0, 0),
                None => (-1, 0, 0, 0, 0),
            }
        };
        let mut lab = Component::new("Label".to_string());
        lab.id = 861;
        let mut host = Component::new("FloatLayout".to_string());
        host.attributes.insert("background-color".to_string(), AttrValue::Color("#f5f7fa".to_string()));
        host.children.push(lab);
        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        assert_eq!(bg_of(&f, 861), (0, 0xf5, 0xf7, 0xfa, 255), "浮动面板内容 Label 必须继承到宿主底色");

        let mut bare_lab = Component::new("Label".to_string());
        bare_lab.id = 862;
        let mut bare = Component::new("FloatLayout".to_string());
        bare.children.push(bare_lab);
        let mut f2 = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f2.build_content_children(&bare, 0.0, 0.0, 320.0, 220.0);
        assert_eq!(bg_of(&f2, 862), (3, 0, 0, 0, 0), "无底浮动面板里的 Label 应按主题浮层底色播种");
    }

    /// 面板自身 resize 受 `max-width`/`max-height` 与 `min-width`/`min-height` 约束夹取。
    #[test]
    fn panel_resize_respects_min_and_max_constraints() {
        let mut f = visible_float();
        f.min_width = 160.0;
        f.min_height = 120.0;
        f.max_width = Some(280.0);
        f.max_height = Some(180.0);

        f.is_resizing = true;
        f.handle_mouse_move(1000.0, 1000.0);
        assert_eq!((f.width, f.height), (280.0, 180.0), "resize 上限应夹到 max-width/max-height");

        f.handle_mouse_move(20.0, 20.0);
        assert_eq!((f.width, f.height), (160.0, 120.0), "resize 下限应夹到 min-width/min-height");

        // 非法组合 min > max 时按 max 优先（与主布局引擎同口径）。
        f.min_width = 300.0;
        f.max_width = Some(240.0);
        f.handle_mouse_move(1000.0, 1000.0);
        assert_eq!(f.width, 240.0, "min > max 时宽度按 max 优先夹到 240，实际 {}", f.width);
    }

    /// 面板内容子件同样受 min/max 约束：`emit_vertical` 夹取后写入控件尺寸。
    #[test]
    fn content_children_respect_size_constraints() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut label = Component::new("Label".to_string());
        label.id = 951;
        label.attributes.insert("width".to_string(), px(100.0));
        label.attributes.insert("min-width".to_string(), px(150.0));
        label.attributes.insert("height".to_string(), px(40.0));
        label.attributes.insert("max-height".to_string(), px(20.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 950;
        v.children.push(label);
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(v);

        let mut f = FloatLayout::new(0.0, 0.0, 320.0, 220.0);
        f.build_content_children(&host, 0.0, 0.0, 320.0, 220.0);
        let w = f.find_widget_by_id(951).expect("内容子件应已建件");
        let w = w.lock().unwrap();
        let (sw, sh) = w.get_size();
        assert_eq!((sw, sh), (150.0, 20.0), "内容子件应按 min-width/max-height 夹取，实际 ({sw},{sh})");
    }

    /// 0.1.8 · F3：FloatLayout 内容子件（以 Select 为例）可经宿主作用域进入主表，
    /// 从而复用通用分发链与内嵌 Overlay 冒泡注册（弹框内下拉/提示不再失效）。
    #[test]
    fn float_layout_exposes_host_hooks_for_nested_overlay_children() {
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut sel = Component::new("Select".to_string());
        sel.id = 8801;
        sel.attributes.insert("width".to_string(), px(120.0));
        sel.attributes.insert("height".to_string(), px(32.0));
        let mut host = Component::new("FloatLayout".to_string());
        host.children.push(sel);

        let mut f = FloatLayout::new(20.0, 30.0, 300.0, 200.0);
        f.show();
        f.build_content_children(&host, 20.0, 30.0, 300.0, 200.0);
        assert_eq!(f.host_content_children().len(), 1);
        assert!(f.host_content_hit(30.0, 40.0), "子件矩形内应命中作用域");
        assert!(!f.host_content_hit(250.0, 180.0), "面板留白不应进入子件作用域");
        assert!(f.host_panel_contains(250.0, 180.0), "滚轮/悬停按面板矩形判定");
        f.hide();
        assert!(!f.host_content_hit(30.0, 40.0), "隐藏后不应命中子件作用域");
    }
}
