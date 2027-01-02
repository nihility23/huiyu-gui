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

    /// 可见对话框：400×300 位于原点。
    fn visible_dialog() -> Dialog {
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "提示");
        d.show();
        d
    }

    /// × 关闭按钮命中中心：close_x = x+width-30, close_y = y+5, 25×25
    fn close_hit() -> (f32, f32) {
        (400.0 - 30.0 + 12.0, 5.0 + 12.0)
    }

    /// 默认可关：× 与点遮罩两条路径都关闭（钉住两个开关的默认值，防回归）。
    #[test]
    fn default_close_paths_work() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        let (cx, cy) = close_hit();
        assert_eq!(d.handle_mouse_click(cx, cy, &mut r), Some(DialogResult::Close), "默认点 × 应关闭");
        assert!(!d.is_visible);

        let mut d = visible_dialog();
        assert_eq!(
            d.handle_mouse_click(-10.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "默认点遮罩（面板外）应关闭"
        );
        assert!(!d.is_visible);
    }

    /// `closable: false`：× 区点击被禁用（放行给标题栏拖拽），对话框保持显示。
    #[test]
    fn closable_false_blocks_close_button_click() {
        let mut d = visible_dialog();
        d.closable = false;
        let mut r = NoopRender;
        let (cx, cy) = close_hit();
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "closable=false 点 × 不应关闭");
        assert!(d.is_visible, "点击 × 区后对话框应保持显示");
        assert!(d.is_dragging, "× 区放行后应落入标题栏拖拽分支");
    }

    /// `mask_closable: false`：点遮罩不再关闭，但 × 关闭路径不受影响。
    #[test]
    fn mask_closable_false_blocks_outside_click_but_x_still_closes() {
        let mut d = visible_dialog();
        d.mask_closable = false;
        let mut r = NoopRender;
        assert!(
            d.handle_mouse_click(-10.0, 150.0, &mut r).is_none(),
            "mask_closable=false 点遮罩不应关闭"
        );
        assert!(d.is_visible, "点遮罩后对话框应保持显示");
        let (cx, cy) = close_hit();
        assert_eq!(
            d.handle_mouse_click(cx, cy, &mut r),
            Some(DialogResult::Close),
            "× 关闭不应受 mask_closable 影响"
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

        let mut hidden = label(602, 24.0);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut v = Component::new("VLayout".to_string());
        v.id = 900;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(label(601, 20.0));
        v.children.push(hidden);
        v.children.push(label(603, 30.0));

        // 内容区 (20,46,360,200)：单子容器按自身 space/padding 铺进内容区
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);

        let rect = |id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert_eq!(rect(601), (30.0, 52.0, 346.0, 20.0), "内容框 = 内容区 - 四边 padding");
        assert_eq!(rect(603).1, 84.0, "52 + 20 + space(12)：hidden 不占位也不占 gap");
        assert!(d.find_widget_by_id(602).is_none(), "hidden 子件不应建件");
    }

    /// `weight: 1` 子件在对话框内容区也吃掉余高：声明里的 `height: 0` 只是占位写法，
    /// 不能反过来把父级分到的份额压成 0（与主布局 / Tab 页模板 / Splitter 面板同口径）。
    #[test]
    fn content_honors_weight_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }

        let mut fixed = Component::new("Label".to_string());
        fixed.id = 611;
        fixed.attributes.insert("height".to_string(), px(20.0));

        let mut grown = Component::new("Label".to_string());
        grown.id = 612;
        grown.attributes.insert("height".to_string(), px(0.0));
        // `weight: 1` 在 tokenizer 里走专门分支，落成 AttrValue::Weight（不是 Number）。
        grown.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut v = Component::new("VLayout".to_string());
        v.id = 901;
        v.attributes.insert("space".to_string(), px(12.0));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.attributes.insert("padding-bottom".to_string(), px(8.0));
        v.children.push(fixed);
        v.children.push(grown);

        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);

        let w = d.find_widget_by_id(612).expect("weight 子件应已建件");
        let w = w.lock().unwrap();
        let (x, y) = w.get_position();
        let (sw, sh) = w.get_size();
        // 内容框 186 高：186 − 固定 20 − gap 12 = 154 全给 weight 子件
        assert_eq!((x, y, sw, sh), (30.0, 84.0, 346.0, 154.0), "weight 子件应吃满余高");
    }

    ///  金标·Dialog：多子**隐式竖排**时容器级 `gravity` 只能写在宿主节点上——
    /// `build_content_children` 曾只收子件切片，`Dialog { Label; Label; gravity: center }`
    /// 这类声明无处可取，正是本项要消灭的「在顶层生效、在容器里静默无效」缺陷类。
    /// 单子容器那条路径一并验（对齐取容器自身声明），并各配零回归断言。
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

        // 隐式竖排：宿主声明 gravity: center ⇒ x = 20 + (360-100)/2 = 150
        let mut host = Component::new("Dialog".to_string());
        host.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        host.children.push(narrow(701));
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        let w = d.find_widget_by_id(701).expect("隐式竖排子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 150.0, "宿主 gravity: center 应把 100px 子件水平居中");

        // 单子容器：容器级声明取 VLayout 自身 ⇒ 20 + padding-left 10 + (346-100)/2 = 153
        let mut v = Component::new("VLayout".to_string());
        v.id = 902;
        v.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        v.attributes.insert("padding-left".to_string(), px(10.0));
        v.attributes.insert("padding-right".to_string(), px(4.0));
        v.children.push(narrow(703));
        let mut container_host = Component::new("Dialog".to_string());
        container_host.children.push(v);
        let mut d2 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d2.build_content_children(&container_host, 20.0, 46.0, 360.0, 200.0);
        let w = d2.find_widget_by_id(703).expect("容器内子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 153.0, "对齐声明取容器自身，padding 先收缩内容框");

        // 零回归：宿主与子件都不声明 ⇒ 贴内容框左缘，逐像素等于改造前。
        let mut bare = Component::new("Dialog".to_string());
        bare.children.push(narrow(702));
        let mut d3 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d3.build_content_children(&bare, 20.0, 46.0, 360.0, 200.0);
        let w = d3.find_widget_by_id(702).expect("未声明对齐的子件应已建件");
        assert_eq!(w.lock().unwrap().get_position().0, 20.0);
    }

    // ==================== ：内置按钮的摆位与可配面 ====================

    /// 量宽恒返 0 的假渲染器：模拟「后端拿不到字体度量」那一档（ 点名的
    /// 正是 `get_text_width` 返回 0），用来钉住兜底必须落回旧 `+10` 而不是落回居中。
    struct ZeroMeasureRender;
    impl Render for ZeroMeasureRender {
        fn draw_shape(&mut self, _shape: Shape) {}
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, _text: &str, _font_size: f32) -> f32 {
            0.0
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

    /// **缺省档逐位等于改造前**（零回归护栏）：`bw=70` 时槽位必须还是 `-160 / -80 / -45`。
    /// 本批只该动「文字在槽里怎么摆」，一旦这里动了，12 处 `show-buttons: true` 的页面
    /// 按钮位置就跟着动 —— 那不是本项改造要的效果。
    #[test]
    fn default_button_slots_match_the_legacy_literals_bitwise() {
        assert_eq!(
            Dialog::button_slots(0.0, 0.0, 400.0, 300.0, DIALOG_BUTTON_WIDTH),
            (240.0, 255.0, 320.0, 255.0, 70.0),
            "确定 x=400-160、取消 x=400-80、y=300-45、宽 70"
        );
        // 面板不在原点时同样成立（改造前就是纯相对量）
        assert_eq!(
            Dialog::button_slots(100.0, 50.0, 400.0, 300.0, DIALOG_BUTTON_WIDTH),
            (340.0, 305.0, 420.0, 305.0, 70.0)
        );
    }

    /// 命中区跟着声明宽度走（收口两处硬编码的直接后果）。
    /// 取 `button-width: 100` 这套能同时把确定/取消的左右边界都挪开的值：
    /// `(200,270)` 改造前落在两颗按钮之外（返回 None），改造后必须是「确定」；
    /// `(300,270)` 改造前是「确定」，改造后必须是「取消」。
    #[test]
    fn hit_area_follows_the_declared_button_width() {
        let mut r = NoopRender;

        let mut d = visible_dialog();
        d.show_cancel = true;
        d.button_width = Some(100.0);
        assert_eq!(
            d.handle_mouse_click(200.0, 270.0, &mut r),
            Some(DialogResult::Confirm),
            "加宽后的确定按钮左缘外扩，(200,270) 现在该点得着"
        );

        let mut d = visible_dialog();
        d.show_cancel = true;
        d.button_width = Some(100.0);
        assert_eq!(
            d.handle_mouse_click(300.0, 270.0, &mut r),
            Some(DialogResult::Cancel),
            "两颗一起外扩，改造前属于确定的那列现在属于取消"
        );

        // 零回归：显式开启 show-cancel 后，改造前的三个命中点一个都没挪
        let mut d = visible_dialog();
        d.show_cancel = true;
        assert_eq!(d.handle_mouse_click(245.0, 270.0, &mut r), Some(DialogResult::Confirm));
        let mut d = visible_dialog();
        d.show_cancel = true;
        assert_eq!(d.handle_mouse_click(325.0, 270.0, &mut r), Some(DialogResult::Cancel));
    }

    /// 美化档缺省只留「确定」：原取消槽位不再关闭弹框，单按钮槽位命中确定。
    #[test]
    fn default_dialog_hides_cancel_button() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        assert!(!d.show_cancel, "缺省不画取消按钮");
        assert_eq!(d.button_width_px(), DIALOG_BUTTON_WIDTH, "单按钮档不改 button_width_px 口径");
        let (bx, by, bw, bh) = d.confirm_only_slot(0.0, 0.0, 400.0, 300.0);
        assert_eq!((bx, by, bw, bh), (292.0, 250.0, 88.0, 34.0));
        assert_eq!(d.handle_mouse_click(325.0, 270.0, &mut r), Some(DialogResult::Confirm));
        // 原双按钮的「取消」左缘不再单独触发 Cancel
        let mut d = visible_dialog();
        assert_eq!(d.handle_mouse_click(245.0, 270.0, &mut r), None);
        let mut d = visible_dialog();
        assert_eq!(d.handle_mouse_click(330.0, 270.0, &mut r), Some(DialogResult::Confirm));
    }

    /// 文字水平居中走量宽：`NoopRender` 量到 `chars*8`，
    /// 70 宽槽里两字 16 ⇒ 起点 `box_x + 27`（改造前是写死的 `+10`）。
    #[test]
    fn text_start_is_centered_by_measurement() {
        let x = Dialog::centered_text_x(&NoopRender, "确定", 240.0, 70.0, 14.0);
        assert_eq!(x, 267.0, "240 + (70-16)/2");
        // 三字文案同样居中（改造前一律 +10，越长越偏左）：3*8=24 ⇒ 240 + 23
        assert_eq!(Dialog::centered_text_x(&NoopRender, "知道了", 240.0, 70.0, 14.0), 263.0);
    }

    /// 兜底：量宽返 0 / 文字宽出槽位时**回落旧的 `+10`**。
    /// 两个分支都必须落回改造前，而不是落回「居中」——后者在超宽时会把起点推到槽外。
    #[test]
    fn text_falls_back_to_legacy_pad_when_measurement_is_unusable() {
        assert_eq!(
            Dialog::centered_text_x(&ZeroMeasureRender, "确定", 240.0, 70.0, 14.0),
            250.0,
            "量宽返回 0 ⇒ 回落 +10"
        );
        assert_eq!(
            Dialog::centered_text_x(&NoopRender, "这是一段很长的按钮文案", 240.0, 70.0, 14.0),
            250.0,
            "文字宽（11*8=88）超出槽宽 ⇒ 回落 +10，不能把起点推到按钮外"
        );
        assert_eq!(
            Dialog::centered_text_x(&NoopRender, "确", 240.0, 70.0, 14.0),
            271.0,
            "正常量到宽度（8）时仍居中：240 + (70-8)/2"
        );
    }

    /// 纵向同理（ 后半句）：`Text` 的 y 是文字顶部，14 号字在 30 槽里
    /// 居中是 `+8`，改造前写死的 `+7` 就是那 1px 偏上。改字号时居中跟着走，不会掉出按钮。
    #[test]
    fn text_is_vertically_centered_in_the_slot() {
        assert_eq!(Dialog::centered_text_y(255.0, 14.0), 263.0, "255 + (30-14)/2");
        assert_eq!(Dialog::centered_text_y(255.0, 20.0), 260.0, "20 号字 ⇒ 255 + 5");
    }

    /// 面板过窄时收缩按钮而不是让它溢出左缘（改造前 `确定` 会画到面板外）。
    /// 收缩只发生在 `width < 2*70+20` 的极端档，正常对话框碰不到 ⇒ 缺省档断言在上面那条里。
    #[test]
    fn narrow_panel_shrinks_the_buttons_instead_of_spilling_left() {
        let (confirm_x, _, cancel_x, _, bw) = Dialog::button_slots(0.0, 0.0, 120.0, 300.0, DIALOG_BUTTON_WIDTH);
        assert_eq!((confirm_x, cancel_x, bw), (0.0, 60.0, 50.0), "(120-10-10)/2=50 ⇒ 两颗刚好塞进面板");
        assert!(confirm_x >= 0.0, "确定按钮不得越出面板左缘");
        // 误写的极小宽度被下限钳住（点不着的按钮比挤一点更糟）
        let (_, _, _, _, bw) = Dialog::button_slots(0.0, 0.0, 400.0, 300.0, 1.0);
        assert_eq!(bw, DIALOG_BUTTON_MIN_WIDTH);
    }

    /// `set_attr` 只加新臂，未识别项仍回落 `widget_common_attr`（几何兜底不能被遮蔽）。
    /// 同时钉住缺省值：不写这些属性时必须逐字等于改造前（文案「确定/取消」、宽度 70、字号 14）。
    #[test]
    fn set_attr_routes_the_button_channel_without_shadowing_geometry() {
        let mut d = visible_dialog();
        assert_eq!(d.confirm_text, "确定", "缺省文案不得变（12 处 show-buttons 页面的观感基线）");
        assert_eq!(d.cancel_text, "取消");
        assert_eq!(d.button_width_px(), DIALOG_BUTTON_WIDTH, "未声明宽度时取 70");
        assert_eq!(d.button_font_px(), DIALOG_BUTTON_FONT_SIZE);
        assert!(d.confirm_color.is_none() && d.cancel_color.is_none(), "未声明底色 ⇒ 走主题");

        Widget::set_attr(&mut d, "confirm-text", "删除");
        assert_eq!(d.confirm_text, "删除");
        Widget::set_attr(&mut d, "cancel-text", "关闭");
        assert_eq!(d.cancel_text, "关闭");
        Widget::set_attr(&mut d, "button-width", "96");
        assert_eq!(d.button_width_px(), 96.0);
        Widget::set_attr(&mut d, "button-font-size", "13");
        assert_eq!(d.button_font_px(), 13.0);
        Widget::set_attr(&mut d, "confirm-color", "#F56C6C");
        assert_eq!(d.confirm_color.as_deref(), Some("#F56C6C"));
        Widget::set_attr(&mut d, "confirm-color", "");
        assert_eq!(d.confirm_color, None, "空串视为撤销声明 ⇒ 回落主题，而不是塞个解析不出的色值");
        // 未识别项交公共兜底：width 仍能改几何
        Widget::set_attr(&mut d, "width", "320");
        assert_eq!(Widget::get_size(&d).0, 320.0, "几何兜底不得被本 override 遮蔽");
    }

    // ==================== ：浮层宿主必须真的注入继承底色 ====================

    /// `BgSource` 只派生 `Clone, Copy`（无 `PartialEq`/`Debug`）⇒ 折成可比较元组。
    /// kind 口径与 `widget_factory::button_inherited_bg_tests` 逐字一致（`3`=ThemeDialogBg）。
    fn content_label_bg(dlg: &Dialog, id: u64) -> (i32, u8, u8, u8, u8) {
        use crate::component::widget::label::{BgSource, Label};
        let w = dlg.find_widget_by_id(id).expect("内容 Label 应已建件");
        let g = w.lock().unwrap();
        let l = g.as_any().downcast_ref::<Label>().expect("应为 Label");
        match l.inherited_bg {
            Some(BgSource::Explicit(c)) => (0, c.red, c.green, c.blue, c.alpha),
            Some(BgSource::ThemeSurface) => (1, 0, 0, 0, 0),
            Some(BgSource::ThemeBackground) => (2, 0, 0, 0, 0),
            Some(BgSource::ThemeDialogBg) => (3, 0, 0, 0, 0),
            None => (-1, 0, 0, 0, 0),
        }
    }

    /// 的原样形状：`Dialog { background-color: #f5f7fa } Label` 走**真实建件路径**
    /// 后，那颗 Label 的继承字段必须是 Explicit(245,247,250)。
    ///
    /// 本缺口属「注入逻辑写了但从不被调用」：控件级单测（`label.rs`）只能证明「拿到值就会铺」，
    /// 证不了「拿得到值」，所以必须跑完整 `build_content_children → emit_* → create_and_push`。
    /// 框架在  给 CheckBox/Button 定的就是这条门禁（本缺口是同一形状的第二例）。
    #[test]
    fn content_label_receives_the_inherited_bg() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(20.0));
            c
        }
        fn solid(v: &str) -> AttrValue {
            AttrValue::Color(v.to_string())
        }

        // ① 宿主显式纯色 ⇒ seed 取宿主自身底色，子件拿到那个字面色
        let mut host = Component::new("Dialog".to_string());
        host.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        host.children.push(label(801));
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(
            content_label_bg(&d, 801),
            (0, 0xf5, 0xf7, 0xfa, 255),
            "灰底弹窗里的 Label 必须继承到宿主底色，而不是停在 None（None ⇒ 退回白底）"
        );

        // ② 宿主未声明底色 ⇒ 落 ThemeDialogBg，即面板本体那笔 `unwrap_or(dialog_bg_color)`。
        // 钉住「传枚举变体而不是烘死色值」⇒ 运行期换主题仍跟得上。
        let mut bare = Component::new("Dialog".to_string());
        bare.children.push(label(802));
        let mut d2 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d2.build_content_children(&bare, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d2, 802), (3, 0, 0, 0, 0), "无底弹窗里的 Label 应按主题浮层底色播种");

        // ③ 嵌套一层自带底色的容器 ⇒ 最近祖先优先，seed 不得反过来覆盖子容器纯色
        let mut bar = Component::new("VLayout".to_string());
        bar.id = 803;
        bar.attributes.insert("background-color".to_string(), solid("#ffffff"));
        bar.children.push(label(804));
        let mut nested = Component::new("Dialog".to_string());
        nested.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        nested.children.push(bar);
        let mut d3 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d3.build_content_children(&nested, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d3, 804), (0, 255, 255, 255, 255), "白底条里的 Label 应取最近的白色而不是弹窗灰");

        // ④ 零回归：Label 自己声明了底色时不得被注入改写（三级兜底第一级仍最优先）
        let mut own = label(805);
        own.attributes.insert("background-color".to_string(), solid("#ff0000"));
        let mut explicit = Component::new("Dialog".to_string());
        explicit.attributes.insert("background-color".to_string(), solid("#f5f7fa"));
        explicit.children.push(own);
        let mut d4 = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d4.build_content_children(&explicit, 20.0, 46.0, 360.0, 200.0);
        assert_eq!(content_label_bg(&d4, 805), (-1, 0, 0, 0, 0), "显式底色的 Label 不该被注入覆盖（保持 None 即可）");
    }

    // ==================== ：遮罩判定与绘制同源 + 关闭来源可诊断 ====================

    ///   的核心形状：绘制快照与 live 几何分叉后，**点在画出来的面板内绝不误关**。
    /// 建帧（Overlay 登记）之后程序化把面板挪走（`set_position`，不重登记 Overlay）——
    /// 改造前这一下点击（画在旧面板内、live 矩形外）会被当成点遮罩、整框消失丢输入；
    /// 现在两份矩形任一份说「点在框里」就保持打开。
    #[test]
    fn mask_click_inside_drawn_panel_never_closes_after_geometry_fork() {
        let mut r = NoopRender;
        let mut d = visible_dialog(); // 400×300 @ (0,0)
        // 建帧：登记绘制快照 (0,0,400,300)（模拟 Overlay 已经按这份矩形画了一帧）
        let _entry = d.create_overlay_entry(1, 800.0, 600.0);
        // live 面板挪到 (50,50)：画面仍停在旧快照上
        Widget::set_position(&mut d, 50.0, 50.0);
        // 点在画出来的面板内（旧面板左缘内侧）、live 矩形之外 —— 改造前在这里整框消失
        assert!(
            d.handle_mouse_click(20.0, 150.0, &mut r).is_none(),
            "点落在绘制侧面板内不得被当成遮罩点击关闭"
        );
        assert!(d.is_visible, "误关会造成半张表单丢失，分叉时宁可保持打开");
        // 点在两份矩形之外（live 面板右侧外）：真遮罩，照常关闭
        assert_eq!(
            d.handle_mouse_click(470.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "两份矩形之外的点击仍是合法遮罩关闭"
        );
        assert!(!d.is_visible);
    }

    ///  关闭来源随路径落位——× 是 `"x"`、遮罩是 `"mask"`、程序 `hide()` 是 `"program"`，
    /// `show()` 重开时清零（上一轮来源不带入本轮）。`@close` 的 value 即 `close_event_value()`。
    #[test]
    fn close_reason_reflects_the_actual_close_path() {
        let mut r = NoopRender;
        // × 路径
        let mut d = visible_dialog();
        let (cx, cy) = close_hit();
        let _ = d.handle_mouse_click(cx, cy, &mut r);
        assert_eq!(d.close_reason, "x", "× 关闭的来源应是 x");
        assert_eq!(d.close_event_value(), "x");
        // 遮罩路径
        let mut d = visible_dialog();
        let _ = d.handle_mouse_click(-10.0, 150.0, &mut r);
        assert_eq!(d.close_reason, "mask", "点遮罩关闭的来源应是 mask");
        assert_eq!(d.close_event_value(), "mask");
        // 程序侧 hide()
        let mut d = visible_dialog();
        d.hide();
        assert_eq!(d.close_reason, "program", "程序侧 hide 的来源应是 program");
        // show() 重开清零
        d.show();
        assert_eq!(d.close_reason, "", "重开后上一轮来源必须清零");
        assert_eq!(d.close_event_value(), "close", "空缺时 @close value 回落 close");
        // 重开后来源重新可写（先遮罩关一次再验证不被上一轮污染）
        let _ = d.handle_mouse_click(-10.0, 150.0, &mut r);
        assert_eq!(d.close_reason, "mask");
    }

    ///   的零回归护栏：从未建帧（drawn_rect 缺省）时遮罩判定回落旧行为——
    /// 纯程序态（没有 Overlay 画面）点 live 矩形外就是遮罩点击。
    #[test]
    fn mask_outside_still_closes_without_a_registered_overlay_frame() {
        let mut r = NoopRender;
        let mut d = visible_dialog();
        assert!(
            d.drawn_rect.get().is_none(),
            "未建帧前绘制快照必须缺省（回落旧行为的前提）"
        );
        assert_eq!(
            d.handle_mouse_click(-10.0, 150.0, &mut r),
            Some(DialogResult::Close),
            "未建帧时点 live 矩形外照常关闭（旧行为不变）"
        );
    }

    ///  `set_position` 程序化移动后内容子件绝对坐标随之重排
    /// （拖拽链早已同步；这里钉住程序化路径不再留下「子件停在旧位置」的错位）。
    #[test]
    fn set_position_repositions_content_children() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut label = Component::new("Label".to_string());
        label.id = 901;
        label.attributes.insert("width".to_string(), px(100.0));
        label.attributes.insert("height".to_string(), px(20.0));

        let mut host = Component::new("Dialog".to_string());
        host.children.push(label);
        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.build_content_children(&host, 20.0, 46.0, 360.0, 200.0);
        d.show();
        assert_eq!(d.find_widget_by_id(901).unwrap().lock().unwrap().get_position().0, 20.0);
        // 程序化挪动宿主：子件 x 必须跟着 +30
        Widget::set_position(&mut d, 30.0, 0.0);
        assert_eq!(
            d.find_widget_by_id(901).unwrap().lock().unwrap().get_position().0,
            50.0,
            "set_position 后子件绝对坐标必须随宿主平移"
        );
    }

    /// ecg-mis「VIP 查看密码」框复现（2026-11-25 用户报障）：
    /// ① 多行说明 Label（`width: match_parent` + `height: wrap_content` + `multiline: true`）
    ///    在 emit_vertical 里经 `size_or` → `wrap_size`（**无宽度上下文**）测量，回退单行高，
    ///    说明文字按真实宽度软换行后溢出盒外、压到 Input 上（截图现象）；
    /// ② 点输入框后直接在 Dialog 上打字，字符应进入 Input（`focused_child` 链路）。
    #[test]
    fn vip_pwd_dialog_multiline_hint_and_input_typing() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        // 说明行：绑定烘回后的 String 形态（与 case_manage.ui 的 vip_pwd_dialog 内容一致）
        let mut hint = Component::new("Label".to_string());
        hint.id = 701;
        hint.attributes.insert("text".to_string(), AttrValue::String(
            "这一例还没有查看密码（D20 之前标的 VIP 与演示数据都没存下密码）。设一个之后：\n你（设置人）可直接查看它的完整内容；其他账号在列表里只看到科室和病历号，其余都是 ***，必须输入此密码才能解锁查看。密码至少 4 位，请牢记；忘记只能取消 VIP 后重新设置。".to_string()));
        hint.attributes.insert("width".to_string(), AttrValue::MatchParent);
        hint.attributes.insert("height".to_string(), AttrValue::WrapContent);
        hint.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        hint.attributes.insert("font-size".to_string(), px(12.0));

        let mut input = Component::new("Input".to_string());
        input.id = 702;
        input.attributes.insert("placeholder".to_string(), AttrValue::String("请输入 VIP 查看密码".to_string()));
        input.attributes.insert("password".to_string(), AttrValue::Bool(true));
        input.attributes.insert("width".to_string(), AttrValue::MatchParent);
        input.attributes.insert("height".to_string(), px(34.0));

        let mut err = Component::new("Label".to_string());
        err.id = 703;
        err.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        err.attributes.insert("width".to_string(), AttrValue::MatchParent);
        err.attributes.insert("height".to_string(), AttrValue::WrapContent);
        err.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        err.attributes.insert("font-size".to_string(), px(12.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 900;
        v.attributes.insert("space".to_string(), px(10.0));
        v.attributes.insert("padding-top".to_string(), px(6.0));
        v.attributes.insert("padding-bottom".to_string(), px(4.0));
        v.children.push(hint);
        v.children.push(input);
        v.children.push(err);

        let mut d = Dialog::new(0.0, 0.0, 460.0, 250.0, "VIP 查看密码");
        d.show();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 0.0, 40.0, 460.0, 160.0);

        let rect = |d: &Dialog, id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        let (hx, hy, hw, hh) = rect(&d, 701);
        let (_, iy, _, ih) = rect(&d, 702);
        // ① 说明行必须按多行计高（估侧 ≥2 行 = 2×(12+4)），且矩形不得压到 Input
        assert!(hh >= 32.0, "多行说明行 wrap_content 高度应≥2 行，实得 {}", hh);
        assert!(
            hy + hh <= iy + 0.5,
            "说明行矩形不得压到输入框：label bottom {} vs input top {}",
            hy + hh, iy
        );
        // ② 点输入框中心并打字
        let mut r = NoopRender;
        let cx = hx + hw / 2.0;
        let cy = iy + ih / 2.0;
        assert!(
            d.handle_mouse_click(cx, cy, &mut r).is_none(),
            "点输入框不应关闭对话框"
        );
        d.handle_char_input('a');
        let w = d.find_widget_by_id(702).expect("输入框应已建件");
        let w = w.lock().unwrap();
        let input = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
            .expect("702 应为 Input");
        assert_eq!(input.text, "a", "点击输入框后打字应进入 Input");
    }

    /// ecg-mis VIP 密码框的**真实链路**复现：绑定文本（`{{vip_pwd_hint}}`）建件期为空、
    /// 开框后才经 `set_inner_widget_attr` 推入。推入后必须重排：说明行盒高按行数扩展、
    /// 输入框等兄弟整体下移，说明行矩形不得压到输入框；点输入框打字仍要能进字。
    #[test]
    fn vip_pwd_dialog_bound_hint_reflows_after_push() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        const HINT: &str = "这一例还没有查看密码（D20 之前标的 VIP 与演示数据都没存下密码）。设一个之后：\n你（设置人）可直接查看它的完整内容；其他账号在列表里只看到科室和病历号，其余都是 ***，必须输入此密码才能解锁查看。密码至少 4 位，请牢记；忘记只能取消 VIP 后重新设置。";

        // 建件期：text 还是绑定（此处以空 String 形态等价建件，与「拿不到真实文本」一致）
        let mut hint = Component::new("Label".to_string());
        hint.id = 711;
        hint.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        hint.attributes.insert("width".to_string(), AttrValue::MatchParent);
        hint.attributes.insert("height".to_string(), AttrValue::WrapContent);
        hint.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        hint.attributes.insert("font-size".to_string(), px(12.0));

        let mut input = Component::new("Input".to_string());
        input.id = 712;
        input.attributes.insert("password".to_string(), AttrValue::Bool(true));
        input.attributes.insert("width".to_string(), AttrValue::MatchParent);
        input.attributes.insert("height".to_string(), px(34.0));

        let mut err = Component::new("Label".to_string());
        err.id = 713;
        err.attributes.insert("text".to_string(), AttrValue::String(String::new()));
        err.attributes.insert("width".to_string(), AttrValue::MatchParent);
        err.attributes.insert("height".to_string(), AttrValue::WrapContent);
        err.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        err.attributes.insert("font-size".to_string(), px(12.0));

        let mut v = Component::new("VLayout".to_string());
        v.id = 901;
        v.attributes.insert("space".to_string(), px(10.0));
        v.children.push(hint);
        v.children.push(input);
        v.children.push(err);

        let mut d = Dialog::new(0.0, 0.0, 460.0, 250.0, "VIP 查看密码");
        d.show();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(v);
        d.build_content_children(&host, 20.0, 40.0, 420.0, 165.0);

        let rect = |d: &Dialog, id: u64| {
            let w = d.find_widget_by_id(id).expect("内容子件应已建件");
            let w = w.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        // 建件期（文本为空）：说明行就是单行
        let (_, hy0, _, hh0) = rect(&d, 711);
        assert!(hh0 < 32.0, "空文本建件期应为单行盒高，实得 {}", hh0);

        // 开框前后推入说明文本 → 必须重排
        assert!(d.set_inner_widget_attr(711, "text", HINT), "绑定推入应命中内容子件");
        let (hx, hy, hw, hh) = rect(&d, 711);
        assert!(hh > hh0 + 15.0, "推入说明文本后盒高应扩展为多行：{} → {}", hh0, hh);
        let (_, iy, _, ih) = rect(&d, 712);
        assert!(
            hy + hh <= iy + 0.5,
            "说明行矩形不得压到输入框：label bottom {} vs input top {}",
            hy + hh, iy
        );
        // 输入框必须被推到说明行之下（而不是留在建件期的旧位置）
        assert!(iy >= hy0 + hh0 + 10.0, "输入框应随说明行增高整体下移");

        // 点输入框中心 + 打字
        let mut r = NoopRender;
        let cx = hx + hw / 2.0;
        let cy = iy + ih / 2.0;
        assert!(d.handle_mouse_click(cx, cy, &mut r).is_none(), "点输入框不应关闭对话框");
        d.handle_char_input('x');
        d.handle_char_input('y');
        let w = d.find_widget_by_id(712).expect("输入框应已建件");
        let w = w.lock().unwrap();
        let input = w.as_any().downcast_ref::<crate::component::widget::input::Input>()
            .expect("712 应为 Input");
        assert_eq!(input.text, "xy", "重排后点输入框打字应进入 Input");

        // 错误红字推入（确认失败场景）：错误行在其后、无后续兄弟，不越界即可
        assert!(d.set_inner_widget_attr(713, "text", "VIP 查看密码至少 4 位"));
        let (_, ey, _, eh) = rect(&d, 713);
        assert!(eh >= 16.0, "错误行推入后盒高应≥1 行，实得 {}", eh);
        assert!(ey >= iy + ih, "错误行应在输入框之下");
    }

    /// 模拟 `#[derive(FieldAccessor)]` 生成物的树节点（手写 FieldGettable + 注册转换器，
    /// 与宏 ctor 注册的四个函数逐一等价——否则 `set_data_any` 的 Any→TreeItemData 转换
    /// 会退化为「无 children、无字段读取」的空壳行）。
    #[derive(Clone, Debug, Default)]
    struct DialogTestNode {
        id: String,
        name: String,
        children: Vec<DialogTestNode>,
    }

    impl DialogTestNode {
        fn leaf(id: &str) -> Self {
            Self { id: id.to_string(), name: id.to_string(), children: Vec::new() }
        }
        fn group(id: &str, children: Vec<DialogTestNode>) -> Self {
            Self { id: format!("grp:{id}"), name: id.to_string(), children }
        }
    }

    impl crate::component::widget::list::FieldGettable for DialogTestNode {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "id" => Some(huiyu_gui_common::Value::String(self.id.clone())),
                "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                _ => None,
            }
        }
        fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
            match name {
                "children" => Some(Box::new(self.children.clone())),
                _ => None,
            }
        }
    }

    /// **复现「管理科室树空白」的完整链路**：Dialog → VLayout(weight) → Tree{data 绑定}
    /// + TreeItemLayout 行模板，数据经 `WidgetRegistry::set_tree_data_any`（sync_view_data
    ///   的同一条出口）回灌。三件事必须同时成立：
    /// 1. Dialog 自己的纵向布局把 `height:0 + weight:1` 的树撑到实际高度（撑不到＝权重缺口）；
    /// 2. `set_tree_data_any` 按数值 id 下钻 Dialog 命中树（命中不了＝回灌静默丢失）；
    /// 3. 转换器注册后子树递归成真节点、勾选联动可用（缺了＝整树退化成空壳行）。
    #[test]
    fn dialog_inner_tree_weight_layout_and_data_any_push() {
        use crate::component::widget::tree::{register_tree_item_converter, Tree};

        // 注册转换器 + key/display/字段读取器（等价 FieldAccessor ctor 的完整注册）
        register_tree_item_converter::<DialogTestNode>(|any| {
            any.downcast::<DialogTestNode>().ok().map(|c| Box::new(*c) as Box<dyn crate::component::widget::tree::TreeItemData>)
        });
        crate::component::widget::tree::register_tree_item_field_readers::<DialogTestNode>(
            |any| any.downcast_ref::<DialogTestNode>().map(|n| n.id.clone()),
            |any| any.downcast_ref::<DialogTestNode>().map(|n| n.name.clone()),
        );
        crate::component::widget::tree::register_tree_item_field_getter::<DialogTestNode>(|any, field| {
            any.downcast_ref::<DialogTestNode>().and_then(|n| match field {
                "id" => Some(n.id.clone()),
                "name" => Some(n.name.clone()),
                _ => None,
            })
        });
        crate::component::widget::tree::register_tree_item_clone_fn::<DialogTestNode>();

        // 组件树：Tree 带行模板（与 user_manage.ui 的 dept_tree 逐字同构的关键属性）
        let mut label_c = Component::new("Label".to_string());
        label_c.id = 810;
        label_c.attributes.insert("text".to_string(), AttrValue::String("标题".to_string()));
        label_c.attributes.insert("width".to_string(), AttrValue::MatchParent);
        label_c.attributes.insert("height".to_string(), AttrValue::WrapContent);

        let mut row_lbl = Component::new("Label".to_string());
        row_lbl.id = 812;
        row_lbl.attributes.insert("text".to_string(), AttrValue::String("{{name}}".to_string()));
        row_lbl.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row_lbl.attributes.insert("height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));

        let mut row_h = Component::new("HLayout".to_string());
        row_h.id = 811;
        row_h.attributes.insert("width".to_string(), AttrValue::MatchParent);
        row_h.attributes.insert("height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));
        row_h.children.push(row_lbl);

        let mut tpl = Component::new("TreeItemLayout".to_string());
        tpl.id = 811;
        tpl.children.push(row_h);

        let mut tree_c = Component::new("Tree".to_string());
        tree_c.id = 800;
        tree_c.attributes.insert("width".to_string(), AttrValue::MatchParent);
        tree_c.attributes.insert("height".to_string(), AttrValue::Number(0.0, Some("px".to_string())));
        tree_c.attributes.insert("weight".to_string(), AttrValue::Weight(1));
        tree_c.attributes.insert("data".to_string(), AttrValue::Interpolation("dept_tree_rows".to_string()));
        tree_c.attributes.insert("checkable".to_string(), AttrValue::Bool(true));
        tree_c.attributes.insert("row-height".to_string(), AttrValue::Number(34.0, Some("px".to_string())));
        tree_c.children.push(tpl);

        let mut v = Component::new("VLayout".to_string());
        v.id = 801;
        v.attributes.insert("width".to_string(), AttrValue::MatchParent);
        v.attributes.insert("height".to_string(), AttrValue::MatchParent);
        v.children.push(label_c);
        v.children.push(tree_c);

        let mut dlg_c = Component::new("Dialog".to_string());
        dlg_c.id = 802;
        dlg_c.children.push(v);

        let mut d = Dialog::new(0.0, 0.0, 700.0, 660.0, "管理科室");
        d.show();
        d.build_content_children(&dlg_c, 20.0, 40.0, 660.0, 580.0);

        // ⓪ 建件期 DSL 默认值：与真实 dept_tree 相同——`default-expand-level: 2` 在建件期
        //    经 set_attr 立即重放（此时树还是空的，只记参数）。
        {
            let tree_ptr = d.find_widget_by_id(800).expect("Tree 内容子件应已建件");
            let mut w = tree_ptr.lock().unwrap();
            w.as_any_mut().downcast_mut::<Tree>().expect("800 应为 Tree").set_attr("default-expand-level", "2");
        }

        // ① 权重布局：树必须拿到「总高 − 标题行」的实际高度，而不是停在 0
        let tree_ptr = d.find_widget_by_id(800).expect("Tree 内容子件应已建件");
        let (_, _, tw, th) = {
            let w = tree_ptr.lock().unwrap();
            let (x, y) = w.get_position();
            let (sw, sh) = w.get_size();
            (x, y, sw, sh)
        };
        assert!(th > 100.0, "height:0 + weight:1 的树在 Dialog 内应被撑到实际高度，实得 {th}");
        assert!(tw > 100.0, "树宽应 match_parent，实得 {tw}");

        // ② 数据回灌：走 WidgetRegistry::set_tree_data_any（与 sync_view_data 同一条出口）
        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        let dlg_ptr: crate::component::widget::widget_trait::WidgetPtr =
            std::sync::Arc::new(std::sync::Mutex::new(Box::new(d) as Box<dyn crate::component::widget::widget_trait::Widget>));
        reg.insert(700, dlg_ptr);

        let hospital = DialogTestNode::group("医院", vec![
            DialogTestNode::group("院区", vec![DialogTestNode::leaf("心内科"), DialogTestNode::leaf("呼吸科")]),
        ]);
        let items: Vec<Box<dyn std::any::Any + Send + Sync>> = vec![Box::new(hospital)];
        assert!(
            reg.set_tree_data_any(800, items),
            "set_tree_data_any 必须下钻 Dialog 命中树（返回 false ⇒ 回灌静默丢失）"
        );

        // ③ 树内容：根 1 个、其下嵌套完整（转换器生效），勾选联动可用
        let tree_ptr = reg.get(700).unwrap();
        let found = tree_ptr.lock().unwrap().inner_widget_by_numeric_id(800);
        let tree_ptr = found.expect("Dialog 顶层件应能按数值 id 找到树");
        let mut w = tree_ptr.lock().unwrap();
        let tree = w.as_any_mut().downcast_mut::<Tree>().expect("800 应为 Tree");
        assert_eq!(tree.root_count(), 1);
        assert!(tree.visible_row_count() >= 2, "数据就位后可见行数应≥2（医院/院区：expand-level=2 只展开根层），实得 {}", tree.visible_row_count());

        // ④ 真实 .ui 的属性全序列逐个重放（dept_tree 的 DSL 属性表，除 expand-level 已在
        //    建件期设过）——每步后都查可见行数，哪一步把可见行数打到 0，哪一步就是「树空白」元凶。
        let spec = "心内科,呼吸科";
        let replay: [(&str, &str); 6] = [
            ("row-height", "34"),
            ("indent-width", "16"),
            ("checkable", "true"),
            ("searchable", "true"),
            ("search-match-key", "false"),
            ("filter-text", ""),
        ];
        for (name, value) in replay {
            tree.set_attr(name, value);
            assert!(
                tree.visible_row_count() >= 2,
                "set_attr(\"{name}\", \"{value}\") 后可见行数归零——树空白元凶"
            );
        }
        tree.set_attr("reapply-defaults", "true");
        tree.set_attr("default-checked", spec);
        assert!(tree.visible_row_count() >= 2, "default-checked 重放后可见行数归零");

        // 勾选容器 = 全选其下叶子（与业务侧「勾医院全选科室」一致）
        tree.set_default_checked("grp:医院");
        let keys = tree.get_checked_keys();
        assert!(keys.contains(&"心内科".to_string()) && keys.contains(&"呼吸科".to_string()), "容器勾选应传播到叶子，实得 {keys:?}");
    }

    /// 0.1.16：Dialog 内容区 HLayout 内的 VLayout 卡片若声明了 border-color {{}} 绑定，
    /// 容器自身必须建件并登记为 DialogChild，否则选中边框在运行期永远 MISS。
    #[test]
    fn nested_layout_container_border_binding_reaches_dialog_child() {
        let mut card = Component::new("VLayout".to_string());
        card.id = 9003;
        card.attributes.insert("width".to_string(), AttrValue::String("200px".to_string()));
        card.attributes.insert("height".to_string(), AttrValue::String("74px".to_string()));
        card.attributes.insert("border-width".to_string(), AttrValue::String("2px".to_string()));
        card.attributes.insert(
            "border-color".to_string(),
            AttrValue::Interpolation("skin_dark_border".to_string()),
        );
        let mut label = Component::new("Label".to_string());
        label.id = 9004;
        label.attributes.insert("text".to_string(), AttrValue::String("深色".to_string()));
        card.children.push(label);

        let mut row = Component::new("HLayout".to_string());
        row.id = 9002;
        row.children.push(card);

        let mut host = Component::new("VLayout".to_string());
        host.id = 9001;
        host.children.push(row);

        let mut dlg = Dialog::new(0.0, 0.0, 500.0, 300.0, "换肤");
        dlg.build_content_children(&host, 0.0, 0.0, 500.0, 300.0);
        assert!(
            dlg.content_children.iter().any(|dc| dc.id == 9003),
            "带外观绑定的嵌套 VLayout 应登记为 DialogChild"
        );
        assert!(
            dlg.set_inner_widget_attr(9003, "border-color", "#20808D"),
            "嵌套 VLayout 的 border-color 绑定必须命中"
        );
        let style = dlg.content_children.iter()
            .find(|dc| dc.id == 9003)
            .and_then(|dc| dc.widget.lock().ok())
            .and_then(|w| w.as_any().downcast_ref::<crate::component::widget::layout::Layout>()
                .and_then(|l| l.border_color.clone()));
        assert_eq!(style, Some(ColorStyle::Color(Color::rgb(0x20, 0x80, 0x8D))));
    }

    /// 内容区非 Button 子件（HLayout / Label / Image）声明 `@click` 时同样派发 Click，
    /// 未声明者仍吞掉点击不关闭模态框。
    #[test]
    fn content_layout_click_handler_dispatches_click() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        let mut row = Component::new("HLayout".to_string());
        row.id = 921;
        row.attributes.insert("height".to_string(), px(36.0));
        row.attributes.insert(
            "background-color".to_string(),
            AttrValue::String("transparent".to_string()),
        );
        row.attributes.insert(
            "@click".to_string(),
            AttrValue::String("on_pick_sqlite".to_string()),
        );
        let mut label = Component::new("Label".to_string());
        label.id = 922;
        label.attributes.insert("width".to_string(), px(60.0));
        label.attributes.insert("height".to_string(), px(20.0));
        row.children.push(label);

        let mut plain = Component::new("HLayout".to_string());
        plain.id = 923;
        plain.attributes.insert("height".to_string(), px(36.0));

        let mut host = Component::new("Dialog".to_string());
        host.children.push(row);
        host.children.push(plain);

        let mut d = Dialog::new(0.0, 0.0, 400.0, 300.0, "t");
        d.is_visible = true;
        d.is_modal = true;
        d.build_content_children(&host, 20.0, 46.0, 360.0, 120.0);
        let mut r = NoopRender;

        assert!(d.handle_mouse_click(60.0, 80.0, &mut r).is_none());
        let events = d.take_pending_events();
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click
                && e.value.as_ref().and_then(|v| v.as_str()) == Some("on_pick_sqlite")),
            "HLayout 声明的 @click 应派发 Click(handler)"
        );
        assert!(d.is_visible, "命中内容行不应关闭模态框");

        assert!(d.handle_mouse_click(60.0, 130.0, &mut r).is_none());
        assert!(d.take_pending_events().is_empty(), "未声明 @click 的内容行不应产生事件");
        assert!(d.is_visible, "未声明 @click 的内容行仍应吞掉点击防误关");
    }

    /// 同一个 Dialog 复用时，显式显示入口（registry 调用 `rebuild_content()` + `show()`）
    /// 必须按最新模板重建内容子件：标题、提示与表单行数都随本轮模型变化，不得残留上一轮的输入/列集。
    /// 同时校验：① 仅 `show()` 不重建（整树重建恢复可见宿主时须保住刚重放的绑定值）；
    /// ② 运行期 `height` 变更后内容区按当前面板高度重算。
    #[test]
    fn show_rebuilds_content_children_from_latest_template() {
        fn px(v: f32) -> AttrValue {
            AttrValue::Number(v, Some("px".to_string()))
        }
        fn label(id: u64, text: &str) -> Component {
            let mut c = Component::new("Label".to_string());
            c.id = id;
            c.attributes.insert("height".to_string(), px(30.0));
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c
        }
        let label_text = |d: &Dialog, id: u64| -> Option<String> {
            let w = d.find_widget_by_id(id)?;
            let w = w.lock().unwrap();
            w.as_any().downcast_ref::<crate::component::widget::label::Label>()
                .map(|l| l.text.clone())
        };

        let mut d = Dialog::new(0.0, 0.0, 400.0, 420.0, "行数据编辑");
        let first = d.content_area_rect();
        let mut host = Component::new("Dialog".to_string());
        host.children.push(label(931, "新增行 · devices"));
        host.children.push(label(932, "留空表示使用列默认值"));
        d.build_content_children(&host, first.0, first.1, first.2, first.3);
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("新增行 · devices"));
        assert_eq!(d.content_children.len(), 2);
        // 模拟上一轮残留的输入焦点与未消费事件，重开时须清零
        d.focused_child = Some(d.content_children[0].widget.clone());
        d.pending_events.push(Event::new(EventType::Input, 931));
        d.hide();

        // 应用侧把标题/提示/列集改为编辑态（少一列主键），并调小 dialog 高度
        d.set_size(400.0, 340.0);
        let mut host2 = Component::new("Dialog".to_string());
        host2.children.push(label(931, "编辑行 · devices 第 1 行"));
        host2.children.push(label(932, "仅提交修改过的列"));
        host2.children.push(label(933, "name"));
        d.build_content_children(&host2, first.0, first.1, first.2, first.3);
        // 模拟整树重建后的绑定重放：推入当前模型文本，再调 show() 恢复可见宿主
        d.set_inner_widget_attr(931, "text", "编辑行 · devices 第 1 行");
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("编辑行 · devices 第 1 行"),
            "仅 show() 不得重建，否则整树重建重放的绑定会被清回 DSL 初值");

        // 模拟显式打开（新增→取消→编辑）：按最新模板重建 + show()
        d.rebuild_content();
        d.show();
        assert_eq!(label_text(&d, 931).as_deref(), Some("编辑行 · devices 第 1 行"));
        assert_eq!(label_text(&d, 932).as_deref(), Some("仅提交修改过的列"));
        assert_eq!(d.content_children.len(), 3, "表单行数应随最新模板变化，不残留上一轮列集");
        assert!(d.focused_child.is_none(), "重开时须清除旧输入焦点");
        assert!(d.take_pending_events().is_empty(), "重开时须丢弃上一轮未消费事件");
        let expect_h = (340.0 - d.title_bar_height - d.button_area_height).max(0.0);
        assert!((d.content_rect.3 - expect_h).abs() < 0.5, "内容区高度应跟随当前面板高度");
    }
}
