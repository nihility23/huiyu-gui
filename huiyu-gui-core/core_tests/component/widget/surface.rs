#[cfg(test)]
mod tests {
    use super::*;

    /// 新建 Surface 的默认状态：CPU 双缓冲通路、无流层挂接、fit 默认 contain。
    #[test]
    fn surface_defaults_to_cpu_pipeline() {
        let s = Surface::new(0.0, 0.0, 320.0, 180.0);
        assert!(!s.is_stream_attached(), "默认不应挂接流层");
        assert!(!s.stream_wanted, "默认不应有流层意图");
        assert_eq!(s.fit, SurfaceFit::Contain, "默认 fit 应为 contain");
        assert_eq!(s.state(), SurfaceState::Created);
        assert!(!s.below_ui, "默认流层画在 UI 之上（历史行为），below_ui 应为 false");
    }

    /// DSL `below-ui: true` 须在挂接**之前**落地：工厂臂先于 `set_attr("stream","true")` 写它，
    /// attach_stream 读取该字段决定层序。本用例钉住 set_attr 对两种布尔写法的解析（与
    /// catalog 的 Bool 属性口径一致），保证「写 true 却仍画在上层抹掉协作光标」不再复发。
    #[test]
    fn below_ui_attr_parses_and_flips_back() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("below_probe");
        s.set_attr("below-ui", "true");
        assert!(s.below_ui, "set_attr('below-ui','true') 应置位");
        s.set_attr("below-ui", "false");
        assert!(!s.below_ui, "set_attr('below-ui','false') 应复位");
    }

    /// DSL `stream: "true"` 在无 Application 单例（未起窗）时**记下意图但不挂接**，
    /// 且不改变 set_frame 的 CPU 行为——为「业务在 CPU 后端也照写不误」铺路。
    #[test]
    fn dsl_stream_true_marks_intent_only_when_backend_absent() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell");
        s.set_attr("stream", "true");
        assert!(s.stream_wanted, "声明 stream=true 后意图位应置起");
        // 无 wgpu 呈现面时 attach 失败回落：stream_layer 保持 None。
        assert!(!s.is_stream_attached(), "无后端时应静默回落 CPU 通路");
    }

    /// `detach_stream` 幂等：未挂接时也是 no-op（不 panic、不置脏之外的副作用）。
    #[test]
    fn detach_stream_is_idempotent() {
        let mut s = Surface::new(0.0, 0.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell2");
        s.detach_stream();
        s.detach_stream();
        assert!(!s.is_stream_attached());
        assert!(!s.stream_wanted);
    }

    /// `set_frame_premultiplied` 在无流层挂接时应走 CPU 双缓冲：post 一次后
    /// `has_content() == true` 且 dirty 置起（旧行为完全保留，非回归）。
    #[test]
    fn set_frame_premultiplied_falls_back_to_cpu_when_no_stream() {
        let mut s = Surface::new(10.0, 20.0, 320.0, 180.0);
        s.set_dsl_id("probe_cell3");
        let px = Arc::new(vec![0u8; 16 * 9 * 4]);
        s.set_frame_premultiplied(px, 16, 9);
        assert!(s.has_content(), "CPU 通路下 set_frame 应产出前台缓冲");
        assert!(s.dirty, "post 后应标脏");
        assert!(!s.is_stream_attached());
    }

    /// `SurfaceFit::parse` 覆盖四种 CSS object-fit 关键字，大小写/空白容错。
    #[test]
    fn surface_fit_parse_covers_all_variants() {
        assert_eq!(SurfaceFit::parse("contain"), Some(SurfaceFit::Contain));
        assert_eq!(SurfaceFit::parse(" COVER "), Some(SurfaceFit::Cover));
        assert_eq!(SurfaceFit::parse("Fill"), Some(SurfaceFit::Fill));
        assert_eq!(SurfaceFit::parse("none"), Some(SurfaceFit::None));
        assert_eq!(SurfaceFit::parse("nonsense"), None);
    }

    /// `destroy` 后不应残留流层引用（避免纹理泄漏）；本用例在无后端下校验状态位。
    #[test]
    fn destroy_clears_stream_layer_reference() {
        let mut s = Surface::new(0.0, 0.0, 100.0, 100.0);
        s.set_dsl_id("probe_cell4");
        // 即便 attach 失败（stream_layer=None），destroy 也不应 panic。
        s.destroy();
        assert_eq!(s.state(), SurfaceState::Destroyed);
        assert!(!s.is_stream_attached());
    }

    /// `as_str` 与 `parse` 必须同表往返（`advice §6.3`）：登记给 GPU 流层的字符串一旦与后端
    /// 词表漂移，`set_fit` 会被静默忽略，表现为「DSL 写了 cover 却没生效」。
    #[test]
    fn surface_fit_as_str_round_trips_with_parse() {
        for f in [SurfaceFit::Contain, SurfaceFit::Cover, SurfaceFit::Fill, SurfaceFit::None] {
            assert_eq!(SurfaceFit::parse(f.as_str()), Some(f), "{f:?} 的 as_str / parse 表不一致");
        }
    }

    /// 未挂接流层时改 `fit` 只动字段：不得顺手挂接、不得 panic（后端缺席的机器上
    /// `set_attr("fit")` 是每帧都可能被绑定重放触达的常规路径）。
    #[test]
    fn fit_attr_without_stream_attached_only_updates_field() {
        let mut s = Surface::new(0.0, 0.0, 100.0, 50.0);
        s.set_dsl_id("probe_cell5");
        s.set_attr("fit", "cover");
        assert_eq!(s.fit, SurfaceFit::Cover, "合法值应落到字段");
        s.set_attr("fit", "scale-down");
        assert_eq!(s.fit, SurfaceFit::Cover, "非法值不得改动档位（保持上一有效值）");
        assert!(!s.is_stream_attached(), "改 fit 不该顺手挂接流层");
    }

    // ---- `below-ui`：视频画在 UI 之下 + UI 帧打洞（advice 10.3）----

    /// 只记 punch 与 shape 数的探针渲染器。
    struct PunchProbe {
        punches: Vec<(i32, i32, u32, u32)>,
        shapes: usize,
    }
    impl PunchProbe {
        fn new() -> Self { Self { punches: Vec::new(), shapes: 0 } }
    }
    impl Render for PunchProbe {
        fn draw_shape(&mut self, _shape: Shape) { self.shapes += 1; }
        fn draw_image(&mut self, _d: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _w: u32, _h: u32) {}
        fn set_scale_factor(&mut self, _sf: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _w: u32, _h: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
        fn render_to_buffer(&mut self, _b: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _w: u32, _h: u32) {}
        fn pop_clip(&mut self) {}
        fn punch_transparent(&mut self, x: i32, y: i32, w: u32, h: u32) { self.punches.push((x, y, w, h)); }
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 最小流层句柄：只为让 `is_stream_attached()` 为真，不碰 GPU。
    struct FakeLayer;
    impl StreamHandle for FakeLayer {
        fn push_frame(&self, _rgba: &[u8], _w: u32, _h: u32) -> bool { false }
        fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
        fn seq(&self) -> u64 { 0 }
    }

    fn attached_surface(below_ui: bool) -> Surface {
        let mut s = Surface::new(10.0, 20.0, 320.0, 180.0);
        s.set_dsl_id("probe_video");
        s.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        s.below_ui = below_ui;
        s.stream_layer = Some(Arc::new(FakeLayer) as Arc<dyn StreamHandle>);
        s
    }

    /// `below-ui: true` 且已挂流层 ⇒ 本件矩形必须打透明洞，且**不得**再铺背景/画前台缓冲
    /// （那会把洞填回去，视频又被盖住）。这条正是「挂接成功却整格黑」的回归点。
    #[test]
    fn below_ui_punches_hole_and_skips_background() {
        let s = attached_surface(true);
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert_eq!(probe.punches, vec![(10, 20, 320, 180)], "必须按本件矩形打一个洞");
        assert_eq!(probe.shapes, 0, "打洞态不得再铺背景/前台缓冲（会把洞填掉）");
    }

    /// 默认（above-ui）逐位保持原行为：不打洞、背景照画。新增分支不能改变老路径。
    #[test]
    fn above_ui_keeps_opaque_background_and_no_punch() {
        let s = attached_surface(false);
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert!(probe.punches.is_empty(), "above-ui 不得打洞");
        assert_eq!(probe.shapes, 1, "above-ui 应照旧铺一块背景");
    }

    /// 未挂流层时 `below-ui: true` 也不能打洞：洞背后没有视频，只会把父背景擦成透明（黑块）。
    /// DSL 先写属性、挂接后到的顺序必须安全。
    #[test]
    fn below_ui_without_stream_does_not_punch() {
        let mut s = attached_surface(true);
        s.stream_layer = None;
        let mut probe = PunchProbe::new();
        Widget::render(&s, &mut probe);
        assert!(probe.punches.is_empty(), "未挂流层不得打洞");
        assert_eq!(probe.shapes, 1, "未挂流层应照常画背景");
    }

    /// `advice §10.12` punch 回归钉（判据内核，脱离运行期 hub）：句柄残留但层已从呈现面摘走时，
    /// **绝不再打洞**——这正是「洞开着、底下没视频」永不自愈黑洞的自愈点。三档真值 + 缺档一并钉死。
    #[test]
    fn stale_stream_handle_must_not_punch() {
        assert!(Surface::should_punch(true, true, true), "正常挂流的 below_ui 曲面必须打洞");
        assert!(!Surface::should_punch(true, true, false), "层不在册时残留句柄不得打洞（§10.12 自愈）");
        assert!(!Surface::should_punch(true, false, true), "未挂流层不得打洞");
        assert!(!Surface::should_punch(false, true, true), "above-ui 不得打洞");
    }

    /// `advice §10.12` 两头清里的 **widget 半边**：`detach_stream` 必须清掉自持句柄，
    /// 让 `is_stream_attached()` 转假。无运行期 hub（headless）时 `peek_stream_surface()` 返 `None`，
    /// 内部跳过 `hub.drop_layer` 但仍清自身句柄、不得 panic——残留句柄正是黑洞根因。
    #[test]
    fn detach_stream_clears_widget_side_handle() {
        let mut s = attached_surface(true);
        assert!(s.is_stream_attached(), "前置：句柄已挂");
        s.detach_stream();
        assert!(!s.is_stream_attached(), "detach_stream 必须清掉 widget 侧残留句柄");
        assert!(!s.stream_wanted, "并撤掉挂接意图，避免 set_size 首帧自动重挂");
    }

    // ---- 运行期态搬运：全量重建后流层/双缓冲原地接续（视频不闪帧）----

    /// 记录 `set_rect`/`set_fit` 调用的流层句柄，用于验证回注后几何同步。
    struct RecordingLayer {
        rects: std::sync::Mutex<Vec<(f32, f32, f32, f32)>>,
        fits: std::sync::Mutex<Vec<String>>,
    }

    impl RecordingLayer {
        fn new() -> Self {
            Self { rects: std::sync::Mutex::new(Vec::new()), fits: std::sync::Mutex::new(Vec::new()) }
        }
    }

    impl StreamHandle for RecordingLayer {
        fn push_frame(&self, _rgba: &[u8], _w: u32, _h: u32) -> bool { false }
        fn set_rect(&self, x: f32, y: f32, w: f32, h: f32) {
            self.rects.lock().unwrap().push((x, y, w, h));
        }
        fn seq(&self) -> u64 { 0 }
        fn set_fit(&self, fit: &str) {
            self.fits.lock().unwrap().push(fit.to_string());
        }
    }

    /// 全量重建会造一个全新 `Surface` 实例：运行期态须把已挂流层、`below_ui`、
    /// `fit` 原样搬过去，回注后的首帧就要能打洞，而不是等下一拍业务侧重挂。
    #[test]
    fn runtime_state_restores_stream_layer_and_punch_after_rebuild() {
        let rec = Arc::new(RecordingLayer::new());
        let mut old = Surface::new(10.0, 20.0, 320.0, 180.0);
        old.set_dsl_id("rebuild_video");
        old.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        old.below_ui = true;
        old.fit = SurfaceFit::Cover;
        old.stream_layer = Some(rec.clone() as Arc<dyn StreamHandle>);
        old.stream_wanted = true;
        old.front_buffer.push(Shape::Image(ImageData::new_premultiplied(
            Arc::new(vec![0u8; 4]), 1, 1, 10.0, 20.0, 320.0, 180.0,
        )));

        let state = Widget::runtime_state_snapshot(&old, &[])
            .expect("挂流/自定义层序的曲面必须产出运行期态");

        // 模拟重建：新实例只有 DSL 的缺省值（未声明 stream/below-ui，fit 回默认）。
        let mut fresh = Surface::new(40.0, 50.0, 400.0, 200.0);
        fresh.set_dsl_id("rebuild_video");
        fresh.background_color = Some(ColorStyle::Color(Color::rgba(0, 0, 0, 255)));
        fresh.front_buffer.push(Shape::Image(ImageData::new_premultiplied(
            Arc::new(vec![0u8; 4]), 1, 1, 40.0, 50.0, 400.0, 200.0,
        )));
        Widget::restore_runtime_state(&mut fresh, state);

        assert!(fresh.is_stream_attached(), "重建后必须接续同一流层句柄");
        assert!(fresh.below_ui, "below_ui 属运行期声明（DSL 未写），重建后不得回退");
        assert_eq!(fresh.fit, SurfaceFit::Cover, "fit 运行期档位须保留");
        assert!(fresh.stream_wanted);
        assert!(fresh.has_content(), "CPU 前台缓冲应随运行期态搬运（原缓冲被替换为旧内容）");

        // 回注时已把新几何同步给流层（矩形 + fit），不另等业务 tick。
        let rects = rec.rects.lock().unwrap().clone();
        assert_eq!(rects.last().copied(), Some((40.0, 50.0, 400.0, 200.0)), "流层矩形须对齐新几何");
        let fits = rec.fits.lock().unwrap().clone();
        assert_eq!(fits.last().map(|s| s.as_str()), Some("cover"), "流层 fit 须对齐回注后的档位");

        // 首帧即可打洞（重建前的老毛病：不打洞 + 铺不透明背景 → 视频整格闪黑）。
        let mut probe = PunchProbe::new();
        Widget::render(&fresh, &mut probe);
        assert_eq!(probe.punches, vec![(40, 50, 400, 200)], "重建后首帧必须继续打洞");
        assert_eq!(probe.shapes, 0, "打洞态不得再画背景/前台缓冲");
    }

    /// CPU 通路（如共享屏）：前台帧与烘焙原点须跨重建存活，且平移按「新位置 − 旧原点」对齐。
    #[test]
    fn runtime_state_restores_cpu_front_buffer_and_origin() {
        let mut old = Surface::new(10.0, 20.0, 320.0, 180.0);
        old.set_dsl_id("rebuild_cpu");
        old.set_frame_premultiplied(Arc::new(vec![0u8; 4]), 1, 1);
        assert!(old.has_content(), "前置：CPU 通路已提交一帧");
        let state = Widget::runtime_state_snapshot(&old, &[])
            .expect("已有前台帧的曲面必须产出运行期态");

        let mut fresh = Surface::new(15.0, 20.0, 320.0, 180.0);
        fresh.set_dsl_id("rebuild_cpu");
        Widget::restore_runtime_state(&mut fresh, state);
        assert!(fresh.has_content(), "重建后前台缓冲不得清空（否则首帧空白）");
        assert_eq!(fresh.painted_x, 10.0, "烘焙原点按旧位置保留，render 才能平移对齐");
        assert_eq!(fresh.painted_y, 20.0);
        assert!(!fresh.is_stream_attached());
        let mut probe = PunchProbe::new();
        Widget::render(&fresh, &mut probe);
        assert_eq!(probe.shapes, 1, "前台帧应照常绘出");
        assert!(probe.punches.is_empty());
    }

    /// 全新默认曲面无运行期态可搬，返回 `None`（不给整树重建增加无谓的搬运）。
    #[test]
    fn runtime_state_is_none_for_pristine_surface() {
        let s = Surface::new(0.0, 0.0, 100.0, 50.0);
        assert!(Widget::runtime_state_snapshot(&s, &[]).is_none());
    }

    /// 绑定属性（`{{}}`）归模型所有：回注不得拿旧值盖掉绑定重放刚推下来的新值。
    #[test]
    fn runtime_state_skips_bound_fit_and_below_ui() {
        let mut old = Surface::new(0.0, 0.0, 100.0, 50.0);
        old.fit = SurfaceFit::Fill;
        old.below_ui = true;
        // 带一帧前台内容，确保快照不为空（否则运行期态与全新实例等价，本就返回 None）。
        old.set_frame_premultiplied(Arc::new(vec![0u8; 4]), 1, 1);
        let bound = vec!["fit".to_string(), "below-ui".to_string()];
        let state = Widget::runtime_state_snapshot(&old, &bound)
            .expect("有前台帧的曲面仍应出快照（仅不认领绑定字段）");

        let mut fresh = Surface::new(0.0, 0.0, 100.0, 50.0);
        fresh.fit = SurfaceFit::Cover;
        fresh.below_ui = false;
        Widget::restore_runtime_state(&mut fresh, state);
        assert_eq!(fresh.fit, SurfaceFit::Cover, "绑定字段保留重放后的新值");
        assert!(!fresh.below_ui, "绑定字段保留重放后的新值");
        assert!(fresh.has_content(), "非绑定字段照常搬运");
    }
}
