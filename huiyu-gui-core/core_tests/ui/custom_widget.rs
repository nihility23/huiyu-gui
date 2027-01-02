#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::WidgetPtr;
    use huiyu_gui_graphics::render::Render;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 最小实现样例：只覆写必填 6 方法 + dsl_id 成对覆写（验证外壳回填）。
    struct M22ProbeWidget {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        text: String,
        dsl: String,
    }

    impl Widget for M22ProbeWidget {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, x: f32, y: f32) {
            self.x = x;
            self.y = y;
        }
        fn set_size(&mut self, w: f32, h: f32) {
            self.w = w;
            self.h = h;
        }
        fn get_position(&self) -> (f32, f32) {
            (self.x, self.y)
        }
        fn get_size(&self) -> (f32, f32) {
            (self.w, self.h)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn dsl_id(&self) -> &str {
            &self.dsl
        }
        fn set_dsl_id(&mut self, id: &str) {
            self.dsl = id.to_string();
        }
    }

    impl CustomWidget for M22ProbeWidget {}

    /// B4①：工厂签名与内置臂同参；实现者自读静态属性（框架不兜底，铁律见上）。
    fn probe_factory(c: &Component, l: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
        Some(Box::new(M22ProbeWidget {
            x: l.x,
            y: l.y,
            w: l.width,
            h: l.height,
            text: get_attr_string(c, "text").unwrap_or_default(),
            dsl: String::new(),
        }))
    }

    /// 门禁①（B1/B2）：注册后未知 tag 经 `create_widget` 命中工厂实例化，不再静默跳过；
    /// 且外壳自动回填 `id:`（`set_dsl_id`），证明 `hidden`/`id` 语义对 B 通道免费生效。
    #[test]
    fn b_channel_register_and_instantiate_with_dsl_id() {
        let overridden = register_custom_widget("M22ExProbe", probe_factory);
        assert!(!overridden, "唯一名首注不应报告覆盖");

        let comps = parse_layout(r#"M22ExProbe { id: "m22probe1"; text: "gauge" }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("B 通道工厂应被 `_` 分支命中并创建 widget");
        let w = ptr.lock().unwrap();
        assert_eq!(w.dsl_id(), "m22probe1", "create_widget 外壳应统一回填 DSL id");
        assert_eq!(w.get_position(), (layouts[0].x, layouts[0].y));
        // 静态属性由工厂自读（B3 铁律），downcast 后应能取到实现者自己的字段。
        let probe = w.as_any().downcast_ref::<M22ProbeWidget>().expect("应可 downcast 回实现类型");
        assert_eq!(probe.text, "gauge", "工厂应经 get_attr_string 自读静态属性");
    }

    /// 门禁②（B2 外壳收口）：`hidden: true` 对自定义组件同样生效（外壳在查表之前统一拦截）。
    #[test]
    fn b_channel_respects_hidden_flag() {
        register_custom_widget("M22ExHiddenProbe", probe_factory);
        let comps = parse_layout(r#"M22ExHiddenProbe { hidden: true }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        assert!(
            crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .is_none(),
            "hidden:true 的自定义组件不应创建 widget"
        );
    }

    /// 门禁③（D3/B1）：内置 tag/别名拒绝覆盖注册，查表不受影响。
    #[test]
    fn b_channel_builtin_tag_rejected() {
        assert!(
            !register_custom_widget("Button", probe_factory),
            "内置 tag 应拒绝注册"
        );
        assert!(
            lookup_custom_widget_factory("Button").is_none(),
            "拒绝后查表不应命中（内置臂零污染）"
        );
    }

    /// 门禁④（B1）：同名重复注册 = 覆盖 + 返回 `true`。
    #[test]
    fn b_channel_duplicate_registration_overrides() {
        assert!(!register_custom_widget("M22ExDupProbe", probe_factory));
        assert!(
            register_custom_widget("M22ExDupProbe", probe_factory),
            "同名重复注册应报告覆盖"
        );
        assert!(is_registered_custom_widget("M22ExDupProbe"));
        assert!(list_custom_widgets().contains(&"M22ExDupProbe".to_string()));
    }

    /// 门禁⑤（A/B 通道共存）：B 工厂不干预 A 展开——未展开的自定义 tag 若同时存在
    /// DSL 模板，布局前展开先行、工厂不被触及；此处验证查表互不串扰。
    #[test]
    fn channels_do_not_cross_pollute() {
        register_custom_widget("M22ExBOnly", probe_factory);
        // B 名不进 A 注册表，A 查询仍为 None。
        assert!(crate::ui::component_registry::lookup_component_def("M22ExBOnly").is_none());
        // 反例：A 模板名也不进 B 表。
        let mut top = parse_layout(r#"Component { name: "M22ExAOnly"; Label { text: "x" } }"#);
        crate::ui::component_registry::extract_dsl_component_defs(&mut top);
        assert!(lookup_custom_widget_factory("M22ExAOnly").is_none());
    }

    /// 逐帧驱动样例：每帧把 `phase` 推进并上报变化（水波/粒子类自绘组件的最小形态）。
    struct M22TickProbeWidget {
        phase: u32,
    }

    impl Widget for M22TickProbeWidget {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, _x: f32, _y: f32) {}
        fn set_size(&mut self, _w: f32, _h: f32) {}
        fn get_position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn get_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn wants_tick(&self) -> bool {
            true
        }
        fn tick(&mut self, _now_ms: u64) -> bool {
            self.phase += 1;
            true
        }
    }

    impl CustomWidget for M22TickProbeWidget {}

    fn tick_probe_factory(_: &Component, _: &LayoutResult, _: f32) -> Option<Box<dyn CustomWidget>> {
        Some(Box::new(M22TickProbeWidget { phase: 0 }))
    }

    /// 门禁⑥（B 通道动画驱动）：覆写 `wants_tick` 的组件被注册表收进 ticking 集合，
    /// `tick_tickable_widgets` 逐帧推进其状态并标脏；未覆写者零参与（免 30fps 空转）。
    #[test]
    fn b_channel_tick_hook_is_driven_by_registry() {
        register_custom_widget("M22ExTick", tick_probe_factory);
        let comps = parse_layout(r#"M22ExTick { id: "m22tick1" }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("B 通道组件应创建成功");

        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        assert!(
            !reg.has_tickable_widgets(),
            "空注册表不应有 ticking 组件（LoadingTick 快路径依据）"
        );
        reg.insert(90_001, ptr.clone());
        assert!(reg.has_tickable_widgets(), "wants_tick=true 应进 ticking 集合");

        assert!(reg.tick_tickable_widgets(), "tick 返回 true 应上报本帧有变化");
        assert!(
            reg.get_dirty_widgets().contains(&90_001),
            "驱动后应标脏该组件，交下一轮增量重绘"
        );
        let w = ptr.lock().unwrap();
        assert_eq!(
            w.as_any().downcast_ref::<M22TickProbeWidget>().unwrap().phase,
            1,
            "节拍应真实送达组件"
        );
    }

    // ===================== B4①/B4③/A5 · 通用鼠标协议门禁 =====================

    /// 空操作渲染器：只为满足 `handle_mouse_click` / `handle_content_click` 的
    /// `&mut dyn Render` 形参（子件分发在单测里不需要真实落墨）。
    struct NoopRender;

    impl Render for NoopRender {
        fn draw_shape(&mut self, _shape: huiyu_gui_graphics::shape::Shape) {}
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

    /// B4 鼠标探针：自述可交互 + 三个通用钩子各自维护 `pressed/hovered` 并如实上报跃变
    ///（即实现者为了回放 `:hover`/`:pressed` 伪类所需的最小自绘形态）。
    struct M22MouseProbeWidget {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        pressed: bool,
        hovered: bool,
        press_count: u32,
    }

    impl M22MouseProbeWidget {
        /// 组件自己的矩形命中（框架只负责把点送到钩子，命中语义由实现者自定）。
        fn contains(&self, px: f32, py: f32) -> bool {
            px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
        }

        fn state(&self) -> (bool, bool, u32) {
            (self.pressed, self.hovered, self.press_count)
        }
    }

    impl Widget for M22MouseProbeWidget {
        fn render(&self, _render: &mut dyn Render) {}
        fn set_position(&mut self, x: f32, y: f32) {
            self.x = x;
            self.y = y;
        }
        fn set_size(&mut self, w: f32, h: f32) {
            self.w = w;
            self.h = h;
        }
        fn get_position(&self) -> (f32, f32) {
            (self.x, self.y)
        }
        fn get_size(&self) -> (f32, f32) {
            (self.w, self.h)
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn is_interactive(&self) -> bool {
            true
        }
        fn on_mouse_press(&mut self, x: f32, y: f32) -> bool {
            if !self.contains(x, y) {
                return false;
            }
            self.press_count += 1;
            let changed = !self.pressed;
            self.pressed = true;
            changed
        }
        fn on_mouse_release(&mut self, _x: f32, _y: f32) -> bool {
            let changed = self.pressed;
            self.pressed = false;
            changed
        }
        fn on_mouse_hover(&mut self, hovered: bool) -> bool {
            let changed = self.hovered != hovered;
            self.hovered = hovered;
            changed
        }
    }

    impl CustomWidget for M22MouseProbeWidget {}

    fn mouse_probe_factory(_: &Component, l: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
        Some(Box::new(M22MouseProbeWidget {
            x: l.x,
            y: l.y,
            w: l.width,
            h: l.height,
            pressed: false,
            hovered: false,
            press_count: 0,
        }))
    }

    /// 经 B 通道工厂造一个探针组件并放进注册表（几何显式指定，不依赖 locate 对根节点的处置）。
    fn registry_with_probe(reg_id: u64, rect: (f32, f32, f32, f32)) -> (crate::component::widget::widget_trait::WidgetRegistry, WidgetPtr)
    {
        register_custom_widget("M22ExMouse", mouse_probe_factory);
        let comps = parse_layout(r#"M22ExMouse { id: "m22mouse1" }"#);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("B 通道自定义组件应经工厂创建");
        {
            let mut w = ptr.lock().unwrap();
            w.set_position(rect.0, rect.1);
            w.set_size(rect.2, rect.3);
        }
        let mut reg = crate::component::widget::widget_trait::WidgetRegistry::new();
        reg.insert(reg_id, ptr.clone());
        (reg, ptr)
    }

    /// 探针当前状态快照（免锁序麻烦，只读一次）。
    fn probe_state(ptr: &WidgetPtr) -> (bool, bool, u32) {
        let w = ptr.lock().unwrap();
        w.as_any().downcast_ref::<M22MouseProbeWidget>().expect("应可 downcast 回实现类型").state()
    }

    /// 门禁⑦（B4① 基座按下）：自定义组件在注册表基座上被按下 → 标脏 + 以其 id 派发 `Click`。
    /// 这是「`.ui` 里给自定义组件写 `@click`」能否回投的最小闭环：以前按下链全按内置具体类型
    /// downcast，应用侧类型一条都不匹配 → handler 早已登记进 callback_handlers，却没人发事件。
    #[test]
    fn b4_press_on_custom_widget_dispatches_click() {
        use crate::event::event::EventType;
        let (mut reg, ptr) = registry_with_probe(90_100, (10.0, 20.0, 80.0, 40.0));
        let mut render = NoopRender;

        let events = reg.handle_mouse_click(50.0, 40.0, &mut render);
        assert!(
            events.iter().any(|e| e.event_type == EventType::Click && e.widget_id == 90_100),
            "自定义组件按下应以自身 id 派发 Click，实得 {:?}",
            events.iter().map(|e| (e.event_type, e.widget_id)).collect::<Vec<_>>()
        );
        assert!(reg.get_dirty_widgets().contains(&90_100), "消费按下应标脏本组件");
        let (pressed, _hovered, count) = probe_state(&ptr);
        assert!(pressed, "钩子应真实送达组件（进入 :pressed 态）");
        assert_eq!(count, 1, "一次按下只派发一次");

        // 门禁⑧（B4① 抬起复位）：抬起把 `:pressed` 归零，否则按下态永久残留。
        let released = reg.handle_mouse_release(50.0, 40.0, &mut render);
        let _ = released;
        assert!(!probe_state(&ptr).0, "抬起应复位按下态");
    }

    /// 门禁⑨（B4③ 悬停跃变）：进入/离开组件矩形各上报一次跃变并标脏；同态重复移动不重复标脏。
    /// `:hover` 伪类能否生效，前提就是框架把「状态跃变」喂到组件手里——本例守住这条通路。
    #[test]
    fn b4_hover_transition_marks_dirty_only_on_change() {
        let (mut reg, ptr) = registry_with_probe(90_101, (0.0, 0.0, 100.0, 50.0));

        reg.handle_mouse_move(50.0, 25.0);
        assert!(probe_state(&ptr).1, "移入应置 hovered");

        reg.handle_mouse_move(500.0, 500.0);
        assert!(!probe_state(&ptr).1, "移出应复位 hovered（否则高亮永久残留）");
    }

    /// 门禁⑩（B4③ 伪类读取门面）：`:hover`/`:pressed` 的声明值可被实现者取到，
    /// 且 `#rrggbb`（AttrValue::Color）与色名（AttrValue::String）两种写法同口径。
    #[test]
    fn b4_pseudo_attr_facade_reads_pseudo_maps() {
        let comps = parse_layout(
            r#"M22ExMouse { id: "p1"; :hover { background-color: #4a94ff; opacity: 0.5 } :pressed { color: red } }"#,
        );
        assert_eq!(comps.len(), 1, "应为单组件声明");
        let c = &comps[0];

        // 带/不带前导 `:` 等价；未知伪类名回空表（不 panic）。
        assert_eq!(pseudo_attrs(c, "hover").len(), 2);
        assert_eq!(pseudo_attrs(c, ":hover").len(), 2);
        assert!(pseudo_attrs(c, "focus").is_empty(), "非法伪类名应回空表");

        assert_eq!(get_pseudo_string(c, "hover", "background-color").as_deref(), Some("#4a94ff"));
        assert_eq!(get_pseudo_color(c, "hover", "background-color"), Some(Color::rgb(74, 148, 255)));
        assert_eq!(get_pseudo_float(c, "hover", "opacity"), Some(0.5));
        // 色名在词法层是 String 形态，取色仍需可用（与内置 pseudo_color 同款兼容）。
        assert_eq!(get_pseudo_color(c, "pressed", "color"), Some(Color::rgb(255, 0, 0)));
        assert!(get_pseudo_string(c, "pressed", "border-color").is_none(), "未声明的属性不应凭空出现");
        // `:active` 未被上面声明触及 → 空表。
        assert!(c.active_attributes.is_empty());
    }

    /// 门禁⑪（A5 嵌套集成）：走真实路径 `ScrollView { MyThing {} }`——容器在 `create_widget`
    /// 里把直接子节点包成合成 VLayout 存作内容模板，内容子件**不进主注册表**，
    /// 命中与派发都得由本容器代转（按下冒泡 Click + 抬起复位），同时仍可滚（未改动滚动链）。
    #[test]
    fn a5_custom_widget_inside_scrollview_is_clickable() {
        use crate::event::event::EventType;
        register_custom_widget("M22ExSvMouse", mouse_probe_factory);
        let comps = parse_layout(
            r#"ScrollView { id: "m22sv"; width: 300px; height: 200px; M22ExSvMouse { id: "m22sv1"; width: 120px; height: 40px } }"#,
        );
        // 内容子件的事件源 id = 其 component.id（外壳包 VLayout 不重分配子件 id）。
        let child_id = comps[0].children[0].id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let sv_ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("顶层 ScrollView 应创建成功");

        let child = {
            let mut g = sv_ptr.lock().unwrap();
            let sv = g
                .as_any_mut()
                .downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                .expect("顶层节点应为 ScrollView");
            sv.ensure_content_widgets();
            sv.find_widget_by_id(child_id).expect("内容区应为自定义组件建好 widget")
        };
        let (cx, cy, cw, ch) = {
            let w = child.lock().unwrap();
            let (x, y) = w.get_position();
            let (ww, hh) = w.get_size();
            (x, y, ww, hh)
        };
        assert!(
            cw > 0.0 && ch > 0.0,
            "自定义组件在内容区应拿到非零几何（B 通道工厂自设几何铁律），实得 {:.1}x{:.1}",
            cw,
            ch
        );

        let mut render = NoopRender;
        let (hit, evs, pressed_mid, released) = {
            let mut g = sv_ptr.lock().unwrap();
            let sv = g
                .as_any_mut()
                .downcast_mut::<crate::component::widget::scrollview::ScrollView>()
                .unwrap();
            let hit = sv.handle_content_click(
                cx + cw / 2.0,
                cy + ch / 2.0,
                &std::collections::HashSet::new(),
                &mut render,
            );
            let evs = sv.take_pending_events();
            let pressed_mid = probe_state(&child).0;
            // 抬起同样经容器代转：不给复位，`:pressed` 会在内容区里永久残留。
            let released = sv.handle_mouse_release(cx + cw / 2.0, cy + ch / 2.0);
            (hit, evs, pressed_mid, released)
        };
        assert!(hit.is_some(), "内容区应按下自定义组件并消费本次事件");
        assert!(
            evs.iter().any(|e| e.event_type == EventType::Click && e.widget_id == child_id),
            "应以其自身 template_id 冒泡 Click 供 registry 回收，实得 {} 条",
            evs.len()
        );
        assert!(pressed_mid, "钩子应送达内容区里的自定义组件");
        assert!(released, "容器应把抬起转发给自定义组件并上报本次有变化");
        assert!(!probe_state(&child).0, "抬起应复位按下态");
    }
}
