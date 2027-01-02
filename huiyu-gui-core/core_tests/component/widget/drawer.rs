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

    /// 可见抽屉：右侧滑出 300×400，位于原点。
    fn visible_drawer() -> Drawer {
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "抽屉");
        d.show();
        d
    }

    /// ✕ 关闭按钮命中中心：close_x = x+width-30, close_y = y+5, 25×25
    fn close_hit() -> (f32, f32) {
        (300.0 - 30.0 + 12.0, 5.0 + 12.0)
    }

    /// 默认可关：✕ 与点遮罩两条路径都关闭（钉住两个开关的默认值，防回归）。
    #[test]
    fn default_close_paths_work() {
        let mut r = NoopRender;
        let mut d = visible_drawer();
        let (cx, cy) = close_hit();
        assert_eq!(d.handle_mouse_click(cx, cy, &mut r), Some(()), "默认点 ✕ 应关闭");
        assert!(!d.is_visible);

        let mut d = visible_drawer();
        assert_eq!(
            d.handle_mouse_click(-10.0, 200.0, &mut r),
            Some(()),
            "默认点遮罩（面板外）应关闭"
        );
        assert!(!d.is_visible);
    }

    /// `closable: false`：✕ 区点击被禁用（落回面板内不关），抽屉保持显示。
    #[test]
    fn closable_false_blocks_close_button_click() {
        let mut d = visible_drawer();
        d.closable = false;
        let mut r = NoopRender;
        let (cx, cy) = close_hit();
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "closable=false 点 ✕ 不应关闭");
        assert!(d.is_visible, "点击 ✕ 区后抽屉应保持显示");
    }

    /// `close_on_click_modal: false`：点遮罩不再关闭（吞掉点击），但 ✕ 关闭路径不受影响。
    #[test]
    fn close_on_click_modal_false_blocks_mask_but_x_still_closes() {
        let mut d = visible_drawer();
        d.close_on_click_modal = false;
        let mut r = NoopRender;
        assert!(
            d.handle_mouse_click(-10.0, 200.0, &mut r).is_none(),
            "close_on_click_modal=false 点遮罩不应关闭"
        );
        assert!(d.is_visible, "点遮罩后抽屉应保持显示");
        let (cx, cy) = close_hit();
        assert_eq!(
            d.handle_mouse_click(cx, cy, &mut r),
            Some(()),
            "✕ 关闭不应受 close_on_click_modal 影响"
        );
        assert!(!d.is_visible);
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

        let mut hidden = label(612, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 910;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(611, 20.0));
        v.children.push(hidden);
        v.children.push(label(613, 30.0));

        // 内容区 (0,44,300,300)：单子容器按自身 space/padding 铺进内容区
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        let mut host = Component::new("Drawer".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);

        let rect = |id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(611), (10.0, 50.0, 286.0, 20.0), "内容框 = 内容区 - 四边 padding");
        assert_eq!(rect(613).1, 82.0, "50 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(d.find_widget_by_id(612).is_none(), "hidden 子件不应建件");
    }

    /// `weight: 1` 子件在抽屉内容区也吃掉余高：声明里的 `height: 0` 只是占位写法，
    /// 不能反过来把父级分到的份额压成 0（与主布局 / Tab 页模板 / Splitter 面板同口径）。
    #[test]
    fn content_honors_weight_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }

        let mut fixed = Component::new("Label".to_string());
        fixed.id = 621;
        fixed.attributes.insert("height".to_string(), px(20.0));

        let mut grown = Component::new("Label".to_string());
        grown.id = 622;
        grown.attributes.insert("height".to_string(), px(0.0));
        // `weight: 1` 在 tokenizer 里走专门分支，落成 AttrValue::Weight（不是 Number）。
        grown.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut v = Component::new("VLayout".to_string());
        v.id = 911;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(fixed);
        v.children.push(grown);

        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        let mut host = Component::new("Drawer".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);

        let w = d.find_widget_by_id(622).expect("weight 子件应已建件");
        let w = w.lock().unwrap();
        let (x, y) = w.get_position();
        let (sw, sh) = w.get_size();
        // 内容框高 286（300 − 顶 6 − 底 8）：286 − 固定 20 − gap 12 = 254 全给 weight 子件
        assert_eq!((x, y, sw, sh), (10.0, 82.0, 286.0, 254.0), "weight 子件应吃满余高");
    }

    ///  金标·Drawer：多子**隐式竖排**的容器级 `gravity` 只能落在宿主节点上。
    /// `build_content_children` 曾只收子件切片，这类声明无处可取，等于「写了不响」；
    /// 取值与算式走主引擎同一出口，简写在 `locate.rs::gravity_pair` 只此一处。
    #[test]
    fn host_gravity_shifts_implicit_flow_children() {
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

        let mut host = Component::new("Drawer".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(721));
        host.children.push(narrow(722));
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);
        for id in [721u64, 722] {
            let w = d.find_widget_by_id(id).expect("隐式竖排子件应已建件");
            assert_eq!(w.lock().unwrap().get_position().0, 100.0, "宿主 gravity: center ⇒ x = (300-100)/2");
        }

        // 零回归：宿主与子件都不声明 ⇒ 贴内容框左缘，逐像素等于改造前。
        let mut bare = Component::new("Drawer".to_string());
        bare.children.push(narrow(723));
        bare.children.push(narrow(724));
        let mut d2 = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d2.build_content_children(&bare, 0.0, 44.0, 300.0, 300.0);
        let w = d2.find_widget_by_id(723).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 0.0);
    }

    ///  金标·Drawer（主轴档）：隐式竖排的主轴是**垂直**方向，`justify-content` 的算式
    /// 与主引擎 G1 完全同源（余量 = 内容框高 − 固定高 − gap 合计，第 k 件位移 = `lead + gap×k`）。
    /// 这里钉三档：`center` 前置一半余量、`space-between` 把余量铺进缝里、
    /// 存在 `weight` 子件时**整体不分布**——余量已被权重吃满，再分布就是双重分配。
    #[test]
    fn host_justify_content_distributes_implicit_flow_slack() {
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
        /// 内容框 300×300、两枚 20px 子件、隐式竖排缺省 `space: 8` ⇒ 余量恒 252。
        fn host(justify: &str, weighted: bool) -> Component {
            let mut host = Component::new("Drawer".to_string());
            host.attributes.insert("justify-content".to_string(), AttrValue::String(justify.to_string()));
            host.children.push(narrow(if weighted { 741 } else { 731 }));
            if weighted {
                let mut grow = Component::new("Label".to_string());
                grow.id = 742;
                grow.attributes.insert("width".to_string(), px(100.0));
                grow.attributes.insert("height".to_string(), px(0.0));
                grow.attributes.insert("weight".to_string(), AttrValue::Weight(1));
                host.children.push(grow);
            } else {
                host.children.push(narrow(732));
            }
            host
        }

        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host("center", false), 0.0, 44.0, 300.0, 300.0);
        let y = |d: &Drawer, id: u64| d.find_widget_by_id(id).expect("子件应已建件").lock().unwrap().get_position().1;
        assert_eq!((y(&d, 731), y(&d, 732)), (170.0, 198.0), "center ⇒ 前置 252/2，第二枚仍只加 gap 8");

        let mut between = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        between.build_content_children(&host("space-between", false), 0.0, 44.0, 300.0, 300.0);
        assert_eq!(
            (y(&between, 731), y(&between, 732)),
            (44.0, 324.0),
            "space-between ⇒ 首件贴顶、末件下缘贴内容框底（44 + 300 = 344）"
        );

        // 互斥：weight 子件在场 ⇒ 一件都不位移，余量全给权重（见 content_honors_weight_children）
        let mut weighted = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        weighted.build_content_children(&host("center", true), 0.0, 44.0, 300.0, 300.0);
        assert_eq!(y(&weighted, 741), 44.0, "有 weight 子件 ⇒ justify 整体退化为 start");
    }

    /// Drawer 与 Dialog 同构地必须真的注入继承底色。
    /// 同一缺口在两个宿主里各存一份断言，否则只修有截图的那一个会复发（点名的就是这个）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        use crate::component::widget::label::{BgSource, Label};
        let bg_of = |d: &Drawer, id: u64| -> (i32, u8, u8, u8, u8) {
            let w = d.find_widget_by_id(id).expect("内容 Label 应已建件");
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
        lab.id = 851;
        let mut host = Component::new("Drawer".to_string());
        host.attributes.insert("background-color".to_string(), AttrValue::Color("#f5f7fa".to_string()));
        host.children.push(lab);
        let mut d = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d.build_content_children(&host, 0.0, 44.0, 300.0, 300.0);
        assert_eq!(bg_of(&d, 851), (0, 0xf5, 0xf7, 0xfa, 255), "抽屉内容 Label 必须继承到宿主底色");

        // 未声明底色 ⇒ ThemeDialogBg（与面板本体那笔 `unwrap_or(dialog_bg_color)` 同源、不烘死）
        let mut bare_lab = Component::new("Label".to_string());
        bare_lab.id = 852;
        let mut bare = Component::new("Drawer".to_string());
        bare.children.push(bare_lab);
        let mut d2 = Drawer::new(0.0, 0.0, 300.0, 400.0, "t");
        d2.build_content_children(&bare, 0.0, 44.0, 300.0, 300.0);
        assert_eq!(bg_of(&d2, 852), (3, 0, 0, 0, 0), "无底抽屉里的 Label 应按主题浮层底色播种");
    }
}
