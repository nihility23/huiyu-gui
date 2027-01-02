#[cfg(test)]
mod measure_text_tests {
    use super::{measure_text, MeasureStyle};

    #[test]
    fn single_line_measures_natural_width_and_one_line_height() {
        let s = MeasureStyle { font_size: 16.0, ..Default::default() };
        // "abcd"：4 ASCII × 0.75em × 16 = 48 宽；单行高 = font_size（无 padding）
        let (w, h) = measure_text("abcd", &s, 0.0);
        assert!((w - 48.0).abs() < 0.5, "ASCII 宽应≈4*0.75*16=48，实得 {w}");
        assert!((h - 16.0).abs() < 0.5, "单行高应≈font_size=16，实得 {h}");
    }

    #[test]
    fn cjk_fullwidth_counts_one_em() {
        let s = MeasureStyle { font_size: 20.0, ..Default::default() };
        // "中文测试"：4 CJK × 1em × 20 = 80
        let (w, _h) = measure_text("中文测试", &s, 0.0);
        assert!((w - 80.0).abs() < 0.5, "CJK 宽应≈4*20=80，实得 {w}");
    }

    #[test]
    fn multiline_height_wraps_by_max_width() {
        let s = MeasureStyle { font_size: 10.0, multiline: true, line_height: 12.0, ..Default::default() };
        // 每 ASCII 字 0.75*10=7.5；12 字、max_width=48 → 每行 6 字 → 2 行 × 行高 12 = 24
        let (_w, h) = measure_text("aaaaaaaaaaaa", &s, 48.0);
        assert!((h - 24.0).abs() < 0.5, "2 行 × 行高 12 应=24，实得 {h}");
    }

    #[test]
    fn max_lines_caps_height() {
        let s = MeasureStyle { font_size: 10.0, multiline: true, line_height: 12.0, max_lines: 1, ..Default::default() };
        // 同上会折成 2 行，但 max_lines=1 截断 → 1 行高 = 12
        let (_w, h) = measure_text("aaaaaaaaaaaa", &s, 48.0);
        assert!((h - 12.0).abs() < 0.5, "max_lines=1 应截到 1 行高=12，实得 {h}");
    }
}
#[cfg(test)]
mod i18n_facade_tests {
    use super::{set_locale, tr, tr_fmt};
    use crate::component::widget::label::Label;
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use crate::ui::widget_factory::WidgetFactory;
    use crate::ui::ViewId;
    use async_trait::async_trait;
    use huiyu_gui_common::i18n;
    use std::collections::HashMap;

    /// 本模块两用例都改**进程级全局 i18n 表**（`clear_catalogs`/`set_locale`/`register_catalog`），
    /// lib 测试默认并行 ⇒ 一例清表会让另一例正在读的 catalog 落空 ⇒ 用静态锁串行化（`into_inner` 容忍 panic 毒化）。
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 探针视图：一个带 `id: "theLabel"` 的 Label，其 `text` 绑定 `{{tr("确定")}}`（无字段依赖）。
    struct I18nProbeView {
        ui_name: String,
    }

    #[async_trait]
    impl CallbackHandler for I18nProbeView {}

    #[async_trait]
    impl View for I18nProbeView {
        fn get_ui_content(&self) -> &str {
            r#"Label { id: "theLabel" text: {{tr("确定")}} width: 100px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
    }

    /// 读回当前 Label 控件的 `text`（按 DSL id 寻址，不重建、不重新取视图）。
    fn label_text(view_id: ViewId) -> Option<String> {
        let reg = WidgetFactory::get_widget_registry_sync(view_id)?;
        let reg = reg.lock().unwrap();
        let (_id, ptr) = reg.resolve_dsl_id("theLabel")?;
        let w = ptr.lock().ok()?;
        w.as_any().downcast_ref::<Label>().map(|l| l.text.clone())
    }

    #[test]
    fn tr_and_tr_fmt_facades_hit_and_fall_back() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        i18n::clear_catalogs();
        i18n::set_locale("en");
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        m.insert("你好 {0}".to_string(), "Hello {0}".to_string());
        i18n::register_catalog("en", m);
        assert_eq!(tr("确定"), "OK");
        assert_eq!(tr("取消"), "取消");
        assert_eq!(tr_fmt("你好 {0}", &["Ann"]), "Hello Ann");
        i18n::clear_catalogs();
        i18n::set_locale("");
    }

    // 测试串行锁：故意跨 await 持有以隔离进程级 i18n 全局状态，所有用例按同一顺序获取，不构成死锁
    #[allow(clippy::await_holding_lock)]
    #[tokio::test]
    async fn set_locale_replays_tr_bindings_across_views_without_rebuild() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        i18n::clear_catalogs();
        i18n::set_locale("zh");
        i18n::set_fallback("");
        let mut m = HashMap::new();
        m.insert("确定".to_string(), "OK".to_string());
        i18n::register_catalog("en", m);

