#[cfg(test)]
mod tests {
    use super::*;

    fn badge() -> Badge {
        Badge::new(10.0, 20.0, 100.0, 50.0)
    }

    /// 徽标视觉属性变化必须请求整帧：标记浮在包裹内容之上，增量擦除无法恢复被覆盖的兄弟件。
    #[test]
    fn visual_attr_change_requests_full_render_to_repaint_overlapped_content() {
        use crate::component::widget::widget_trait::WidgetRegistry;
        let mut reg = WidgetRegistry::new();
        reg.insert(7, std::sync::Arc::new(std::sync::Mutex::new(
            Box::new(badge()) as Box<dyn Widget>,
        )));

        reg.set_widget_attr(7, "value", "3");
        assert!(reg.needs_full_render(), "徽标变化须交回整帧重合成被覆盖的内容");

        reg.set_needs_full_render(false);
        reg.set_widget_attr(7, "value", "3");
        assert!(!reg.needs_full_render(), "绑定重放同值不应重复请求整帧");
    }

    /// 增量帧隐藏标记时**不画任何擦除底色**，只清空足迹记账。
    /// 旧实现用祖先底色铺一块不透明矩形，在蓝色顶栏/选中灰底按钮上留下白框；
    /// 真擦除交回整帧重合成（见 `dirty_badge_needs_full_render`）。
    #[test]
    fn incremental_hidden_mark_does_not_paint_opaque_eraser() {
        let mut b = badge();
        b.value = "5".to_string();

        let mut noop = NoopRender;
        b.render_mark(&mut noop);
        let old = b.last_mark_rect.get().expect("首次绘制应记录足迹");

        b.value = "0".to_string();
        b.show_zero = true;
        b.set_render_incremental(true);
        let mut counter = DrawCounter::new();
        b.render(&mut counter);

        assert_eq!(counter.count(), 0, "隐藏帧不得画擦除底色，也不画新标记");
        assert!(b.last_mark_rect.get().is_none(), "隐藏后必须清空旧足迹记账");
        assert!(old.2 > 0.0 && old.3 > 0.0);
    }

    /// 标记变化时，局部脏区必须同时覆盖旧足迹与新足迹。
    #[test]
    fn incremental_dirty_region_covers_old_and_new_mark() {
        let mut b = badge();
        b.value = "1".to_string();
        let mut noop = NoopRender;
        b.render_mark(&mut noop);
        let old = b.last_mark_rect.get().unwrap();

        b.value = "123456789".to_string();
        b.set_render_incremental(true);
        let hint = b.dirty_region_hint().unwrap();
        assert_eq!(hint.len(), 1);
        let r = hint[0];
        assert!(r.0 <= old.0 && r.1 <= old.1, "脏区必须包含旧足迹左上角");
        assert!(r.0 + r.2 >= old.0 + old.2 && r.1 + r.3 >= old.1 + old.3, "脏区必须包含旧足迹右下角");
        assert!(r.0 + r.2 >= b.x + b.width, "新标记变宽后也不能被裁掉");
    }

    /// 默认不再强塞 max=99：value 数字原样显示；显式设 max 且超过才出 "{max}+"。
    #[test]
    fn max_is_opt_in_no_default_clamp() {
        let mut b = badge();
        b.value = "128".to_string();
        assert_eq!(b.max, None, "默认无 max");
        assert_eq!(b.display_text(), "128", "未设 max 时不截断");
        b.max = Some(99);
        assert_eq!(b.display_text(), "99+", "超过 max 显示 max+");
    }

    /// prefix/suffix 拼在核心文本两侧，实现"自定义展示什么"。
    #[test]
    fn prefix_suffix_compose_display_text() {
        let mut b = badge();
        b.value = "8".to_string();
        b.prefix = "共 ".to_string();
        b.suffix = " 条".to_string();
        assert_eq!(b.display_text(), "共 8 条");
    }