        let view = Box::new(I18nProbeView { ui_name: "ui/__test_i18n_probe".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;

        // 初始 locale=zh（无 zh catalog）⇒ tr 回退源串
        assert_eq!(label_text(view_id).as_deref(), Some("确定"), "切换前应显示源串");

        // 切到 en ⇒ 全视图重放应即时把组件文本刷成 OK（不重建视图）
        set_locale("en").await;
        assert_eq!(
            label_text(view_id).as_deref(),
            Some("OK"),
            "切语言后应即时刷新为译文（不重建视图）"
        );

        // 切回 zh ⇒ 回退源串
        set_locale("zh").await;
        assert_eq!(label_text(view_id).as_deref(), Some("确定"), "切回应回退源串");

        WidgetFactory::unregister_view(view_id).await;
        i18n::clear_catalogs();
        i18n::set_locale("");
    }
}
#[cfg(test)]
mod settings_facade_tests {
    use super::{settings_get, settings_keys, settings_persistent, settings_remove, settings_set};
    use huiyu_gui_common::Value;

    /// 门面纯转发契约：`set`/`get`/`remove`/`keys` 走 common 全局表、get 内存保真；持久性谓词与
    /// common 同值。原子写 / 节流 / typed round-trip 已在 common `settings` 侧直测覆盖，此处不重复
    /// （故意不调 `settings_flush`——未定路径时它会安全 no-op，但调了会依赖执行顺序，故略去）。
    #[test]
    fn settings_facade_forwards_to_common_store() {
        // 起始复位：清掉可能残留的本用例 key，令断言与执行序无关。
        for k in ["__facade_a", "__facade_b"] {
            settings_remove(k);
        }

        settings_set("__facade_a", Value::I64(42));
        settings_set("__facade_b", Value::String("你好".into()));

        assert_eq!(settings_get("__facade_a"), Some(Value::I64(42)), "get 应内存保真转发");
        assert_eq!(settings_get("__facade_b"), Some(Value::String("你好".into())));
        assert_eq!(settings_get("__facade_absent"), None, "不存在的键返回 None");

        let keys = settings_keys();
        assert!(keys.contains(&"__facade_a".to_string()), "keys 应含已设键");
        assert!(keys.contains(&"__facade_b".to_string()));

        // 持久性谓词与 common 侧常量同值（桌面 true / Web·Android·iOS false）。
        assert_eq!(settings_persistent(), huiyu_gui_common::settings::backend_is_file());

        assert_eq!(settings_remove("__facade_a"), Some(Value::I64(42)), "remove 回被删值");
        assert_eq!(settings_get("__facade_a"), None);
        assert_eq!(settings_remove("__facade_a"), None, "重复删返回 None");
        assert_eq!(settings_remove("__facade_b"), Some(Value::String("你好".into())));
    }
}
/// 跨视图读写模型门面 + 显式催刷 `on_update`。
#[cfg(test)]
mod view_access_facade_tests {
    use super::{request_view_update, with_view, with_view_mut, ViewAccessError};
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use crate::ui::widget_factory::WidgetFactory;
    use async_trait::async_trait;
    use std::any::Any;

    /// 手写 `impl View` 的替身：两个新口子都带缺省实现，存量手写视图（设计器 `ContentView`、
    /// 各测试替身）必须**一行不改照样编译**，并如实报「不认识自己」。
    struct BareView {
        ui_name: String,
    }

    #[async_trait]
    impl CallbackHandler for BareView {}

    #[async_trait]
    impl View for BareView {
        fn get_ui_content(&self) -> &str {
            r#"Label { text: "裸视图" width: 80px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
    }

    /// `#[view_impl]` 宏代生后的等价形态（宏产物真身由 `huiyu-gui-example` 的用例覆盖，
    /// 那里才是真的跑宏）。`rows` 是原始需求点名的场景：`Vec<T>` 集合字段，标量口到不了。
    struct TypedView {
        ui_name: String,
        rows: Vec<String>,
        page: usize,
    }

    #[async_trait]
    impl CallbackHandler for TypedView {}

    #[async_trait]
    impl View for TypedView {
        fn get_ui_content(&self) -> &str {
            r#"Label { text: "带类型识别" width: 80px height: 24px }"#
        }
        fn get_ui_name(&self) -> &str {
            &self.ui_name
        }
        fn as_any(&self) -> Option<&dyn Any> {
            Some(self)
        }
        fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
            Some(self)
        }
    }

    fn typed_view() -> TypedView {
        TypedView {
            ui_name: "ui/__test_view_access_typed".to_string(),
            rows: vec!["未诊断".to_string()],
            page: 3,
        }
    }

    /// 缺省实现的两条硬结论：trait 对象层报 `None`；门面把它翻成**可诊断**的第三种原因，
    /// 不与「类型认错」混成一个 `None`（ 抱怨的正是静默失效）。
    #[tokio::test]
    async fn hand_written_view_declines_type_identity_without_breaking() {
        let view = Box::new(BareView { ui_name: "ui/__test_view_access_bare".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;

        let view_ref = WidgetFactory::get_view_ref(view_id).expect("注册后应拿得到 ViewRef");
        {
            let mut guard = view_ref.lock().await;
            assert!(guard.as_any().is_none(), "未覆写 as_any 的手写视图应为 None");
            assert!(guard.as_any_mut().is_none(), "as_any_mut 同理，不得被悄悄当成可写");
        }

        assert_eq!(
            with_view_mut::<TypedView, _, usize>(view_id, |_| 0).await.unwrap_err(),
            ViewAccessError::NoTypeIdentity,
            "视图没提供类型识别口要说清楚，不能与认错类型混为一谈"
        );

        WidgetFactory::unregister_view(view_id).await;
    }

    /// 本批要交付的那件事：**跨视图把一行集合数据改掉**（且不动页码）。
    /// 旧框架做不到——`set_field(&str, &str)` 只吃标量，业务只能自己「入队 + 顶门 + 催脏」。
    #[tokio::test]
    async fn cross_view_write_reaches_the_collection_field() {
        let view_id = WidgetFactory::register_view_from_box(Box::new(typed_view())).await;
        assert_eq!(
            with_view::<TypedView, _, String>(view_id, |v| v.rows.join("|")).await.unwrap(),
            "未诊断"
        );

        let page_before = with_view_mut::<TypedView, _, usize>(view_id, |v| {
            v.rows[0] = "已诊断".to_string();
            v.rows.push("新增一行".to_string());
            v.page
        })
        .await
        .expect("带类型识别的视图应可被 downcast 并写入");

        assert_eq!(page_before, 3, "闭包返回值须原样交出（调用方据此判断命中与否）");
        let after = with_view::<TypedView, _, (String, usize)>(view_id, |v| (v.rows.join("|"), v.page))
            .await
            .unwrap();
        assert_eq!(after.0, "已诊断|新增一行", "集合字段的改动必须真的落进对端模型");
        assert_eq!(after.1, 3, "没碰的字段一格都不该动（原始要求：不能把用户弹回第 1 页）");

        WidgetFactory::unregister_view(view_id).await;
    }

    /// 三种失败因由可区分，且注销后回到「未注册」而非残留命中。
    #[tokio::test]
    async fn view_access_errors_are_distinguishable() {
        assert_eq!(
            with_view::<TypedView, _, ()>(u64::MAX, |_| ()).await.unwrap_err(),
            ViewAccessError::NotRegistered,
            "压根没这个视图 ⇒ 未注册"
        );

        let view_id = WidgetFactory::register_view_from_box(Box::new(typed_view())).await;
        assert_eq!(
            with_view::<BareView, _, ()>(view_id, |_| ()).await.unwrap_err(),
            ViewAccessError::TypeMismatch,
            "id 指的是另一页 ⇒ 类型认错，得与「已销毁」区分开"
        );

        WidgetFactory::unregister_view(view_id).await;
        assert_eq!(
            with_view::<TypedView, _, ()>(view_id, |_| ()).await.unwrap_err(),
            ViewAccessError::NotRegistered,
            "视图已销毁 ⇒ 缓存的 id 不得再命中任何东西"
        );
    }

    /// `request_view_update` 的离线可验证半边：把「先顶门、后投递」这条未成文时序收进框架。
    /// 无头环境没有 UI 消息循环，故只钉「不 panic + 报注册状态 + 门确实被顶开」三条。
    #[tokio::test]
    async fn request_view_update_nudges_the_gate_and_is_headless_safe() {
        // 未注册（含「应用尚未启动」的 headless 单测进程）⇒ false 且绝不 panic
        assert!(!request_view_update(u64::MAX), "视图不在册要如实报 false");

        let view = Box::new(BareView { ui_name: "ui/__test_view_update_probe".to_string() });
        let view_id = WidgetFactory::register_view_from_box(view).await;
        assert!(request_view_update(view_id), "在册视图应报 true");

        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        assert!(
            reg.lock().unwrap().needs_full_render(),
            "早退门的 `needs_full_render` 必须被顶开——否则脏渲染会在收尾（即 `on_update`）之前就 return"
        );

        WidgetFactory::unregister_view(view_id).await;
    }
}