    /// 值与前后缀均为空 → 不显示标记；仅有前后缀文本时仍显示。
    #[test]
    fn visibility_depends_on_composed_content() {
        let mut b = badge();
        assert!(!b.is_mark_visible(), "空内容不显示");
        b.prefix = "新".to_string();
        assert!(b.is_mark_visible(), "仅前缀也算有内容");
        let mut dot = badge();
        dot.is_dot = true;
        assert!(dot.is_mark_visible(), "圆点恒显示（未隐藏时）");
    }

    /// show-zero 语义：默认 false → value 为 0 仍显示标记；
    /// show-zero=true → value 为 0 时隐藏标记（非数字 0 / 前缀文本不受影响）。
    #[test]
    fn show_zero_hides_mark_when_true_and_value_is_zero() {
        // 默认 false：value=0 依然显示标记
        let mut b = badge();
        assert!(!b.show_zero, "默认 show_zero=false");
        b.value = "0".to_string();
        assert!(b.is_mark_visible(), "默认下 value=0 仍显示");

        // 置 true：value=0 隐藏标记
        b.show_zero = true;
        assert!(!b.is_mark_visible(), "show-zero=true 且 value=0 时隐藏标记");

        // value 非 0 时不受 show-zero 影响
        b.value = "5".to_string();
        assert!(b.is_mark_visible(), "show-zero=true 但 value≠0 仍显示");

        // "0.0" 等数字 0 也按隐藏处理
        b.value = "0.0".to_string();
        assert!(!b.is_mark_visible(), "value=0.0 亦视为零值隐藏");

        // 子组件渲染与标记显隐无关：标记隐藏时内容子件仍照常绘制（子件被调用），
        // 而标记本身零笔（render_mark 因 is_mark_visible=false 直接返回）。
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let probe: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(PosProbe {
            x: 10.0,
            y: 20.0,
            log: log.clone(),
        }) as Box<dyn Widget>));
        let mut b = badge();
        b.value = "0".to_string();
        b.show_zero = true;
        b.set_children(vec![(1, probe)], vec![]);
        let mut counter = DrawCounter::new();
        b.render(&mut counter);
        assert!(!log.lock().unwrap().is_empty(), "标记隐藏时子组件仍应被绘制");
        assert_eq!(counter.count(), 0, "标记隐藏时 render_mark 不应绘制任何笔");
    }

    /// type 支持 error 主名与 danger 旧别名，且大小写/空白归一；默认（空）为红。
    #[test]
    fn type_error_alias_and_normalization() {
        let red = Color::rgb(245, 108, 108);
        let mut b = badge();
        assert_eq!(b.theme_color(), red, "未指定 type 默认红");
        b.badge_type = "error".to_string();
        assert_eq!(b.theme_color(), red);
        b.badge_type = "DANGER ".to_string();
        assert_eq!(b.theme_color(), red, "danger 为兼容别名");
        b.badge_type = "Primary".to_string();
        assert_eq!(b.theme_color(), Color::rgb(64, 158, 255), "大小写归一");
        // color 覆盖主题色
        b.color = Some(Color::rgb(1, 2, 3));
        assert_eq!(b.theme_color(), Color::rgb(1, 2, 3));
    }

    /// corner 四角定位锚点 + offset 叠加。
    #[test]
    fn mark_anchor_follows_corner_and_offset() {
        let mut b = badge(); // x=10 y=20 w=100 h=50
        assert_eq!(b.mark_anchor(), (110.0, 20.0), "默认右上");
        b.corner = "top-left".to_string();
        assert_eq!(b.mark_anchor(), (10.0, 20.0));
        b.corner = "bottom_right".to_string();
        assert_eq!(b.mark_anchor(), (110.0, 70.0), "下划线别名归一");
        b.corner = "bottom-left".to_string();
        b.offset_x = 5.0;
        b.offset_y = -3.0;
        assert_eq!(b.mark_anchor(), (15.0, 67.0), "偏移叠加");
    }

    /// 新属性均可经派生宏按 DSL 名（kebab）绑定回填。
    #[test]
    fn new_attrs_are_bindable() {
        let mut b = badge();
        assert!(b.set_bound_attr("prefix", "共 "));
        assert!(b.set_bound_attr("suffix", " 条"));
        assert!(b.set_bound_attr("corner", "bottom-left"));
        assert!(b.set_bound_attr("offset-x", "6px"));
        assert!(b.set_bound_attr("text-color", "#303133"));
        assert!(b.set_bound_attr("border-color", "#f56c6c"));
        assert!(b.set_bound_attr("border-width", "2"));
        assert_eq!(b.prefix, "共 ");
        assert_eq!(b.suffix, " 条");
        assert_eq!(b.corner, "bottom-left");
        assert_eq!(b.offset_x, 6.0);
        assert_eq!(b.text_color, Some(Color::rgb(48, 49, 51)));
        assert_eq!(b.border_color, Some(Color::rgb(245, 108, 108)));
        assert_eq!(b.border_width, 2.0);
    }

    /// 空操作渲染器：本组测试只关心绘制时的坐标，不校验像素。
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
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 位置探针：渲染时把自身当前坐标写入共享日志，用于观察「子件画在哪儿」。
    struct PosProbe {
        x: f32,
        y: f32,
        log: std::sync::Arc<std::sync::Mutex<Vec<(f32, f32)>>>,
    }

    impl Widget for PosProbe {
        fn render(&self, _render: &mut dyn Render) {
            self.log.lock().unwrap().push((self.x, self.y));
        }
        fn set_position(&mut self, x: f32, y: f32) {
            self.x = x;
            self.y = y;
        }
        fn set_size(&mut self, _width: f32, _height: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (self.x, self.y)
        }
        fn get_size(&self) -> (f32, f32) {
            (10.0, 10.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    }

    /// 根因回归：滚动容器只平移徽标本身（每帧 `set_position` → `render` → 复位），
    /// 内部内容子件若不自带平移，滚动后包裹的文字/图片会钉在布局绝对位置，
    /// 而标记（按实时 `self.x/self.y` 计算）却跟着走——即「徽标文字不随滚动条滚动」。
    #[test]
    fn content_follows_scrolled_badge_origin() {
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let probe: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(PosProbe {
            x: 10.0,
            y: 20.0,
            log: log.clone(),
        }) as Box<dyn Widget>));
        let mut b = Badge::new(10.0, 20.0, 80.0, 32.0);
        b.set_children(vec![(1, probe.clone())], vec![]);
        let mut render = NoopRender;

        // 未滚动：子件就画在布局坐标
        b.render(&mut render);
        assert_eq!(*log.lock().unwrap(), vec![(10.0_f32, 20.0_f32)]);

        // 滚动 48px：容器只把徽标本身移到 (10, -28)
        b.set_position(10.0, -28.0);
        b.render(&mut render);
        assert_eq!(
            log.lock().unwrap().last().copied(),
            Some((10.0, -28.0)),
            "子件必须随徽标原点一起平移，否则文字钉在布局绝对位置"
        );
        // 渲染后复位：容器的事件命中仍按内容坐标与子件布局坐标比对
        assert_eq!(probe.lock().unwrap().get_position(), (10.0, 20.0), "渲染后必须复位布局坐标");

        // 容器渲染结束会把徽标位置复位，再画（如脏子件重绘）应回到原处
        b.set_position(10.0, 20.0);
        b.render(&mut render);
        assert_eq!(log.lock().unwrap().last().copied(), Some((10.0, 20.0)));
    }

    /// 子件自定义了相对位置（非填满整块）时同样按同一位移平移，不会被拉回徽标原点。
    #[test]
    fn content_keeps_relative_offset_while_scrolled() {
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let probe: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(PosProbe {
            x: 16.0,
            y: 26.0,
            log: log.clone(),
        }) as Box<dyn Widget>));
        let mut b = Badge::new(10.0, 20.0, 80.0, 32.0);
        b.set_children(vec![(1, probe)], vec![]);
        let mut render = NoopRender;

        b.set_position(10.0, -4.0); // 上滚 24px
        b.render(&mut render);
        assert_eq!(log.lock().unwrap().last().copied(), Some((16.0, 2.0)));
    }

    // ===== 整页末尾统一合成徽标标记（render_mark / WidgetRegistry::render_badge_marks）=====

    /// 记录 draw_shape 调用次数的空渲染器：只关心「画了几笔」，不校验像素。
    /// 计数用 `AtomicUsize`——[`Render`] 要求 `Send + Sync`，`Cell` 不满足。
    struct DrawCounter {
        draws: std::sync::atomic::AtomicUsize,
    }
    impl DrawCounter {
        fn new() -> Self {
            Self { draws: std::sync::atomic::AtomicUsize::new(0) }
        }
        fn count(&self) -> usize {
            self.draws.load(std::sync::atomic::Ordering::Relaxed)
        }
    }
    impl Render for DrawCounter {
        fn draw_shape(&mut self, _shape: Shape) {
            self.draws.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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

    fn ptr(b: Badge) -> WidgetPtr {
        std::sync::Arc::new(std::sync::Mutex::new(Box::new(b) as Box<dyn Widget>))
    }

    /// render_mark 只画标记：可见徽标（数字）应画出标记底 + 文字两笔；隐藏徽标零笔。
    #[test]
    fn render_mark_draws_only_the_mark() {
        let mut visible = badge(); // x=10 y=20 w=100 h=50
        visible.value = "5".to_string();
        let mut counter = DrawCounter::new();
        visible.render_mark(&mut counter);
        assert_eq!(counter.count(), 2, "数字标记 = 胶囊底 + 文字两笔");

        let mut dot = badge();
        dot.is_dot = true;
        let mut counter = DrawCounter::new();
        dot.render_mark(&mut counter);
        assert_eq!(counter.count(), 1, "圆点标记 = 仅一笔，无文字");

        let mut hidden = badge();
        hidden.value = "5".to_string();
        hidden.hidden = true;
        let mut counter = DrawCounter::new();
        hidden.render_mark(&mut counter);
        assert_eq!(counter.count(), 0, "hidden 标记不绘制");
    }

    /// render_badge_marks 仅重放收集表内主树徽标的标记；未登记/已销毁/隐藏均不绘制。
    /// 这印证「排除滚动裁剪子树」的机制：ScrollView 等自渲染子树内的徽标根本不会被登记进表。
    #[test]
    fn render_badge_marks_replays_collected_main_tree_badges() {
        use crate::component::widget::widget_trait::WidgetRegistry;
        let mut reg = WidgetRegistry::new();

        let mut main_badge = badge(); // 主树可见徽标
        main_badge.value = "3".to_string();
        reg.insert(1, ptr(main_badge));

        let mut hidden_badge = badge(); // 主树但隐藏标记
        hidden_badge.value = "9".to_string();
        hidden_badge.hidden = true;
        reg.insert(2, ptr(hidden_badge));

        // 整树渲染入口先复位，再登记主树徽标（模拟 render_widgets_recursive 的收集）。
        reg.reset_badge_marks();
        reg.push_badge_mark(1);
        reg.push_badge_mark(2);
        // id=99 不在主树（未渲染/已销毁）——不应 panic，也不绘制。
        reg.push_badge_mark(99);

        let mut counter = DrawCounter::new();
        reg.render_badge_marks(&mut counter);
        assert_eq!(counter.count(), 2, "仅 id=1 可见徽标画 2 笔；隐藏与不存在者零笔");

        // 复位后收集表清空，重放零笔。
        reg.reset_badge_marks();
        let mut counter = DrawCounter::new();
        reg.render_badge_marks(&mut counter);
        assert_eq!(counter.count(), 0, "reset 后无徽标被重放");
    }

    /// drop_widgets 剪掉被销毁徽标 id，避免局部重建后残留旧标记被末尾统一合成重放。
    #[test]
    fn render_badge_marks_drops_destroyed_ids() {
        use crate::component::widget::widget_trait::WidgetRegistry;
        let mut reg = WidgetRegistry::new();
        let mut b = badge();
        b.value = "7".to_string();
        reg.insert(1, ptr(b));
        reg.push_badge_mark(1);

        reg.drop_widgets(&[1]);
        let mut counter = DrawCounter::new();
        reg.render_badge_marks(&mut counter);
        assert_eq!(counter.count(), 0, "销毁后收集表内 id=1 被剪除，不再重放");
    }
}
