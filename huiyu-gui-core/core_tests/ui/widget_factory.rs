/// 常驻门禁测试**共用**的视图 id 分配器。
///
/// 存在的理由（排查 `min_replay_equals_full_replay_over_random_sequence` 偶发红时定位）：
/// 各测试模子原先各自写死基址（900_000 / 940_000 / 970_000…），而 [`ViewRegistry::register`] 是
/// **按 id 覆盖**、`unregister` 是**按 id 删除**——两个模子一旦撞到同一段，并行跑时后者会顶掉前者
/// 的 `ViewInfo`，前者的 `Drop` 还会把后者的视图删掉。表现即「单跑必绿、全量偶发在第 N 步终值
/// 分叉」（本视图的下发全落进别人的注册表，自己那份从此冻结）。基址递增分配才与线程调度无关。
#[cfg(test)]
static NEXT_TEST_VIEW_ID: AtomicU64 = AtomicU64::new(900_000);
/// 取一个全局唯一（进程内单调递增）的测试视图 id。
#[cfg(test)]
fn next_test_view_id() -> ViewId {
    NEXT_TEST_VIEW_ID.fetch_add(1, Ordering::Relaxed)
}
/// 全局注册表被整体深拷贝的次数，仅测试构建下存在。
///
/// 存在理由：改造前每个事件派发前都要经 `get_view_registry()` 整表克隆一次，成本随全 app
/// 组件数增长，且落在 `perf|callback` 计时窗**之外**（量不到）。改造后派发只做短读锁快照，
/// 正常情况下没有任何整表克隆者；本计数器即该结论的可执行守卫
/// （见 `callback_dispatch_tests`）。
#[cfg(test)]
pub(crate) static VIEW_REGISTRY_CLONES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
///  工厂侧**容器内层能力位登记**单测。
///
/// 容器（ScrollView/Tab/Dialog/…）的子件由宿主内部创建并持有、不走 `build_widgets_recursive`，
/// 历史上其声明的 `draggable`/`drop-target` 字面量被静默丢弃——示例页内容整段注入
/// `content_slot` ScrollView，故其中声明的拖拽演示既起不了拖也收不到落。
/// [`WidgetFactory::register_dnd_caps_tree`] 沿**组件树**补登这些能力位，配合
/// [`WidgetRegistry::get_any`] 的按 id 下钻寻址，内层声明即与顶层组件同等生效。
#[cfg(test)]
mod dnd_caps_tree_tests {
    use super::*;
    use crate::component::widget::list::List;
    use crate::component::widget::scrollview::ScrollView;
    use crate::component::widget::widget_trait::Widget;

    /// 组件树 `ScrollView(id=1) > List(id=2, draggable: true)` 及其已建好的注册表。
    ///
    /// 宿主放在原点 (0,0)，内层 List 走叶子分支 → 内容坐标与窗口坐标重合，便于用行中心
    /// 坐标直接断言命中（行高在子件建出后补写，等价 DSL 的行几何）。
    fn registry(inner_draggable: bool) -> WidgetRegistry {
        let mut list = Component::new("List".to_string());
        list.id = 2;
        if inner_draggable {
            list.attributes
                .insert("draggable".to_string(), AttrValue::Bool(true));
        }
        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 1;
        sv.children.push(list.clone());

        let mut scroll = ScrollView::new(0.0, 0.0, 200.0, 300.0);
        scroll.set_content_template(Some(list));
        let mut reg = WidgetRegistry::new();
        reg.insert(1, Arc::new(Mutex::new(Box::new(scroll) as Box<dyn Widget>)));
        // 工厂登记：与 build_widgets_recursive 各容器分支里的同一步调用
        WidgetFactory::register_dnd_caps_tree(&[sv], &mut reg);

        let Some((ptr, _)) = reg.get_any(2) else {
            // 未声明能力位时不预先下钻，取到也要能建出子件（仅用于补行几何）
            return reg;
        };
        {
            let mut w = ptr.lock().unwrap();
            if let Some(inner) = w.as_any_mut().downcast_mut::<List>() {
                inner.set_data(vec!["A".to_string(), "B".to_string(), "C".to_string()]);
                inner.item_height = 25.0;
            }
        }
        reg
    }

    /// 内层声明的 `draggable` 应把**内层 id** 登记为可拖拽源（按下即起拖，源不是宿主 id）。
    #[test]
    fn inner_draggable_in_scrollview_becomes_drag_source() {
        let mut reg = registry(true);
        // 行 1 中心 y = 0 + 1.5*25 = 37.5
        reg.drag_begin_at(50.0, 37.5);
        assert_eq!(reg.drag_source(), Some(2), "内层声明的 draggable 应登记为可拖拽源");
    }

    /// 未声明任何拖拽属性的内层子件不得被登记（零回归：按下不进入拖拽）。
    #[test]
    fn inner_without_caps_is_not_a_drag_source() {
        let mut reg = registry(false);
        reg.drag_begin_at(50.0, 37.5);
        assert_eq!(reg.drag_source(), None, "未声明 draggable 不应起拖");
    }

    ///  静态双路径（ReadMe §11.3）：`.ui` 里写字面量 `layer-dock: "ui/rail"` 时，
    /// 工厂登记（[`WidgetFactory::apply_dnd_caps`]，与主递归/内层树共用）即把该组件当常驻层把手：
    /// 拖它越过阈值后排出 [`LayerDragRequest`](Move)，交给 app 落地即换边停靠。
    /// （`{{}}` 运行期形式走 `WidgetRegistry::set_widget_attr` 拦截，已在 dnd_bus_tests 覆盖。）
    #[test]
    fn static_layer_dock_attr_registers_handle_and_moves_dock() {
        use crate::component::widget::label::Label;
        use crate::ui::persistent_layer::{self as pl, Dock, LayerAnchor, LayerHandleMode};

        let name = "ui/c3-static-handle";
        pl::set_anchor(name, LayerAnchor::edge(Dock::Left(48.0)));

        let mut handle = Component::new("Label".to_string());
        handle.id = 7;
        handle
            .attributes
            .insert("layer-dock".to_string(), AttrValue::String(name.to_string()));

        let mut reg = WidgetRegistry::new();
        let mut boxed: Box<dyn Widget> = Box::new(Label::new(0.0, 0.0, ""));
        boxed.set_size(48.0, 16.0); // rail 条带顶部的把手矩形
        reg.insert(7, Arc::new(Mutex::new(boxed)));
        WidgetFactory::register_dnd_caps_tree(&[handle], &mut reg);

        reg.drag_begin_at(10.0, 8.0);
        reg.drag_move_events(700.0, 300.0); // 越阈值移到窗口右侧
        reg.drag_release_events(700.0, 300.0);

        let req = reg.take_dnd_layer().expect("静态 layer-dock 把手应排出改锚请求");
        assert_eq!(req.ui_name, name);
        assert_eq!(req.mode, LayerHandleMode::Move);
        assert!(pl::apply_layer_drag(&req, 800.0, 600.0), "释放点就近右边 → 应发生变化");
        assert_eq!(pl::anchor_of(name), Some(LayerAnchor::edge(Dock::Right(48.0))));
    }
}
/// F5 运行期「内容视图」门面（零回归增量）：`register_content_view` 写入侧表后，
/// [`WidgetFactory::create_view`] 在编译期工厂未命中时回查该表构造 [`ContentView`]，
/// [`WidgetFactory::check_ui_is_window_root`] 据此判定 `Window` 根（驱动 `navigate_to_view` 开新窗）。
#[cfg(test)]
mod content_view_tests {
    use super::*;

    #[test]
    fn create_view_falls_back_to_registered_content_view() {
        let name = "ui/__test_content_view_fallback";
        let content = "VLayout {\n    Label { text: \"hi\" }\n}\n";
        WidgetFactory::register_content_view(name, content);
        let view = WidgetFactory::create_view(name).expect("内容视图应可据注册内容创建");
        assert_eq!(view.get_ui_content(), content);
        assert_eq!(view.get_ui_name(), name);
        // 非 `Window` 根 → 判定为假（应原地替换而非开新窗）。
        assert!(!WidgetFactory::check_ui_is_window_root(name));
    }

    #[test]
    fn content_view_window_root_is_detected() {
        let name = "ui/__test_content_view_window_root";
        let content = "Window {\n    title: \"预览\"\n    width: 400px\n    height: 300px\n\n    Label { text: \"x\" }\n}\n";
        WidgetFactory::register_content_view(name, content);
        assert!(WidgetFactory::check_ui_is_window_root(name), "Window 根内容视图应被识别为顶层窗口");
    }

    #[test]
    fn unregistered_content_view_returns_none() {
        assert!(WidgetFactory::create_view("ui/__test_content_view_absent").is_none());
    }
}
/// 导航目标名在两张登记表里都查不到时**必须点名**，
/// 而不是让「漏登记」与「用户根本没点」在现象与日志上完全同形（业务侧那个哑点击）。
///
/// 本批只加前置判定 + 去重告警、未改任何返回值与控制流，故下面断言的是「行为不变」。
#[cfg(test)]
mod unregistered_view_nav_tests {
    use super::*;

    /// 不存在的视图 id（同 `update_region_parse_guard_tests`，真实分配值自增且远小于此）。
    const NO_VIEW: ViewId = u64::MAX;

    /// 判定顺序与 [`WidgetFactory::create_view`] 逐字一致：工厂表 ∪ 运行期内容视图表。
    /// 「查得到却建不出」的错口会让告警把合法导航也判成漏登记，故两条结论必须同起同落。
    #[test]
    fn is_view_registered_agrees_with_create_view() {
        let name = "ui/__test_unregistered_view_probe";
        assert!(!WidgetFactory::is_view_registered(name), "未登记的视图名应判假");
        assert!(WidgetFactory::create_view(name).is_none(), "判假与建不出必须同结论");

        WidgetFactory::register_content_view(name, "VLayout {\n    Label { text: \"x\" }\n}\n");
        assert!(WidgetFactory::is_view_registered(name), "运行期内容视图登记后应判真");
        assert!(WidgetFactory::create_view(name).is_some(), "判真与建得出必须同结论");

        // 空串同样是查无此名（历史哑点击里有一类是 `ui_name` 传成空串）
        assert!(!WidgetFactory::is_view_registered(""));
    }

    /// 未登记名导航返回 `None`（与改造前逐位一致），且不会走到建件 / 注册 / 注销旧视图任何一步。
    #[tokio::test]
    async fn navigate_to_unregistered_view_returns_none() {
        assert_eq!(
            WidgetFactory::navigate_to_view(NO_VIEW, "ui/__test_never_registered", false).await,
            None,
            "原地导航分支：未登记目标应按「什么都不做」返回 None"
        );
        assert_eq!(
            WidgetFactory::navigate_to_view(NO_VIEW, "ui/__test_never_registered", true).await,
            None,
            "新窗分支：同样在前置判定处早退"
        );
    }

    /// `open_modal_view` 入口对未登记目标同步早退——既不在 `PENDING` 里
    /// 留下永不兑现的悬挂模态意图（那会把父窗永久挡死），也不建立任何归属。
    ///
    /// 走无 `&self` 的 [`Application::open_modal_view_from_impl`]：方法体不碰实例字段，故无需
    /// `Application::new()`；无头下 `get_ui_sender()` 自然返 `None`，可单独验证守卫本身。
    #[test]
    fn open_modal_view_unregistered_does_not_dangle_pending() {
        crate::window::modal::clear();
        let name = "ui/__test_open_modal_never_registered";
        assert!(!WidgetFactory::is_view_registered(name), "先钉住目标确实未登记");

        crate::app::app::Application::open_modal_view_from_impl(name, 999, 8888);

        assert!(
            !crate::window::modal::has_pending(name),
            "未登记目标应在入口同步早退，不得在 PENDING 里留下悬挂意图（父窗永远被挡的根因）"
        );
        assert_eq!(crate::window::modal::active_count(), 0, "未登记目标不得建立任何归属");
        crate::window::modal::clear();
    }
}
/// `callback_route` 的解析优先级——行模板子件 handler 压过
/// `(widget_id,event_type)` 路由表，路由表又压过 `event.value` 兜底。子件点击时行事件不设
/// `child_handler`（仍命中行级 handler）、子件事件设（命中子件 handler）⇒ 两个都跑（冒泡）。
///
/// `callback_route` 需真实 `VIEW_REGISTRY`/`ViewRef`（无头构造不出），故只测抽出的纯函数
/// [`WidgetFactory::resolve_handler_name`]——它是 `callback_route` 唯一的决策出口，钉住即钉住路由本身。
#[cfg(test)]
mod callback_route_child_tests {
    use super::*;

    /// ① 子件 handler 有值 ⇒ 用它，压过路由表与 value。
    #[test]
    fn child_handler_beats_routing_table_and_value() {
        let got = WidgetFactory::resolve_handler_name(
            Some("edit_row".to_string()),
            Some("tree_row_click".to_string()),
            Some("some_value".to_string()),
        );
        assert_eq!(got.as_deref(), Some("edit_row"), "子件 handler 必须压过行级路由");
    }

    /// ② 子件 handler 为空 ⇒ 用路由表（行事件走这一档，命中行级 @click）。
    #[test]
    fn falls_back_to_routing_table_when_no_child_handler() {
        let got = WidgetFactory::resolve_handler_name(
            None,
            Some("tree_row_click".to_string()),
            Some("some_value".to_string()),
        );
        assert_eq!(got.as_deref(), Some("tree_row_click"));
    }

    /// ③ 子件 handler 与路由表皆无 ⇒ 回落 value（List/Dialog 子件旧口径，零回归）。
    #[test]
    fn falls_back_to_value_when_no_child_and_no_route() {
        let got = WidgetFactory::resolve_handler_name(None, None, Some("legacy_value".to_string()));
        assert_eq!(got.as_deref(), Some("legacy_value"));
    }

    /// 三者皆无 ⇒ None（该件未注册此事件回调，调用方据此继续冒泡）。
    #[test]
    fn none_when_all_absent() {
        assert_eq!(WidgetFactory::resolve_handler_name(None, None, None), None);
    }

    /// value 兜底白名单：只有 Click 的 value 才是 handler 名。
    #[test]
    fn value_handler_only_for_click() {
        assert!(WidgetFactory::value_is_handler_name(EventType::Click));
        // 键盘三兄弟的 value 是按键名 / 全文，绝不能当 handler 名。
        assert!(!WidgetFactory::value_is_handler_name(EventType::KeyDown));
        assert!(!WidgetFactory::value_is_handler_name(EventType::KeyUp));
        assert!(!WidgetFactory::value_is_handler_name(EventType::Input));
        // 全局快捷键走 (合成 id, GlobalKeyDown) 路由表直查，不经 value 兜底。
        assert!(!WidgetFactory::value_is_handler_name(EventType::GlobalKeyDown));
        assert!(!WidgetFactory::value_is_handler_name(EventType::GlobalKeyUp));
    }
}
/// 绑定文本接入布局绑定通道的 predicate 门禁（无头）。
///
/// 不跑 `build_widgets_recursive`（需要真实 registry），断纯函数对候选集合的归类；
/// 与 locate 侧 `substitute_text_bakes_string_and_measures` 金标成对——上一段钉「进通道」，
/// 下一段钉「进通道后烘成 String 就能量宽」（两者合起来 = 完整链路）。
#[cfg(test)]
mod wrap_bound_text_candidate_tests {
    use super::*;

    fn comp(tag: &str, width: Option<AttrValue>, text: Option<AttrValue>) -> Component {
        let mut c = Component::new(tag.to_string());
        if let Some(w) = width {
            c.attributes.insert("width".to_string(), w);
        }
        if let Some(t) = text {
            c.attributes.insert("text".to_string(), t);
        }
        c
    }

    /// Label × wrap_content × Interpolation ⇒ 候选。
    #[test]
    fn label_wrap_interp_is_candidate() {
        let c = comp("Label", Some(AttrValue::WrapContent), Some(AttrValue::Interpolation("name".into())));
        assert!(WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// Button × wrap_content × Expression ⇒ 候选。
    #[test]
    fn button_wrap_expression_is_candidate() {
        let c = comp("Button", Some(AttrValue::WrapContent), Some(AttrValue::Expression("a + b".into())));
        assert!(WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// Label × wrap_content × Template ⇒ 候选。
    #[test]
    fn label_wrap_template_is_candidate() {
        let c = comp("Label", Some(AttrValue::WrapContent), Some(AttrValue::Template("hello {{name}}".into())));
        assert!(WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 字面文本不属于候选（不需要通道）。 
    #[test]
    fn literal_text_is_not_candidate() {
        let c = comp("Label", Some(AttrValue::WrapContent), Some(AttrValue::String("张三".into())));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 定宽 ⇒ 不属于候选（不依赖内容测量）。
    #[test]
    fn fixed_width_is_not_candidate() {
        let c = comp(
            "Label",
            Some(AttrValue::Number(120.0, Some("px".into()))),
            Some(AttrValue::Interpolation("name".into())),
        );
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 多行 Label × `height: wrap_content` × 绑定文本 ⇒ 候选（量高那条轴）。
    ///
    /// 这是本通道立项时漏掉的半条：locate 只在 `text` 为字面量时才按可用宽折行算行数，
    /// 绑定形态恒按单行计高 ⇒ 页面级长正文被裁成一行。学生端 34 处绑定多行 Label 全踩此形。
    #[test]
    fn label_wrap_height_multiline_bound_is_candidate() {
        let mut c = Component::new("Label".to_string());
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        c.attributes.insert("text".to_string(), AttrValue::Interpolation("essay_text".into()));
        assert!(WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 定高（`height: 36px`）的多行 Label 不属于候选：盒高已声明，不依赖内容测量。
    /// Repeater 卡片正文即此形态（`{{text_h}}` 一类由宿主算好显式贴高）。
    #[test]
    fn label_fixed_height_multiline_is_not_candidate() {
        let mut c = Component::new("Label".to_string());
        c.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".into())));
        c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        c.attributes.insert("text".to_string(), AttrValue::Interpolation("essay_text".into()));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// `wrap_content` 高但未声明 `multiline` ⇒ 不属于候选：单行高恒等于 `font_size`，
    /// 与文本内容无关，接进通道只会白重排。
    #[test]
    fn label_wrap_height_without_multiline_is_not_candidate() {
        let mut c = Component::new("Label".to_string());
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        c.attributes.insert("text".to_string(), AttrValue::Interpolation("essay_text".into()));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// Button 无多行渲染（只有 `elide`）⇒ `height: wrap_content` 那条轴不得把 Button 收进来，
    /// 否则只会为量不到的轴白付一次整树重建。
    #[test]
    fn button_wrap_height_is_not_candidate() {
        let mut c = Component::new("Button".to_string());
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        c.attributes.insert("text".to_string(), AttrValue::Interpolation("label".into()));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 字面文本的多行 Label 仍不属于候选：建件时文本已烘进属性、locate 已能按宽折行。
    #[test]
    fn label_wrap_height_literal_text_is_not_candidate() {
        let mut c = Component::new("Label".to_string());
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        c.attributes.insert("text".to_string(), AttrValue::String("固定说明".into()));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c));
    }

    /// 非 Label/Button ⇒ 不属于候选（locate 侧不走真测，接入无意义）。
    #[test]
    fn non_label_button_tags_are_not_candidates() {
        for tag in ["Input", "Select", "Tab", "Text", "Switch"] {
            let c = comp(tag, Some(AttrValue::WrapContent), Some(AttrValue::Interpolation("x".into())));
            assert!(!WidgetFactory::is_wrap_bound_text_candidate("text", &c), "{tag} 不应进候选集合");
        }
    }

    /// 非 `text` 属性 ⇒ 不属于候选（`title` 目前不进本通道，与 locate 测量臂口径一致）。
    #[test]
    fn non_text_attr_is_not_candidate() {
        let c = comp("Label", Some(AttrValue::WrapContent), Some(AttrValue::Interpolation("x".into())));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("title", &c));
        assert!(!WidgetFactory::is_wrap_bound_text_candidate("placeholder", &c));
    }

    /// `parse_layout_value` 对 `text`/`title` 强制回 `AttrValue::String`：数字串/布尔串也不得
    /// 落到 Number/Bool（否则 locate 测宽臂不认，重新落回兜底）。
    #[test]
    fn parse_layout_value_text_stays_string() {
        let got = WidgetFactory::parse_layout_value("text", "123");
        assert!(matches!(got, AttrValue::String(ref s) if s == "123"), "text=\"123\" 应烘成 String，实得 {got:?}");

        let got2 = WidgetFactory::parse_layout_value("title", "true");
        assert!(matches!(got2, AttrValue::String(ref s) if s == "true"), "title=\"true\" 应烘成 String，实得 {got2:?}");

        // 非文本轴仍走旧分支（零回归）：
        let w = WidgetFactory::parse_layout_value("width", "120");
        assert!(matches!(w, AttrValue::Number(n, _) if (n - 120.0).abs() < 1e-6));
    }

    fn resolved_map(id: u64, name: &str, value: &str) -> HashMap<u64, Vec<(String, String)>> {
        let mut m = HashMap::new();
        m.insert(id, vec![(name.to_string(), value.to_string())]);
        m
    }

    fn wrap_label(id: u64, text: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("width".to_string(), AttrValue::WrapContent);
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c
    }

    /// 布局重放几何签名：估算宽相同的不同文案（`心跳 #1` / `心跳 #2`）归一为同一签名，
    /// 不触发整树重建；估算宽变化（位数增一）则签名不同，照常重建。
    #[test]
    fn layout_replay_signature_normalizes_same_width_wrap_text() {
        let comps = vec![wrap_label(7, "心跳 #0")];
        let a = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "心跳 #1"), &comps);
        let b = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "心跳 #2"), &comps);
        assert_eq!(a, b, "等估算宽文本应归一成同一几何签名");
        assert!(a[&7][0].1.starts_with("#tw:"), "wrap 文本应替换成宽度签名，实得 {:?}", a[&7][0].1);

        let c = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "心跳 #100"), &comps);
        assert_ne!(a, c, "估算宽变化必须改变签名以触发重排");
    }

    /// 布局属性（hidden/opacity/...）不入归一化：值变化仍改变签名。
    #[test]
    fn layout_replay_signature_keeps_layout_attrs_raw() {
        let comps = vec![wrap_label(7, "x")];
        let a = WidgetFactory::layout_replay_signature(&resolved_map(7, "hidden", "false"), &comps);
        let b = WidgetFactory::layout_replay_signature(&resolved_map(7, "hidden", "true"), &comps);
        assert_ne!(a, b);
        assert_eq!(a[&7][0].1, "false");
    }

    /// 多行 + `height: wrap_content` 的 Label 高度随断行变化：保持原文比较（不归一化）。
    #[test]
    fn layout_replay_signature_keeps_multiline_wrap_height_text_raw() {
        let mut c = Component::new("Label".to_string());
        c.id = 7;
        c.attributes.insert("width".to_string(), AttrValue::MatchParent);
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        c.attributes.insert("multiline".to_string(), AttrValue::Bool(true));
        c.attributes.insert("text".to_string(), AttrValue::String("旧".to_string()));
        let comps = vec![c];
        let a = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "ab\ncd"), &comps);
        let b = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "abc\nd"), &comps);
        assert_ne!(a, b, "多行量高文本不得归一化为宽度签名");
    }

    /// Button 的 wrap 文本同样归一化，且其宽度口径含 +20px 余量（与 locate 同源）。
    #[test]
    fn layout_replay_signature_button_uses_estimate_width() {
        let mut c = Component::new("Button".to_string());
        c.id = 7;
        c.attributes.insert("width".to_string(), AttrValue::WrapContent);
        c.attributes.insert("text".to_string(), AttrValue::String("旧".to_string()));
        let comps = vec![c];
        let a = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "ab"), &comps);
        let b = WidgetFactory::layout_replay_signature(&resolved_map(7, "text", "cd"), &comps);
        assert_eq!(a, b);
        assert!(a[&7][0].1.starts_with("#tw:"));
    }
}
/// 运行期片段解析的 panic 屏障（整窗冻结回归）：[`WidgetFactory::update_region`] 跑在
/// huiyu-ui-loop 线程上，而 DSL 词法/语法器遇非法 token 是 `panic!` 式实现。片段由应用侧
/// 运行时拼接，一个花括号写错（如把闭合 `}` 误写成 `}}` → InterpolationEnd）就会打死事件与
/// 渲染循环：窗口还在但彻底不响应，现场无任何提示。现要求：非法片段只返回 false，调用方可预期。
#[cfg(test)]
mod update_region_parse_guard_tests {
    use super::*;

    /// 不存在的视图 id（真实分配值自增且远小于此）。
    const NO_VIEW: ViewId = u64::MAX;

    #[test]
    fn malformed_fragment_returns_false_instead_of_panicking() {
        // 历史事故原形：子件闭合括号双写 → 词法器给出 InterpolationEnd，expect_ident 位置非法。
        let bad = "VLayout { width: match_parent height: wrap_content\n\x20   }}\n";
        assert!(
            !WidgetFactory::update_region(NO_VIEW, "__guard_slot", bad),
            "非法片段应安静地返回 false（原区域不动），不得 panic 打死 UI 循环线程"
        );
    }

    #[test]
    fn well_formed_fragment_still_parses() {
        // 合法片段走到视图查找失败才返回 false（证明屏障未误伤正常路径）。
        let good = "VLayout { width: match_parent height: wrap_content\n\x20   Label { text: \"ok\" }\n}\n";
        assert!(!WidgetFactory::update_region(NO_VIEW, "__guard_slot", good));
    }
}
///  工厂侧**容器内层绑定收集**单测：`Tab { TabPage/TabTemplate { Code } }` 的内容子件
/// 由 Tab 内部创建并持有（不进主注册表、不走主递归），历史上只登 data/options，
/// 导致页内 Code 的 `@input` 查不到 handler、`text: {{...}}` 重放也推不进去（编辑区容器化刚需）。
/// 现各分支改用 [`WidgetFactory::register_dialog_inner_bindings`] 全表版，并覆盖 `TabTemplate`。
#[cfg(test)]
mod tab_inner_binding_tests {
    use super::*;

    /// `Tab(id=1) { TabTemplate(id=9) { Code(id=2, @input: "on_code_input", text: {{code_text}}) } }`
    /// 及其空Layout 树（页子件不走主布局，故 `children` 为空）。
    fn tree() -> (Vec<Component>, Vec<LayoutResult>) {
        let mut code = Component::new("Code".to_string());
        code.id = 2;
        code.attributes.insert("@input".to_string(), AttrValue::String("on_code_input".to_string()));
        code.attributes.insert("text".to_string(), AttrValue::Interpolation("code_text".to_string()));

        let mut tpl = Component::new("TabTemplate".to_string());
        tpl.id = 9;
        tpl.children.push(code);

        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.children.push(tpl);

        let tab_layout = LayoutResult { id: 1, name: "Tab".to_string(), x: 0.0, y: 0.0, width: 600.0, height: 400.0, children: Vec::new() };
        // 主递归只 zip 顶层一项；页内模板不进入主递归（layout.children 为空）
        (vec![tab], vec![tab_layout])
    }

    /// 页内件的 `@input` 与 `{{}}` 属性绑定需按**子件 component.id** 登记（而不是静默丢弃）。
    #[test]
    fn tab_template_inner_bindings_are_collected() {
        let (components, layouts) = tree();
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &components, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        assert_eq!(
            callback_handlers.get(&(2, EventType::Input)).map(String::as_str),
            Some("on_code_input"),
            "页内 Code 的 @input 应按子件 id 登记 handler"
        );
        assert!(
            attr_bindings.get(&2).map(|v| v.contains(&("text".to_string(), "code_text".to_string()))).unwrap_or(false),
            "页内 Code 的 text: {{code_text}} 应登记为属性绑定，实际: {:?}",
            attr_bindings.get(&2)
        );
        assert_eq!(bindings.get("code_text").copied(), Some(2), "字段→子件 id 反查表应含页内件");
        assert_eq!(reverse_bindings.get(&2).map(String::as_str), Some("code_text"));
    }

    /// `TabPage` 形式同样走全表版（与 `TabTemplate` 口径一致）：页内 Splitter 的 `@change`
    /// 与 `{{}}` 绑定也得登记（成例，防本收集在后续重构中回退到三表版）。
    #[test]
    fn tab_page_inner_bindings_are_collected() {
        let mut inner = Component::new("Splitter".to_string());
        inner.id = 5;
        inner.attributes.insert("@change".to_string(), AttrValue::String("on_ratio".to_string()));
        inner.attributes.insert("ratio".to_string(), AttrValue::Interpolation("ratio_field".to_string()));

        let mut page = Component::new("TabPage".to_string());
        page.id = 8;
        page.children.push(inner);

        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.children.push(page);

        let tab_layout = LayoutResult { id: 1, name: "Tab".to_string(), x: 0.0, y: 0.0, width: 600.0, height: 400.0, children: Vec::new() };

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[tab], layout_results: &[tab_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        assert_eq!(
            callback_handlers.get(&(5, EventType::Change)).map(String::as_str),
            Some("on_ratio"),
            "TabPage 内层件的 @change 应按子件 id 登记"
        );
        assert!(
            attr_bindings.get(&5).map(|v| v.contains(&("ratio".to_string(), "ratio_field".to_string()))).unwrap_or(false),
            "TabPage 内层件的 {{}} 绑定应登记"
        );
    }

    ///  真机回归：`Tab { TabTemplate { Code } }` 且 Tab 的 `layout.children` 非空时（真机布局
    /// 引擎会把命名模板池节点铺成布局子节点），主递归**不得**把 TabTemplate 或其内层 Code 建进
    /// 主注册表——否则游离 Code 会覆盖标签条、且主渲染 `render_widgets_recursive` 会对无 widget 的
    /// 模板节点落 `render_default` 画出含标签名文字的深灰占位块（真机表现为编辑区浮现幽灵标签）。
    /// 与 `tab_template_inner_bindings_are_collected`（layout.children 为空）互补，覆盖真机非空布局路径。
    #[test]
    fn tab_template_does_not_leak_into_main_registry() {
        let mut code = Component::new("Code".to_string());
        code.id = 2;
        let mut tpl = Component::new("TabTemplate".to_string());
        tpl.id = 9;
        tpl.children.push(code);
        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.children.push(tpl);

        // 关键：Tab 的 layout.children 非空（真机布局引擎为 TabTemplate/Code 也铺了布局矩形）。
        let code_layout = LayoutResult { id: 2, name: "Code".to_string(), x: 0.0, y: 0.0, width: 100.0, height: 50.0, children: Vec::new() };
        let mut tpl_layout = LayoutResult { id: 9, name: "TabTemplate".to_string(), x: 0.0, y: 0.0, width: 600.0, height: 400.0, children: Vec::new() };
        tpl_layout.children.push(code_layout);
        let mut tab_layout = LayoutResult { id: 1, name: "Tab".to_string(), x: 0.0, y: 0.0, width: 600.0, height: 400.0, children: Vec::new() };
        tab_layout.children.push(tpl_layout);

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[tab], layout_results: &[tab_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        assert!(registry.get(9).is_none(), "TabTemplate 命名模板池节点不应进主注册表");
        assert!(registry.get(2).is_none(), "命名模板内层 Code 不应泄漏进主注册表（否则覆盖标签条）");
    }
}
///  覆盖面补钉：**容器内嵌件的表达式登记**（四处登记点里的 Badge / Dialog 两处）。
///
/// 此前内嵌件的钉子只覆盖到 ScrollView 一处、且只喂过 `{{纯字段}}`：`Dialog` / `Badge` 两处的
/// **表达式**（`AttrValue::Expression`）与**反引号模板**（`AttrValue::Template`）形态从来没有
/// 可测对象（演示页用例数为 0）⇒ 判据只能证明「没测到」而不是「测不到」。本模子把两处
/// **当前实机口径**钉成常驻门禁，防后续重构把内层表达式静默丢掉；演示页对应的两条用例见
/// `huiyu-gui-example` 的 `assets/ui/ac/binding_expression.ui`（Badge 内嵌 Label / Dialog 内嵌 Label）。
#[cfg(test)]
mod inner_container_binding_tests {
    use super::*;

    /// 主递归跑完后的七张登记表（只取本模子要断言的四张）。
    struct Tables {
        attr: HashMap<u64, Vec<(String, String)>>,
        layout: HashMap<u64, Vec<(String, String)>>,
        fields: HashMap<String, u64>,
        handlers: HashMap<(u64, EventType), String>,
    }

    fn lay(id: u64, name: &str) -> LayoutResult {
        LayoutResult { id, name: name.to_string(), x: 0.0, y: 0.0, width: 400.0, height: 120.0, children: Vec::new() }
    }

    /// 只跑主递归、把登记表原样取出（与 `tab_inner_binding_tests` 同一范式：不建窗口、不跑事件循环）。
    fn build(root: Component, root_layout: LayoutResult) -> Tables {
        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[root], layout_results: &[root_layout], registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        Tables { attr, layout, fields, handlers }
    }

    /// Badge 内层 Label 的 `text` / `color` 由表达式驱动 ⇒ 必须按**子件 component.id** 入
    /// `attr_bindings`（内层件不进主注册表，没有第二条寻址路径）。
    #[test]
    fn badge_inner_expression_binding_is_collected() {
        let mut inner = Component::new("Label".to_string());
        inner.id = 12;
        inner.attributes.insert("text".to_string(), AttrValue::Expression(r##"panel > 480 ? "宽面板" : "窄面板""##.to_string()));
        inner.attributes.insert("color".to_string(), AttrValue::Expression(r##"ok ? "#1f2329" : "#F56C6C""##.to_string()));

        let mut badge = Component::new("Badge".to_string());
        badge.id = 11;
        badge.attributes.insert("value".to_string(), AttrValue::Interpolation("count".to_string()));
        badge.children.push(inner);

        let t = build(badge, lay(11, "Badge"));

        let attrs = t.attr.get(&12).expect("Badge 内层子件的绑定应按**子件 id** 入表，不得静默丢弃");
        assert!(
            attrs.contains(&("text".to_string(), r##"{{panel > 480 ? "宽面板" : "窄面板"}}"##.to_string())),
            "表达式入表需补回 `{{}}`（`wrap_expr_binding` 的定案口径），实际 {attrs:?}"
        );
        assert!(attrs.iter().any(|(k, _)| k == "color"), "内层第二条表达式绑定也应入表，实际 {attrs:?}");
        assert!(!t.layout.contains_key(&12), "非布局属性不得混进 layout_bindings（Badge 内层同样只走 attr 通道）");
        assert!(
            !t.fields.contains_key("panel"),
            "表达式依赖的字段不能进「字段→控件」反查表：一条表达式可同时依赖多字段，塞进去会让任一字段变更都误命中该控件"
        );
        // 宿主自身的裸字段绑定仍按主递归口径登记（本测试同时钉住「表达式改造没把形态 1 带跑」）
        assert_eq!(t.fields.get("count").copied(), Some(11), "Badge 自己的 `value: {{count}}` 应登记到宿主 id");
    }

    /// Dialog 内层走 `register_dialog_inner_bindings`：反引号模板须按孙件 id 入 `attr_bindings`；
    /// 而**布局类属性一律分流进 `layout_bindings`**（旧口径「宿主自管内容排版、
    /// 故不入表」其实是两张表都不签的静默丢弃）。一并钉住两张表的互斥，避免后来者又把它合并回属性表。
    #[test]
    fn dialog_inner_expression_binding_is_collected() {
        let mut label = Component::new("Label".to_string());
        label.id = 22;
        label.attributes.insert(
            "text".to_string(),
            AttrValue::Template(r##"弹窗内同源计算：{{round(panel / 2)}} · {{ok ? "状态正常" : "状态异常"}}"##.to_string()),
        );
        label.attributes.insert("width".to_string(), AttrValue::Expression("panel * 2".to_string()));

        // 内容子件挂在 Dialog 里的 VLayout 下（真实页面的形状）⇒ 登记器必须下钻到孙件
        let mut btn = Component::new("Button".to_string());
        btn.id = 23;
        btn.attributes.insert("@click".to_string(), AttrValue::String("confirm_dlg".to_string()));
        btn.attributes.insert("@change".to_string(), AttrValue::String("on_dlg_change".to_string()));

        let mut content = Component::new("VLayout".to_string());
        content.id = 21;
        content.children.push(label);
        content.children.push(btn);

        let mut dialog = Component::new("Dialog".to_string());
        dialog.id = 20;
        dialog.attributes.insert("visible".to_string(), AttrValue::Bool(false));
        dialog.children.push(content);

        let t = build(dialog, lay(20, "Dialog"));

        let attrs = t.attr.get(&22).expect("Dialog 内层（嵌在 VLayout 里）的绑定应按孙件 id 入表");
        assert!(
            attrs.iter().any(|(k, v)| k == "text" && v.contains("{{round(panel / 2)}}")),
            "模板需按**原文**入表（消费侧 `eval_binding_expr` 靠 `contains(\"{{\")` 判形态），实际 {attrs:?}"
        );
        assert!(
            !attrs.iter().any(|(k, _) | k == "width"),
            "布局类属性不得留在 attr_bindings（既不重排也不被 locate 消费，落错表等于静默丢弃）"
        );
        assert!(
            t.layout
                .get(&22)
                .map(|v| v.contains(&("width".to_string(), "{{panel * 2}}".to_string())))
                .unwrap_or(false),
            "Dialog 内层的 `width: 表达式` 应与 Tab 页、ScrollView 内层同进 layout_bindings，实得 {:?}",
            t.layout.get(&22)
        );
        // 回调侧的双口径： 之后 Dialog/Drawer/FloatLayout 内容子件的 @click **也按 id 直查**（include_click=true），
        // 因为按下落在子件上时已走 HostScope 通用链，那条链里 Button 事件 value 为空、没有兜底可用。
        assert_eq!(
            t.handlers.get(&(23, EventType::Click)).map(String::as_str),
            Some("confirm_dlg"),
            "Dialog 内层 @click 必须按子件 id 直查登记：通用链的 Button Click 不带 value，不登记则 callback_route 两条路全空、回调静默失效"
        );
        assert_eq!(
            t.handlers.get(&(23, EventType::Change)).map(String::as_str),
            Some("on_dlg_change"),
            "Dialog 内层非 click 回调应按子件 id 登记"
        );
    }
}
/// 门禁：**工厂登记与派发路由必须同一条链上闭环**。
///
/// 已有的 `host_scope_content_tests` 只断言 `handle_mouse_click` 返回的事件里含
/// `(Click, 子件 id)`，**不经过 `callback_route`** ⇒「事件发出来了但没人接」这一类失败测不出来
/// （历史上 Drawer/TabPage 内 `@click` 静默失效正是这个形态，且 Miss 分支不打任何日志）。
/// 本模子把「DSL 建树 → callback_handlers → 以子件 id、value 留空派发」钉成常驻断言：
/// 浮层宿主（Dialog/Drawer/FloatLayout）、Splitter 与 Tab 页四处调用点里任意一处退回
/// `include_click=false`，这里立刻红。
#[cfg(test)]
mod overlay_child_click_route_tests {
    use super::*;

    /// 只记录 handler 名的假视图（`View` 其余方法走默认实现）
    struct RouteSpyView {
        calls: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait]
    impl CallbackHandler for RouteSpyView {
        async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
            self.calls.lock().unwrap().push(handler_name.to_string());
        }
    }

    #[async_trait]
    impl View for RouteSpyView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ui/__test_overlay_child_click_route"
        }
    }

    fn lay(id: u64, name: &str) -> LayoutResult {
        LayoutResult { id, name: name.to_string(), x: 0.0, y: 0.0, width: 400.0, height: 300.0, children: Vec::new() }
    }

    /// 内容子件 Button：`@click: "on_inner"`，按真实形状挂在宿主的 VLayout 里（登记器须下钻到孙件）
    fn inner_button(child_id: u64) -> Component {
        let mut btn = Component::new("Button".to_string());
        btn.id = child_id;
        btn.attributes.insert("@click".to_string(), AttrValue::String("on_inner".to_string()));
        btn
    }

    /// 跑主递归取登记结果，再把登记结果装进一个真视图、按子件 id 派发一条 value 为空的事件。
    ///
    /// 返回 (派发结果, 命中的 handler 列表)：`Miss` 即「事件发出来了但没人接」。
    async fn route_child_click(host: Component, host_layout: LayoutResult, child_id: u64) -> (DispatchOutcome, Vec<String>) {
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[host], layout_results: &[host_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let calls = Arc::new(Mutex::new(Vec::new()));
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(RouteSpyView { calls: calls.clone() }) as Box<dyn View>
        ));
        let view_id = next_test_view_id();
        {
            let info = ViewInfo::new(
                view_id,
                "RouteSpyView".to_string(),
                "ui/__test_overlay_child_click_route".to_string(),
                Vec::new(),
                Vec::new(),
                Arc::new(Mutex::new(WidgetRegistry::new())),
            )
            .with_view_data(Some(view_ref), callback_handlers, HashMap::new(), Vec::new(), HashMap::new());
            VIEW_REGISTRY.write().unwrap().register(info);
        }

        // value 留空 =  之后 HostScope 通用链里 Button 事件的原型（只剩 id 直查一条路）
        let outcome = WidgetFactory::dispatch_event_status(view_id, Event::new(EventType::Click, child_id)).await;
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
        (outcome, std::mem::take(&mut *calls.lock().unwrap()))
    }

    /// Drawer 内子件 @click：登记 + 路由两步都必须命中（的主缺口）。
    #[tokio::test]
    async fn drawer_child_click_is_routed() {
        let mut content = Component::new("VLayout".to_string());
        content.id = 31;
        content.children.push(inner_button(32));
        let mut drawer = Component::new("Drawer".to_string());
        drawer.id = 30;
        drawer.attributes.insert("visible".to_string(), AttrValue::Bool(true));
        drawer.children.push(content);

        let (outcome, calls) = route_child_click(drawer, lay(30, "Drawer"), 32).await;
        assert!(
            !matches!(outcome, DispatchOutcome::Miss),
            "抽屉内 Button 的 @click 必须能按子件 id 路由到回调，实得: {outcome:?}"
        );
        assert_eq!(calls, vec!["on_inner".to_string()], "命中的应是 DSL 声明的 handler");
    }

    /// Tab 页内子件 @click：与 Drawer 同口径（本次修复新增的调用点，两处易漏其一 ⇒ 两形态都测）。
    #[tokio::test]
    async fn tab_page_child_click_is_routed() {
        let mut page = Component::new("TabPage".to_string());
        page.id = 41;
        page.children.push(inner_button(42));
        let mut tab = Component::new("Tab".to_string());
        tab.id = 40;
        tab.children.push(page);

        let (outcome, calls) = route_child_click(tab, lay(40, "Tab"), 42).await;
        assert!(
            !matches!(outcome, DispatchOutcome::Miss),
            "Tab 页内 Button 的 @click 必须按子件 id 直查登记，实得: {outcome:?}"
        );
        assert_eq!(calls, vec!["on_inner".to_string()]);
    }

    /// `TabTemplate` 命名模板池走主递归跳过臂（`build_widgets_recursive` 里的第一处调用点）。
    #[tokio::test]
    async fn tab_template_child_click_is_routed() {
        let mut tpl = Component::new("TabTemplate".to_string());
        tpl.id = 51;
        tpl.children.push(inner_button(52));
        let mut tab = Component::new("Tab".to_string());
        tab.id = 50;
        tab.children.push(tpl);

        let (outcome, calls) = route_child_click(tab, lay(50, "Tab"), 52).await;
        assert!(
            !matches!(outcome, DispatchOutcome::Miss),
            "TabTemplate 内 Button 的 @click 也必须按子件 id 直查，实得: {outcome:?}"
        );
        assert_eq!(calls, vec!["on_inner".to_string()]);
    }
}
///  的判定内核：重建「回注」用的视图锁尝试必须**非阻塞**，且锁在途时明确回报「拿不到」
/// （调用方据此登记延后）。 第 4 项的病根就在这一步——旧代码拿不到就直接跳过，
/// 此后没有任何路径再把 options / `{{}}` 属性灌回新树。
#[cfg(test)]
mod rebuild_resync_tests {
    use super::*;

    /// `View` 只强制两个方法，其余走默认实现（与 `SpyView` 同款最小假视图）。
    struct BlankView;

    impl CallbackHandler for BlankView {}

    #[async_trait]
    impl View for BlankView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ui/__test_rebuild_resync"
        }
    }

    #[tokio::test]
    async fn resync_lock_try_never_awaits_and_reports_busy() {
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(Box::new(BlankView) as Box<dyn View>));

        // 常态：无人持锁 ⇒ 拿到，回注照常做。
        assert!(
            WidgetFactory::lock_for_resync(&view_ref).is_some(),
            "无竞争时必须拿到锁（常态零额外开销）"
        );

        // 模拟「回调任务正跨 await 持有 view_ref」：同一把锁已被持着再试一次。
        let held = view_ref.clone().lock_owned().await;
        assert!(
            WidgetFactory::lock_for_resync(&view_ref).is_none(),
            "锁在途 ⇒ 必须回报 None 交调用方登记延后，而不是排队等锁把 resize 变成第二个停摆源"
        );
        drop(held);
        assert!(
            WidgetFactory::lock_for_resync(&view_ref).is_some(),
            "锁释放后应立刻可读（延后的一轮就能把回注补做完）"
        );
    }

    /// 最小化→还原（resize）稳定复现 + 修复断言。
    ///
    /// 场景（预约登记页四张互斥表）：`VLayout` 下 4 张 `Table`，各挂
    /// `hidden: {{appt_tab != N}}`（`AttrValue::Expression`）。真实 `build_widgets_recursive`
    /// 会把这些 hidden 分流登记进 `layout_bindings`（组件树里仍是未解析 `Expression`）。
    ///
    /// - **复现（改造前的 resize 行为）**：直接把仍为表达式的组件树交 locate/重建而不解析
    ///   布局绑定 ⇒ `is_hidden_component` 对 `Expression` 一律判「不隐藏」⇒ 4 张表同显（本用例断言）。
    /// - **修复（改造后 `resolve_layout_bindings_for_rebuild` 的实质）**：在 locate 前按当前模型
    ///   走与 `apply_layout_bindings` 同一出口解析、`substitute_layout_attrs` 写回具体值 ⇒
    ///   `appt_tab=2` 时只有第 3 张（`!=2` 为假）可见，其余 3 张隐藏。
    #[test]
    fn resize_rebuild_must_resolve_exclusive_hidden_or_all_four_show() {
        use huiyu_gui_ui::tree::locate::is_hidden_component;

        // 4 张互斥表：hidden = "appt_tab != N"（表达式原文）。
        let mut root = Component::new("VLayout".to_string());
        root.id = 1;
        for n in 0..4u64 {
            let mut t = Component::new("Table".to_string());
            t.id = 10 + n;
            t.attributes.insert(
                "hidden".to_string(),
                AttrValue::Expression(format!("appt_tab != {}", n)),
            );
            root.children.push(t);
        }
        let comps = vec![root];

        // 真实登记：走 build_widgets_recursive，捕获 layout_bindings。布局树须与组件树同形
        // （root 携带 4 张子表布局），否则主递归按 `layout.children` 下探时子表不入选、
        // hidden 便不会进 layout_bindings。
        let table_layouts: Vec<LayoutResult> = (10u64..14)
            .map(|id| LayoutResult {
                id,
                name: "Table".to_string(),
                x: 0.0,
                y: 0.0,
                width: 400.0,
                height: 100.0,
                children: Vec::new(),
            })
            .collect();
        let layouts = vec![LayoutResult {
            id: 1,
            name: "VLayout".to_string(),
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 400.0,
            children: table_layouts,
        }];
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        // 4 支的 hidden 都应进 layout_bindings（唯一真源），且不得留在 attr_bindings。
        for n in 0..4u64 {
            let id = 10 + n;
            assert!(
                layout_bindings.get(&id).map(|v| v.iter().any(|(k, _)| k == "hidden")).unwrap_or(false),
                "id={id} 的 hidden 应分流进 layout_bindings"
            );
            assert!(
                !attr_bindings.get(&id).map(|v| v.iter().any(|(k, _)| k == "hidden")).unwrap_or(false),
                "id={id} 的 hidden 不应留在 attr_bindings"
            );
        }

        // 复现改造前 resize：直接按未解析的原始树判定，四张表全可见。
        let visible_without_resolve = comps[0].children.iter().filter(|t| !is_hidden_component(t)).count();
        assert_eq!(
            visible_without_resolve, 4,
            "改造前 resize 跳过布局绑定重放 ⇒ is_hidden_component 对 Expression 判不出 ⇒ 4 表同显（缺陷复现）"
        );

        // 修复：按当前模型 appt_tab=2，用生产同一出口解析 layout_bindings 里的 hidden，再 substitute 写回。
        let fields: HashMap<String, String> = [("appt_tab".to_string(), "2".to_string())].into_iter().collect();
        let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (id, attrs) in &layout_bindings {
            for (attr_name, expr) in attrs {
                if attr_name != "hidden" {
                    continue;
                }
                let (out, diag) = huiyu_gui_ui::tree::interp::render_template(expr, &get);
                if diag.is_none() {
                    resolved.entry(*id).or_default().push((attr_name.clone(), out));
                }
            }
        }
        let mut fixed = comps.clone();
        WidgetFactory::substitute_layout_attrs(&mut fixed, &resolved);

        let visible_after_resolve: Vec<u64> = fixed[0].children.iter()
            .filter(|t| !is_hidden_component(t))
            .map(|t| t.id)
            .collect();
        assert_eq!(
            visible_after_resolve,
            vec![12u64],
            "appt_tab=2 时仅 id=12（appt_tab != 2 为假）应可见，其余三张必须隐藏"
        );
    }
}
/// Table `height: wrap_content` 的行数回写：数据回填后由 [`WidgetFactory::set_table_row_count`]
/// 把实际行数写进组件属性树（`item-count`），供 locate 测算内容高度。
/// 只有声明了 `wrap_content` 的表参与；固定高度的表不受行数影响，也不应触发重排。
#[cfg(test)]
mod table_content_height_tests {
    use super::*;

    fn table(id: u64, height: AttrValue) -> Component {
        let mut c = Component::new("Table".to_string());
        c.id = id;
        c.attributes.insert("height".to_string(), height);
        c
    }

    /// wrap_content 的表：写入行数，二次写入同行数时不再视为变更。
    #[test]
    fn wrap_content_table_gets_row_count_once() {
        let mut comps = vec![table(7, AttrValue::WrapContent)];
        assert!(WidgetFactory::set_table_row_count(&mut comps, 7, 3), "首次应写入行数");
        assert!(matches!(comps[0].attributes.get("item-count"), Some(AttrValue::Number(n, _)) if *n == 3.0));
        assert!(!WidgetFactory::set_table_row_count(&mut comps, 7, 3), "行数未变不应再触发重排");
        assert!(WidgetFactory::set_table_row_count(&mut comps, 7, 5), "行数变了应重新写入");
        assert!(matches!(comps[0].attributes.get("item-count"), Some(AttrValue::Number(n, _)) if *n == 5.0));
    }

    /// 固定高度的表：不写 `item-count`、永远返回 false（零回归：不产生额外重排）。
    #[test]
    fn fixed_height_table_is_untouched() {
        let mut comps = vec![table(8, AttrValue::Number(240.0, Some("px".to_string())))];
        assert!(!WidgetFactory::set_table_row_count(&mut comps, 8, 12));
        assert!(!comps[0].attributes.contains_key("item-count"), "固定高表不应被写入行数");
    }

    /// 嵌在容器里的表同样能按 id 命中（页面内容多包在 VLayout/ScrollView 里）。
    #[test]
    fn nested_wrap_content_table_is_found_by_id() {
        let mut inner = Component::new("VLayout".to_string());
        inner.id = 20;
        inner.children.push(table(21, AttrValue::WrapContent));
        let mut outer = Component::new("VLayout".to_string());
        outer.id = 1;
        outer.children.push(inner);
        let mut comps = vec![outer];

        assert!(WidgetFactory::set_table_row_count(&mut comps, 21, 4));
        assert!(matches!(
            comps[0].children[0].children[0].attributes.get("item-count"),
            Some(AttrValue::Number(n, _)) if *n == 4.0
        ));
    }
}
/// 方案 C：`build_widgets_recursive` 在 `create_widget` + `insert` 后把 DSL `id:` 登记为
/// dsl_id → widget_id 索引，使「能否按 id 寻址」与组件类型解耦。
#[cfg(test)]
mod dsl_index_tests {
    use super::*;
    use crate::component::widget::label::Label;

    fn label(id: u64, dsl_id: Option<&str>) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String("标题".to_string()));
        if let Some(s) = dsl_id {
            c.attributes.insert("id".to_string(), AttrValue::String(s.to_string()));
        }
        c
    }

    fn layout_of(id: u64) -> LayoutResult {
        LayoutResult { id, name: "Label".to_string(), x: 0.0, y: 0.0, width: 100.0, height: 20.0, children: Vec::new() }
    }

    fn build(comps: &[Component], layouts: &[LayoutResult]) -> WidgetRegistry {
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: comps, layout_results: layouts, registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        registry
    }

    /// Label 没有 `id` 字段、未覆写 `Widget::dsl_id`，仍应被 DSL `id:` 索引命中。
    #[test]
    fn label_without_id_field_is_addressable_by_dsl_id() {
        let comps = vec![label(11, Some("lbl_title"))];
        let layouts = vec![layout_of(11)];
        let mut reg = build(&comps, &layouts);

        assert_eq!(reg.resolve_dsl_id("lbl_title").map(|(id, _)| id), Some(11));
        let mut text = String::new();
        assert!(reg.with_widget_by_id::<Label, _>("lbl_title", |l| text = l.text.clone()));
        assert_eq!(text, "标题", "索引路径应把回调送到同一个 Label 实例");
    }

    /// 未写 `id:` 的组件不登记：同视图其余组件的 id 不受影响，空 id 也不会误命中。
    #[test]
    fn component_without_id_attr_is_not_registered() {
        let comps = vec![label(21, None), label(22, Some("lbl_ok"))];
        let layouts = vec![layout_of(21), layout_of(22)];
        let reg = build(&comps, &layouts);

        assert!(reg.resolve_dsl_id("lbl_ok").is_some());
        assert!(reg.resolve_dsl_id("").is_none());
        assert!(reg.resolve_dsl_id("lbl_missing").is_none());
    }
}
/// （Option C）冒泡检测消费的地基回归：`build_widgets_recursive` 登记主表父链 +
/// `WidgetRegistry::bubble_events` 自内向外补齐祖先同型事件、遇阻断即停。
///
/// 场景取「顶层 `VLayout` 内嵌 `Button`」——两者都经主递归落入注册表，故 Button 有指向
/// VLayout 的父链。断言三件事：①父链确实登记；②不阻断时点击 Button 会补齐 VLayout 的
/// 同型 Click；③给 Button 配了阻断后只剩 Button 自身那一条。
#[cfg(test)]
mod bubbling_tests {
    use super::*;

    /// 造 `VLayout(id=100) { Button(id=101) }` 两层树，走真实主递归，返回登记好父链的注册表。
    fn build_nested() -> WidgetRegistry {
        let mut button = Component::new("Button".to_string());
        button.id = 101;
        button.attributes.insert("text".to_string(), AttrValue::String("点我".to_string()));

        let mut layout = Component::new("VLayout".to_string());
        layout.id = 100;
        layout.children.push(button);

        let button_layout = LayoutResult { id: 101, name: "Button".to_string(), x: 10.0, y: 10.0, width: 80.0, height: 30.0, children: Vec::new() };
        let layout_result = LayoutResult { id: 100, name: "VLayout".to_string(), x: 0.0, y: 0.0, width: 200.0, height: 200.0, children: vec![button_layout] };

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[layout], layout_results: &[layout_result], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        registry
    }

    /// 主递归应为内层 Button 登记指向 VLayout 的父链（consume-2 的落点）。
    #[test]
    fn nested_button_gets_parent_link_to_layout() {
        let registry = build_nested();
        assert_eq!(
            registry.parent_of(101),
            Some(100),
            "VLayout 内嵌 Button：Button 应登记父链指向 VLayout"
        );
        // VLayout 为顶层件（parent=None），不应有父链。
        assert_eq!(registry.parent_of(100), None, "顶层容器不应有父链");
    }

    /// 不阻断：点击内层 Button 补齐 VLayout 的同型 Click，顺序为「子 → 父」。
    #[test]
    fn click_bubbles_to_ancestor_without_block() {
        let registry = build_nested();
        let out = registry.bubble_events(vec![Event::new(EventType::Click, 101)]);
        let ids: Vec<u64> = out.iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101, 100], "未配置阻断时点击内层件应补齐祖先同型事件（子先、父后）");
    }

    /// 给内层 Button 配了阻断（全部事件）：只发 Button 自身，不再上抛 VLayout。
    #[test]
    fn configured_stop_blocks_ancestor() {
        let mut registry = build_nested();
        registry.mark_widget_stop(101, None);
        let out = registry.bubble_events(vec![Event::new(EventType::Click, 101)]);
        let ids: Vec<u64> = out.iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "源件配置阻断后应只发自身、不再上抛父链");
    }

    /// 运行期 `stop_propagation` 标志（E3 `stop_current_propagation` 的落点）同样应阻断上抛。
    #[test]
    fn runtime_stop_propagation_flag_blocks_ancestor() {
        let registry = build_nested();
        let mut ev = Event::new(EventType::Click, 101);
        ev.stop_propagation = true;
        let out = registry.bubble_events(vec![ev]);
        let ids: Vec<u64> = out.iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "事件带 stop_propagation 时应停止向父链补齐");
    }

    /// 非冒泡族事件（如鼠标移动）原样透传，不受父链影响（零回归面控制）。
    #[test]
    fn non_bubbling_event_passes_through() {
        let registry = build_nested();
        let out = registry.bubble_events(vec![Event::new(EventType::MouseDown, 101)]);
        let ids: Vec<u64> = out.iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "非冒泡族事件不应补齐祖先事件");
    }

    /// E2 DSL：`build_widgets_recursive` 应把 Button 上的 `stop-propagation: "click"` 折叠进
    /// 注册表阻断配置，使点击 Button 只发自身、不再上抛 VLayout（与 E3 折叠同一张表、判据唯一）。
    #[test]
    fn dsl_stop_propagation_attribute_registers_and_blocks() {
        let mut button = Component::new("Button".to_string());
        button.id = 101;
        button.attributes.insert("text".to_string(), AttrValue::String("点我".to_string()));
        button.attributes.insert("stop-propagation".to_string(), AttrValue::String("click".to_string()));

        let mut layout = Component::new("VLayout".to_string());
        layout.id = 100;
        layout.children.push(button);

        let button_layout = LayoutResult { id: 101, name: "Button".to_string(), x: 10.0, y: 10.0, width: 80.0, height: 30.0, children: Vec::new() };
        let layout_result = LayoutResult { id: 100, name: "VLayout".to_string(), x: 0.0, y: 0.0, width: 200.0, height: 200.0, children: vec![button_layout] };

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[layout], layout_results: &[layout_result], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        assert!(registry.is_stop_configured(101, EventType::Click), "DSL stop-propagation: \"click\" 应登记该件 Click 阻断");
        assert!(!registry.is_stop_configured(101, EventType::Change), "只阻断 click，不应波及 Change");
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)]).iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "DSL 阻断后点击 Button 不再补齐 VLayout 的 Click");
    }

    /// E2 运行期双路径：`{{block}}` 绑定经 `set_widget_attr("stop-propagation", v)` 折叠进阻断表——
    /// 真值开阻断（点击不再补齐祖先）、`false` 撤销（恢复冒泡），与 DSL 字面量/global_api 同一张表、判据唯一。
    #[test]
    fn runtime_binding_blocks_via_set_widget_attr() {
        let mut registry = build_nested();
        // 初始未配阻断：点击内层补齐祖先（子 → 父）。
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)]).iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101, 100], "未开启运行期阻断前点击应冒泡到祖先");
        // 绑定回灌 "true" ⇒ 开阻断（折叠进配置，等价 DSL `stop-propagation: true`）。
        registry.set_widget_attr(101, "stop-propagation", "true");
        assert!(registry.is_stop_configured(101, EventType::Click), "{{block}}=true 应经 set_widget_attr 登记阻断");
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)]).iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "开阻断后点击内层不应再补齐祖先");
        // 绑定回灌 "false" ⇒ 撤销，恢复冒泡。
        registry.set_widget_attr(101, "stop-propagation", "false");
        assert!(!registry.is_stop_configured(101, EventType::Click), "{{block}}=false 应撤销阻断");
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)]).iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101, 100], "撤销后点击应重新冒泡到祖先");
        // 事件名列表形态："click" 只阻断 Click、波及 Change 之外；非法取值保守撤销。
        registry.set_widget_attr(101, "stop-propagation", "click");
        assert!(registry.is_stop_configured(101, EventType::Click) && !registry.is_stop_configured(101, EventType::Change), "列表形态只阻断列出的事件");
        registry.set_widget_attr(101, "stop-propagation", "bogus");
        assert!(!registry.is_stop_configured(101, EventType::Click), "无法识别取值应保守撤销、绝不误阻断");
    }

    /// `parse_stop_propagation` 的取值语义：bool/all/逗号列表/非法项各归其位。
    #[test]
    fn parse_stop_propagation_values() {
        // 阻断全部
        assert_eq!(parse_stop_propagation(&AttrValue::Bool(true)), Some(None));
        assert_eq!(parse_stop_propagation(&AttrValue::String("all".to_string())), Some(None));
        assert_eq!(parse_stop_propagation(&AttrValue::String("*".to_string())), Some(None));
        // 单事件族
        assert_eq!(
            parse_stop_propagation(&AttrValue::String("click".to_string())),
            Some(Some(vec![EventType::Click])),
        );
        // 多事件族（顺序保留、逐项 from_str）
        assert_eq!(
            parse_stop_propagation(&AttrValue::String("click, change".to_string())),
            Some(Some(vec![EventType::Click, EventType::Change])),
        );
        // 无法识别：false / 空串 / 非法事件名 → None（调用方忽略、不改语义）
        assert_eq!(parse_stop_propagation(&AttrValue::Bool(false)), None);
        assert_eq!(parse_stop_propagation(&AttrValue::String(String::new())), None);
        assert_eq!(parse_stop_propagation(&AttrValue::String("click,bogus".to_string())), None);
    }

    /// E3 配置通道落点：`mark_widget_stop` / `clear_widget_stop` 与 DSL 折叠同一注册表配置，
    /// 对同一 `(widget, Click)` 效果等价——置阻断后冒泡不再补齐祖先，撤销后恢复（判据唯一、不分叉）。
    #[test]
    fn code_channel_set_clear_parity_with_dsl() {
        let mut registry = WidgetRegistry::new();
        registry.set_parent(101, 100);
        // 未配置：点击内层补齐祖先（与 DSL 不写 stop-propagation 一致）。
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)])
            .iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101, 100], "未配置时应补齐祖先");
        // 代码通道预设阻断（等价 DSL `stop-propagation: "click"` 的落点）。
        registry.mark_widget_stop(101, Some(vec![EventType::Click]));
        assert!(registry.is_stop_configured(101, EventType::Click));
        let ids: Vec<u64> = registry.bubble_events(vec![Event::new(EventType::Click, 101)])
            .iter().map(|e| e.widget_id).collect();
        assert_eq!(ids, vec![101], "代码通道阻断后不再补齐祖先");
        // 撤销：恢复冒泡。
        registry.clear_widget_stop(101);
        assert!(!registry.is_stop_configured(101, EventType::Click), "撤销后应回到照旧上抛");
    }

    /// E3 运行期即时阻断标志的复位/置位/再复位往返（线程局部，串行派发链据此跳过更外层祖先）。
    #[test]
    fn runtime_stop_flag_roundtrip() {
        WidgetFactory::reset_current_propagation_stop();
        assert!(!WidgetFactory::is_current_propagation_stopped(), "复位后应为未阻断");
        WidgetFactory::stop_current_propagation();
        assert!(WidgetFactory::is_current_propagation_stopped(), "置位后应为已阻断");
        WidgetFactory::reset_current_propagation_stop();
        assert!(!WidgetFactory::is_current_propagation_stopped(), "再次复位应清零");
    }
}
/// 事件派发去整表深拷贝（改造回归守卫）：
///
/// 改造前每个事件都要 `get_view_registry()` → `ViewRegistry::clone()`（逐视图递归拷整棵
/// DSL 组件树 + 5 张绑定表 + 3 份数据缓存），成本随全 app 组件数线性增长，且落在
/// `perf|callback` 计时窗**之外**（所以一直没被量到）。现在派发只走 [`WidgetFactory::dispatch_event`]
/// 的短读锁快照，故这里锁死两件事：**派发零整表克隆**、**路由读的是活表而非快照**
/// （后者是旧写法的语义缺陷——运行期改写 `callback_handlers` 后，派发仍命中克隆时点的旧 handler）。
#[cfg(test)]
mod callback_dispatch_tests {
    use super::*;
    use std::sync::atomic::Ordering::Relaxed;

    /// 记录回调命中情况的假视图：`View` 仅强制 `get_ui_content`/`get_ui_name`，
    /// 其余（含 `handle_callback`）走 `CallbackHandler` 默认实现，这里覆写它。
    ///
    /// `claims` = 本视图**自己认领**的 handler 名（镜像 `#[view_impl]` 宏据 `#[callback]` 方法名
    /// 生成的 `handles_callback`）；空 = 一个方法都没实现，即  里「该回落到共享表」的那类宿主。
    struct SpyView {
        ui_name: String,
        calls: Arc<Mutex<Vec<String>>>,
        claims: Vec<String>,
    }

    #[async_trait]
    impl CallbackHandler for SpyView {
        async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
            self.calls.lock().unwrap().push(handler_name.to_string());
        }

        fn handles_callback(&self, handler_name: &str) -> bool {
            self.claims.iter().any(|c| c == handler_name)
        }
    }

    #[async_trait]
    impl View for SpyView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { &self.ui_name }
    }

    /// 往**全局**注册表插一个假视图，返回其 id 与回调记录本。
    ///
    /// 直接构造 `ViewInfo` 而非走 `register_view_from_box`：后者要解析 DSL 并建组件树，
    /// 会把本测试变成「解析器测试」；这里只关心派发如何查路由。
    fn register_spy(ui_name: &str, routes: &[(u64, EventType, &str)]) -> (ViewId, Arc<Mutex<Vec<String>>>) {
        register_spy_claims(ui_name, routes, Vec::new())
    }

    /// [`register_spy`] 的「宿主认领了哪些名字」版（三级回落测试用）。
    fn register_spy_claims(
        ui_name: &str,
        routes: &[(u64, EventType, &str)],
        claims: Vec<String>,
    ) -> (ViewId, Arc<Mutex<Vec<String>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(Box::new(SpyView {
            ui_name: ui_name.to_string(),
            calls: calls.clone(),
            claims,
        }) as Box<dyn View>));

        let mut callback_handlers = HashMap::new();
        for (widget_id, event_type, handler) in routes {
            callback_handlers.insert((*widget_id, *event_type), handler.to_string());
        }

        let id = next_test_view_id();
        let info = ViewInfo::new(
            id,
            "SpyView".to_string(),
            ui_name.to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(WidgetRegistry::new())),
        )
        .with_view_data(Some(view_ref), callback_handlers, HashMap::new(), Vec::new(), HashMap::new());

        VIEW_REGISTRY.write().unwrap().register(info);
        (id, calls)
    }

    /// 注销测试视图，避免污染同进程内其他测试对全局注册表的遍历。
    fn unregister(view_id: ViewId) {
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 派发路径不得触发任何整表克隆；同时验证计数器本身可观测（否则断言形同虚设）。
    #[tokio::test]
    async fn dispatch_event_never_clones_the_view_registry() {
        let (view_id, calls) = register_spy("ui/__test_dispatch_no_clone", &[(7, EventType::Click, "on_spy")]);

        let before = VIEW_REGISTRY_CLONES.load(Relaxed);
        assert!(
            WidgetFactory::dispatch_event(view_id, Event::new(EventType::Click, 7)).await,
            "已注册的路由应派发成功"
        );
        assert_eq!(calls.lock().unwrap().as_slice(), ["on_spy".to_string()]);
        assert_eq!(
            VIEW_REGISTRY_CLONES.load(Relaxed),
            before,
            "派发一个事件竟触发了 ViewRegistry 整表深拷贝（回归）"
        );

        // 反向自检：旧入口克隆一次，计数器应 +1。若这里也是 before，说明上面那条
        // assert_eq 只是因为计数器根本没接线而恒成立。
        #[allow(deprecated)]
        let _snapshot = WidgetFactory::get_view_registry();
        assert_eq!(VIEW_REGISTRY_CLONES.load(Relaxed), before + 1, "克隆计数器应能观测到整表克隆");

        unregister(view_id);
    }

    /// 路由必须查**活表**：注册之后再改 `callback_handlers`，下一次派发即应命中新 handler。
    /// 旧的「先克隆再派发」写法在这里必然读到陈旧值。
    #[tokio::test]
    async fn dispatch_event_reads_live_route_table() {
        let (view_id, calls) = register_spy("ui/__test_dispatch_live_route", &[(9, EventType::Click, "stale_handler")]);
        VIEW_REGISTRY
            .write()
            .unwrap()
            .get_mut(view_id)
            .unwrap()
            .callback_handlers
            .insert((9, EventType::Click), "live_handler".to_string());

        assert!(WidgetFactory::trigger_event(view_id, 9, EventType::Click).await);
        assert_eq!(
            calls.lock().unwrap().as_slice(),
            ["live_handler".to_string()],
            "派发应命中运行期改写后的最新路由（`trigger_event` 与 `dispatch_event` 同径）"
        );

        unregister(view_id);
    }

    /// 进程内注入出口端到端：按 DSL `id:` 注入 `@click` 应命中该件已注册
    /// 的 handler，且与鼠标路径共用**同一个** `dispatch_event` 入口（因此限流 / 收尾回灌 /
    /// 补投重绘全同）。不依赖系统输入队列 ⇒ 后台 / 无头环境下也能跑界面回归。
    ///
    /// 钉住三条口径：① DSL id 寻址与全局 api 门面同一套换算；②「件存在但该事件未接线」与
    ///「id 不存在」都回 `false` 且不跑任何回调；③ 数值 id 版门面走的是同一条派发链。
    #[tokio::test]
    async fn trigger_event_by_dsl_id_injects_without_the_input_queue() {
        use crate::component::widget::label::Label;
        use crate::component::widget::widget_trait::Widget;

        let routes = [(31, EventType::Click, "on_go"), (32, EventType::Change, "on_rename")];
        let (view_id, calls) = register_spy("ui/__test_inject_by_dsl", &routes);
        // 给该视图注册表放两个带 DSL id 的主表件：寻址只认 registry 索引，与组件类型无关
        if let Some(reg) = WidgetFactory::get_widget_registry_sync(view_id) {
            let mut reg = reg.lock().unwrap();
            reg.insert(31, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "去")) as Box<dyn Widget>)));
            reg.register_dsl_id("go_btn", 31);
            reg.insert(32, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "名")) as Box<dyn Widget>)));
            reg.register_dsl_id("name_input", 32);
        }

        assert_eq!(crate::common::global_api::widget_id_by_dsl_id(view_id, "go_btn"), Some(31));
        assert_eq!(WidgetFactory::dsl_widget_id(u64::MAX, "go_btn"), None, "视图不存在只落空，不得 panic");

        // 命中：DSL id → 数值 id → 路由 → 回调
        assert!(
            crate::common::global_api::trigger_widget_event_by_id(view_id, "go_btn", EventType::Click).await,
            "已接线的 @click 应被进程内注入命中"
        );
        assert_eq!(calls.lock().unwrap().as_slice(), ["on_go".to_string()]);

        // 该件存在但这一事件没接线 → false（与真实鼠标同语义：没写 @click 就不会跑回调）
        assert!(!WidgetFactory::trigger_event_by_dsl_id(view_id, "name_input", EventType::Click).await);
        // id 不存在 → false
        assert!(!WidgetFactory::trigger_event_by_dsl_id(view_id, "absent_btn", EventType::Click).await);
        assert_eq!(calls.lock().unwrap().len(), 1, "两次未命中都不得产生任何回调调用");

        // 数值 id 版门面：同一条派发入口，供已把 id 存下来的调用方复用
        assert!(crate::common::global_api::trigger_widget_event(view_id, 32, EventType::Change).await);
        assert_eq!(calls.lock().unwrap().as_slice(), ["on_go".to_string(), "on_rename".to_string()]);

        unregister(view_id);
    }

    /// `event.value` 兜底路由（List/Dialog 子件把 handler 名放在 value 里冒泡）与
    /// 「查无路由返回 false」两条边界语义须与改造前逐行一致。
    #[tokio::test]
    async fn dispatch_event_keeps_value_fallback_and_miss_semantics() {
        let (view_id, calls) = register_spy("ui/__test_dispatch_value_fallback", &[]);

        let mut via_value = Event::new(EventType::Click, 11);
        via_value.value = Some(huiyu_gui_common::Value::String("value_routed".to_string()));
        assert!(WidgetFactory::dispatch_event(view_id, via_value).await, "value 兜底路由应命中");
        assert_eq!(calls.lock().unwrap().as_slice(), ["value_routed".to_string()]);

        // 未注册且无 value 兜底 → false（调用方据此决定是否继续冒泡）。
        assert!(!WidgetFactory::dispatch_event(view_id, Event::new(EventType::Click, 12)).await);
        // 视图本身不存在 → 同样 false，不得 panic。
        assert!(!WidgetFactory::dispatch_event(u64::MAX, Event::new(EventType::Click, 12)).await);
        assert_eq!(calls.lock().unwrap().len(), 1, "未命中的派发不应产生任何回调调用");

        unregister(view_id);
    }

    /// 三级回落的两条硬口径：
    /// 1. 路由已命中 handler 名、宿主视图**自己没实现**它 ⇒ 回落到进程级共享实现（`Include`
    /// 片段因此能自带逻辑，宿主不必逐页抄一份同名转发壳）——而且**不得**再进宿主兜底臂；
    /// 2. 宿主自己实现了同名方法 ⇒ **宿主优先**，共享实现不得劫持（既定口径）。
    ///
    /// 不验共享表本身的读写（那只是 `HashMap`），只验「谁被调用」这个派发结论。
    #[tokio::test]
    async fn unclaimed_handler_falls_back_to_shared_callback_while_host_keeps_priority() {
        use crate::event::callback::{register_global_callback_fn, unregister_global_callback};

        let hits: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        {
            let hits = hits.clone();
            register_global_callback_fn("mc_shared_close", move |view, event| {
                // 入参给的就是宿主视图本身：共享实现应能读写它（这里只读名字，证明拿到了宿主）。
                hits.lock()
                    .unwrap()
                    .push(format!("shared:{}@{}", event.widget_id, view.get_ui_name()));
            });
        }

        // ① 宿主一个 `#[callback]` 都没实现（claims 为空）⇒ 应落到共享表。
        let (view_id, calls) =
            register_spy("ui/__test_shared_cb_fallback", &[(41, EventType::Click, "mc_shared_close")]);
        assert!(
            WidgetFactory::trigger_event(view_id, 41, EventType::Click).await,
            "路由已命中名字，派发应报『已受理』（不能因宿主没实现就当未命中去冒泡）"
        );
        assert_eq!(
            hits.lock().unwrap().as_slice(),
            [format!("shared:41@{}", "ui/__test_shared_cb_fallback")],
            "宿主未认领的名字应由共享实现接走"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "共享实现已命中，不该再走宿主的 `handle_callback` 兜底臂"
        );
        unregister(view_id);

        // ② 同一个名字，宿主自己认领了 ⇒ 宿主优先，共享表不得插手。
        let (host_id, host_calls) = register_spy_claims(
            "ui/__test_shared_cb_host_wins",
            &[(42, EventType::Click, "mc_shared_close")],
            vec!["mc_shared_close".to_string()],
        );
        assert!(WidgetFactory::trigger_event(host_id, 42, EventType::Click).await);
        assert_eq!(
            host_calls.lock().unwrap().as_slice(),
            ["mc_shared_close".to_string()],
            "宿主自己实现了同名 `#[callback]` 就必须走宿主"
        );
        assert_eq!(hits.lock().unwrap().len(), 1, "宿主优先时共享实现不得被重复调用");
        unregister(host_id);

        // 拆除现场：本表是进程级单例，残留会影响同进程其他测试与 `global_callback_count` 读数。
        assert!(unregister_global_callback("mc_shared_close"));
        assert!(!unregister_global_callback("mc_shared_close"), "重复撤销应报 false");
    }

    /// E3 门面透传落地：`global_api::set_widget_stop_propagation` 应写进**该视图**注册表的阻断配置，
    /// `clear` 撤销——证明门面只做透传、与 DSL 折叠同一 `stop_propagation_config`（判据唯一）。
    #[test]
    fn global_api_stop_facade_reaches_view_registry() {
        let (view_id, _calls) = register_spy("ui/__test_global_stop_facade", &[]);
        if let Some(reg) = WidgetFactory::get_widget_registry_sync(view_id) {
            reg.lock().unwrap().set_parent(501, 500);
        }
        crate::common::global_api::set_widget_stop_propagation(view_id, 501, &[EventType::Click]);
        if let Some(reg) = WidgetFactory::get_widget_registry_sync(view_id) {
            assert!(
                reg.lock().unwrap().is_stop_configured(501, EventType::Click),
                "global_api 预设应折叠进该视图注册表（与 DSL 同一配置）"
            );
        }
        crate::common::global_api::clear_widget_stop_propagation(view_id, 501);
        if let Some(reg) = WidgetFactory::get_widget_registry_sync(view_id) {
            assert!(
                !reg.lock().unwrap().is_stop_configured(501, EventType::Click),
                "clear 后该视图注册表应撤销阻断"
            );
        }
        unregister(view_id);
    }

    /// 量化守卫（默认 `#[ignore]`，手动跑：`cargo test -p huiyu-gui-core --release -- --ignored --nocapture`）：
    /// 造一个「12 视图 × 150 组件」的贴近真实编辑器规模的注册表，比较改造前后的单次派发前置成本——
    /// 旧：`VIEW_REGISTRY.read().clone()`（整表深拷贝）；新：[`WidgetFactory::callback_route`]（短读锁取两项）。
    #[tokio::test]
    #[ignore = "手动跑的量化基准，不是回归断言"]
    async fn bench_dispatch_prefix_cost() {
        const VIEWS: u64 = 12;
        const PER_VIEW: u64 = 150;
        const OLD_ROUNDS: u128 = 200;
        const NEW_ROUNDS: u128 = 20_000;

        let mut ids = Vec::new();
        for v in 0..VIEWS {
            let components: Vec<Component> = (0..PER_VIEW)
                .map(|i| {
                    let mut c = Component::new("Label".to_string());
                    c.id = v * 1000 + i;
                    c.attributes
                        .insert("text".to_string(), AttrValue::String(format!("视图 {v} 第 {i} 行文本")));
                    c.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
                    c
                })
                .collect();
            let layouts: Vec<LayoutResult> = (0..PER_VIEW)
                .map(|i| LayoutResult {
                    id: v * 1000 + i,
                    name: "Label".to_string(),
                    x: 0.0,
                    y: i as f32 * 24.0,
                    width: 800.0,
                    height: 24.0,
                    children: Vec::new(),
                })
                .collect();
            let info = ViewInfo::new(
                800_000 + v,
                "SpyView".to_string(),
                format!("ui/__test_bench_view_{v}"),
                components,
                layouts,
                Arc::new(Mutex::new(WidgetRegistry::new())),
            )
            // 让被探测的 (0, Click) 真正**命中**路由：命中路径才会 clone handler 名与 ViewRef，
            // 这才是改造后每个事件的真实前置成本（未命中的早返回会低估它）。
            .with_view_data(
                Some(Arc::new(AsyncMutex::new(Box::new(SpyView {
                    ui_name: format!("ui/__test_bench_view_{v}"),
                    calls: Arc::new(Mutex::new(Vec::new())),
                    claims: Vec::new(),
                }) as Box<dyn View>))),
                HashMap::from([((0u64, EventType::Click), "bench_handler".to_string())]),
                HashMap::new(),
                Vec::new(),
                HashMap::new(),
            );
            ids.push(VIEW_REGISTRY.write().unwrap().register(info));
        }
        let probe = Event::new(EventType::Click, 0);

        let t0 = crate::common::time_compat::Instant::now();
        for _ in 0..OLD_ROUNDS {
            let snapshot = VIEW_REGISTRY.read().unwrap().clone();
            std::hint::black_box(&snapshot);
        }
        let old_ns = t0.elapsed().as_nanos() / OLD_ROUNDS;

        let t1 = crate::common::time_compat::Instant::now();
        for _ in 0..NEW_ROUNDS {
            let route = WidgetFactory::callback_route(ids[0], &probe);
            std::hint::black_box(route);
        }
        let new_ns = t1.elapsed().as_nanos() / NEW_ROUNDS;

        for id in ids {
            unregister(id);
        }
        // 新路径只做「读锁 → 查一张 HashMap → 克隆一个 String + 一个 Arc」，与表内组件数无关。
        println!(
            "dispatch prefix: {} 视图 × {} 组件 → 旧(整表深拷贝)≈{:.0}us/事件, 新(短读锁快照)≈{:.2}us/事件",
            VIEWS, PER_VIEW, old_ns as f64 / 1000.0, new_ns as f64 / 1000.0
        );
    }
}
/// Phase 3 重入降级回归守卫（对应验收矩阵「回调内 await 框架服务不死锁 · 新增单测」）。
///
/// 锁死的行为：回调体里 `await` 一个需要**本视图** `view_ref` 锁的框架服务（夹具 ③ 号按钮那一行
/// `WidgetFactory::sync_view_data(view_id).await`）。改造前这一步与回调自己持有的锁构成环 ——
/// 单线程 Runtime 上再无别的执行者，回调永久 park、整个应用无响应且只能重启进程。
/// 现在它必须被识别为重入、转投 [`UiMessage::SyncViewData`](crate::event::UiMessage::SyncViewData)
/// 并**立即返回**（下帧生效）。
///
/// 判据用超时而非「跑完即通过」：降级若失效，本测试是**挂死**而不是失败，CI 上的表现会是整轮
/// 超时（难以定位），故这里显式套一层 timeout，把「死锁」折算成一条可读的断言失败。
#[cfg(test)]
mod callback_reentrancy_tests {
    use super::*;
    use crate::app::callback_pump::{
        defer_service_if_reentrant, CallbackScheduler, DeferredService, PendingCallback,
    };
    use std::time::Duration;

    /// 判据简写：本模块的旧测试只关心「回调上下文 + 数据回灌」那一支（前该函数只有一个
    /// 形态，带位改造后把它显式写成 `DataSync`，判据与语义逐字不变）。
    fn defer_if_reentrant(view_id: ViewId) -> bool {
        defer_service_if_reentrant(view_id, DeferredService::DataSync)
    }

    /// 回调体里直接 `await sync_view_data(自己)` 的视图（即「重入」本体）。
    struct ReentrantView {
        /// 本视图 id：注册前先算好，才能回调运行时知道自己在等谁的锁。
        self_id: ViewId,
        /// 记账：`sync_view_data` 返回后又跑到了这里 = 重入调用确实返回了。
        reached: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait]
    impl CallbackHandler for ReentrantView {
        async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
            // 被测调用：改造前这一行永不返回。
            match handler_name {
                // 入口 ①：回调内 `await sync_view_data(自己)`（历史事故原形，整应用永久卡死）。
                "boom" => WidgetFactory::sync_view_data(self.self_id).await,
                // 入口 ④（新增的字段级最小重放）：降级清单漏记它即退回同一类自死锁。
                "boom_min" => { let _ = WidgetFactory::apply_attr_bindings_min(self.self_id).await; }
                other => panic!("测试视图未注册处理器 {other}"),
            }
            self.reached.lock().unwrap().push(format!("after:{handler_name}"));
        }
    }

    #[async_trait]
    impl View for ReentrantView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ReentrantView"
        }
    }

    /// 注册一个重入视图，返回 (view_id, 记账本, view_ref)。
    fn register_reentrant(ui_name: &str) -> (ViewId, Arc<Mutex<Vec<String>>>, ViewRef) {
        let reached = Arc::new(Mutex::new(Vec::new()));
        let id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(ReentrantView {
                self_id: id,
                reached: reached.clone(),
            }) as Box<dyn View>,
        ));

        let mut callback_handlers = HashMap::new();
        callback_handlers.insert((1u64, EventType::Click), "boom".to_string());
        // 第四个入口（最小重放）走另一条事件，便于两条降级各自可测。
        callback_handlers.insert((1u64, EventType::Change), "boom_min".to_string());
        let info = ViewInfo::new(
            id,
            "ReentrantView".to_string(),
            ui_name.to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(WidgetRegistry::new())),
        )
        .with_view_data(Some(view_ref.clone()), callback_handlers, HashMap::new(), Vec::new(), HashMap::new());
        VIEW_REGISTRY.write().unwrap().register(info);
        (id, reached, view_ref)
    }

    fn unregister(view_id: ViewId) {
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 超时上限：足够慢的机器上跑完一次「拿锁 → 转投消息 → 返回」，又远短于 CI 的整体超时。
    const NO_DEADLOCK: Duration = Duration::from_secs(5);

    /// ③ 号按钮的核心断言：回调内 `await sync_view_data(自己)` 必须返回。
    #[tokio::test]
    async fn sync_view_data_inside_callback_is_deferred_instead_of_deadlocking() {
        let (view_id, reached, _view_ref) = register_reentrant("ui/__test_reentrant_sync");

        let done = tokio::time::timeout(NO_DEADLOCK, WidgetFactory::dispatch_event(
            view_id,
            Event::new(EventType::Click, 1),
        ))
        .await;

        assert!(done.is_ok(), "回调内 await sync_view_data 未返回：重入降级失效（自死锁回归）");
        assert!(done.unwrap(), "已注册的路由应派发命中");
        assert_eq!(
            reached.lock().unwrap().as_slice(),
            ["after:boom".to_string()],
            "重入调用返回后，回调体应继续跑到结尾（不是被跳过）"
        );

        unregister(view_id);
    }

    /// `apply_attr_bindings_min` 是**第四个**会锁视图的框架入口，必须与
    /// `sync_view_data` 同样在重入时转投消息并立即返回——漏记它，回调里 `await` 最小重放就
    /// 退回改造前的永久自锁。
    ///
    /// ⚠ 本条只钉「不卡死 + 回调体继续跑到结尾」这一族语义（与上面那条同构）；更硬的断言
    /// 「降级那一轮**不得写快照**」在 `min_replay_tests::min_replay_inside_callback_is_deferred`
    /// ——那里才有可观测的绑定表与 widget 终值。
    #[tokio::test]
    async fn apply_attr_bindings_min_inside_callback_is_deferred_too() {
        let (view_id, reached, _view_ref) = register_reentrant("ui/__test_reentrant_min");

        let done = tokio::time::timeout(NO_DEADLOCK, WidgetFactory::dispatch_event(
            view_id,
            Event::new(EventType::Change, 1),
        ))
        .await;

        assert!(done.is_ok(), "回调内 await apply_attr_bindings_min 未返回：第四个入口漏进降级清单（自死锁回归）");
        assert!(done.unwrap(), "已注册的路由应派发命中");
        assert_eq!(
            reached.lock().unwrap().as_slice(),
            ["after:boom_min".to_string()],
            "降级调用返回后，回调体应继续跑到结尾（不是被跳过）"
        );

        unregister(view_id);
    }

    /// 反向自检：重入判据**只**在「本任务正为该视图跑回调」时成立。
    ///
    /// 若这里也判为重入，泵侧与别的视图的正常同步会被无谓地推迟一帧 —— 等于把降级变成新的病。
    #[tokio::test]
    async fn reentrancy_guard_is_scoped_to_the_running_callbacks_view() {
        let (view_id, _reached, view_ref) = register_reentrant("ui/__test_reentrant_scope");
        let other = next_test_view_id();

        // 不在回调内：两个 id 都不该命中降级。
        assert!(!defer_if_reentrant(view_id), "泵侧调用不得被判为重入");
        assert!(!defer_if_reentrant(other), "别的视图的 id 不得被判为重入");

        // 在回调内（手动建立 task-local 作用域，等价于 invoke_callback 包住回调体那段）：
        // 只有本视图命中，别的视图仍不命中（跨视图并行时必须各判各的）。
        // 第二元素是「让出次数」，本测试不关心（另有专门测试覆盖，见下方 scoped 计数那条）。
        let ((hit_self, hit_other), _yields) = crate::app::callback_pump::scoped(view_id, async move {
            (defer_if_reentrant(view_id), defer_if_reentrant(other))
        })
        .await;
        assert!(hit_self, "回调内 await 自己视图的服务必须被判为重入并降级");
        assert!(!hit_other, "同一回调里去等**别的视图**的锁是合法的，不得降级");

        // 作用域结束后不得残留（task-local 随任务清理，绝不能漏到泵侧）。
        assert!(!defer_if_reentrant(view_id), "scoped 结束后判据必须复位");

        // 走一遍真实任务体也不得卡住（串行兜底路径：无 TaskOps 槽 → run_one 就地跑）。
        let item = PendingCallback {
            handler: "boom".to_string(),
            view_ref,
            event: Event::new(EventType::Click, 1),
            skip_data_sync: false,
        };
        tokio::time::timeout(NO_DEADLOCK, CallbackScheduler::run_one(view_id, item))
            .await
            .expect("兜底串行路径同样不得因重入而卡死");

        unregister(view_id);
    }

    /// 夹具：在 `on_update` 里请求本视图的回灌与绑定重放
    /// （业务把「刷一下自己」写进钩子是很自然的形态）。
    ///
    /// `clear_dirty` 的留痕是「本轮回灌**确实跑完**」的可观测证据：让路早退的那一轮到不了
    /// `sync_view_data_inner` 尾部那一行（见其注释口径），所以「有没有 clear」直接区分
    /// 「补做发生了」与「静默空操作」。
    struct HookView {
        self_id: ViewId,
        calls: Arc<Mutex<Vec<&'static str>>>,
    }

    #[async_trait]
    impl CallbackHandler for HookView {}

    #[async_trait]
    impl View for HookView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "HookView"
        }
        async fn on_update(&mut self) {
            self.calls.lock().unwrap().push("enter");
            WidgetFactory::sync_view_data(self.self_id).await;
            WidgetFactory::apply_attr_bindings(self.self_id).await;
            self.calls.lock().unwrap().push("after");
        }
        fn clear_dirty(&mut self) {
            self.calls.lock().unwrap().push("clear");
        }
    }

    /// 注册一个钩子会自我请求回灌的视图，返回 (view_id, 留痕本)。
    fn register_hook(ui_name: &str) -> (ViewId, Arc<Mutex<Vec<&'static str>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(HookView { self_id: id, calls: calls.clone() }) as Box<dyn View>,
        ));
        let info = ViewInfo::new(
            id,
            "HookView".to_string(),
            ui_name.to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(WidgetRegistry::new())),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), Vec::new(), HashMap::new());
        VIEW_REGISTRY.write().unwrap().register(info);
        (id, calls)
    }

    ///  主断言：`on_update` 里 `await sync_view_data(自己)` 不再空转。
    ///
    /// 顺序同样是判据：`clear` 必须排在 `after` **之后**——补做只能发生在钩子返回、guard 放手
    /// 之后；若排在之前，说明框架仍在钩子里去等自己那把锁（要么自锁、要么静默跳过）。
    #[tokio::test]
    async fn sync_requested_inside_on_update_is_replayed_after_the_hook() {
        let (view_id, calls) = register_hook("ui/__test_hook_sync");

        tokio::time::timeout(NO_DEADLOCK, WidgetFactory::on_dirty_update(view_id))
            .await
            .expect("钩子内的重入请求没返回：补做没有落在 guard 释放之后（自锁回归）");

        assert_eq!(
            calls.lock().unwrap().as_slice(),
            ["enter", "after", "clear"],
            "期望「钩子体跑完 → 框架就地补做回灌」：缺 `clear` = 静默空操作回归（ 的现场）"
        );

        unregister(view_id);
    }

    /// 反向守卫：**没有**请求过回灌的钩子不得被追加任何同步——否则等于给每个视图的
    /// `on_update` 之后硬塞一次全量回灌（那条「多回灌一轮」的代价被固化成常态）。
    #[tokio::test]
    async fn a_quiet_hook_triggers_no_extra_replay() {
        struct QuietHook(Arc<Mutex<Vec<&'static str>>>);
        #[async_trait]
        impl CallbackHandler for QuietHook {}
        #[async_trait]
        impl View for QuietHook {
            fn get_ui_content(&self) -> &str {
                ""
            }
            fn get_ui_name(&self) -> &str {
                "QuietHook"
            }
            async fn on_update(&mut self) {
                self.0.lock().unwrap().push("enter");
            }
            fn clear_dirty(&mut self) {
                self.0.lock().unwrap().push("clear");
            }
        }

        let calls = Arc::new(Mutex::new(Vec::new()));
        let id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(QuietHook(calls.clone())) as Box<dyn View>,
        ));
        let info = ViewInfo::new(
            id,
            "QuietHook".to_string(),
            "ui/__test_hook_quiet".to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(WidgetRegistry::new())),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), Vec::new(), HashMap::new());
        VIEW_REGISTRY.write().unwrap().register(info);

        tokio::time::timeout(NO_DEADLOCK, WidgetFactory::on_dirty_update(id))
            .await
            .expect("安静钩子不得卡住");
        assert_eq!(
            calls.lock().unwrap().as_slice(),
            ["enter"],
            "钩子没请求回灌 ⇒ 框架一律不得追加补做（零回归护栏）"
        );

        unregister(id);
    }

    /// 让出计数（慢回调护栏的唯一输入）：[`scoped`](crate::app::callback_pump::scoped) 必须
    /// 如实回报回调体让出过几次。
    ///
    /// 为什么这条值得单独测：护栏判据是「墙钟超阈 **且** 一次都没让出」。计数若恒为 0，
    /// `task::chunked`、await IO 这些**正当**的长任务会被误报成违规（日志刷屏、真问题被淹）；
    /// 反之若同步体也被计成让出，真正吃掉一帧的忙等就从此隐身。两个方向都会坏，且都得靠
    /// 这个计数器本身正确 —— 而它在真机日志里是看不出来的。
    #[tokio::test]
    async fn scoped_counts_yield_points_of_the_callback_body() {
        // 探针用的 view_id 只为建立 task-local 作用域，本测试不碰任何注册表。
        let probe = next_test_view_id();

        let ((), yields_sync) = crate::app::callback_pump::scoped(probe, async {}).await;
        assert_eq!(yields_sync, 0, "同步跑完的回调体不该被记成让出过");

        let ((), yields_after_sleep) = crate::app::callback_pump::scoped(probe, async {
            crate::common::task::sleep_ms(1).await;
        })
        .await;
        assert!(
            yields_after_sleep >= 1,
            "await 过定时器就必须至少让出一次，实测 {yields_after_sleep}"
        );

        // 分片工具（Web 侧唯一出路）必须被识别为「让出过」，否则它每跑一次就挨一条 warn。
        let ((), yields_chunked) = crate::app::callback_pump::scoped(probe, async {
            // 6 件 / 每片 2 件 → 3 片 → 片间让出 2 次。
            crate::common::task::chunked(6, 2, |_| {}).await;
        })
        .await;
        assert!(yields_chunked >= 2, "分片 3 片应有 ≥2 个让出点，实测 {yields_chunked}");
    }
}
///  组 **验收判据 3~7** 的无头门禁测试。
///
/// 与 `callback_reentrancy_tests` 的分工：那边只钉「不卡死」这一族语义；本模块要能同时观测
/// **倒排索引、求值快照、下发计数、widget 终值**四样东西，故自带一个字段表可寻址的视图替身
/// [`MapView`]，并让判据 3 的输入来自**生产端** [`WidgetFactory::build_widgets_recursive`]
/// ——手写一张绑定表去和派生索引比 = 与自己对齐，什么都没验到（判据 3 防的正是「登记点漏一处」）。
///
/// 测试与判据一一对应：
/// - `field_index_matches_the_produced_binding_tables` → 判据 3（索引双向包含 + 模板多字段全登记）
/// - `only_changed_fields_reach_their_own_widget` → 判据 4（最小性：没变的字段一次下发都不付）
/// - `min_replay_equals_full_replay_over_random_sequence` → 判据 5（等价性 200 步，防倒退主判据）
/// - `dirty_set_three_states_and_partial_sync` → 判据 6（三档的执行侧读数）
/// - `min_replay_inside_callback_is_deferred` → 判据 7（降级轮**不得写快照**）
#[cfg(test)]
mod min_replay_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use crate::component::widget::widget_trait::Widget;

    /// widget 初值哨兵：任何一次下发都会把它冲掉 ⇒ 「这一轮没推」在终值上可观测。
    const INIT: &str = "__INIT__";

    /// 字段表由测试与视图共享的视图替身。
    ///
    /// 为什么把字段表放在 `Arc<Mutex<..>>` 而不是让测试去 `view_ref.lock().await` 改字段：
    /// 改字段与被测行为（`lock_for_render` 的让路判据）会互相干扰——持锁写回等于亲手制造
    /// 「让路」这一档，读数就不再干净。测试只经共享表写、框架只经 `get_field` 读。
    struct MapView {
        fields: Arc<Mutex<HashMap<String, String>>>,
        ///  脏集协议的**参与开关**：`None` = 不参与（框架必须退回全量回灌）。
        dirty: Option<Vec<String>>,
        /// `clear_dirty` 的调用留痕（每次记下被清掉时的脏集长度）⇒ 「该清 / 不该清」可断言。
        cleared: Arc<Mutex<Vec<usize>>>,
        ///  指纹 diff 的注入表：`collection_diff` 原样交出、`commit_collection_snapshot`
        /// 清空并计数 ⇒ 「自动标脏并档 / 提交落点」可断言（宏视图里这两者由 `(len, 首行键)`
        /// 指纹与快照缓存决定，测试替身直接喂结果，语义等价）。
        auto: Arc<Mutex<Vec<String>>>,
        /// `commit_collection_snapshot` 的调用留痕。
        committed: Arc<Mutex<usize>>,
        ///  指纹名单（`collection_field_names` 读数）：框架用它裁决「是否存在名单外
        /// 绑定字段」，必须可与 `options_bindings` 独立设置。
        fp_names: &'static [&'static str],
    }

    #[async_trait]
    impl CallbackHandler for MapView {}

    #[async_trait]
    impl View for MapView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "MapView"
        }
        fn get_field(&self, name: &str) -> Option<String> {
            self.fields.lock().unwrap().get(name).cloned()
        }
        fn dirty_fields(&self) -> Option<&[String]> {
            self.dirty.as_deref()
        }
        fn clear_dirty(&mut self) {
            if let Some(d) = &mut self.dirty {
                self.cleared.lock().unwrap().push(d.len());
                d.clear();
            }
        }
        fn collection_field_names(&self) -> &'static [&'static str] {
            self.fp_names
        }
        fn collection_diff(&self) -> Vec<String> {
            self.auto.lock().unwrap().clone()
        }
        fn commit_collection_snapshot(&mut self) {
            *self.committed.lock().unwrap() += 1;
            self.auto.lock().unwrap().clear();
        }
    }

    /// 一个已注册的测试视图（句柄 + 自动反注册）。
    struct Fixture {
        view_id: ViewId,
        fields: Arc<Mutex<HashMap<String, String>>>,
        registry: Arc<Mutex<WidgetRegistry>>,
        cleared: Arc<Mutex<Vec<usize>>>,
    }

    impl Fixture {
        /// 改一个字段：下一次重放/回灌看到的就是新值。
        fn set(&self, name: &str, value: &str) {
            self.fields.lock().unwrap().insert(name.to_string(), value.to_string());
        }
        /// `clear_dirty` 留痕快照。
        fn cleared(&self) -> Vec<usize> {
            self.cleared.lock().unwrap().clone()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            // 反注册放在 Drop 而非测试末尾：断言失败时也不给全局表留垃圾视图
            // （id 段本身递增，不会串台，但残留视图会让 workspace 级测试的注册表统计漂移）。
            VIEW_REGISTRY.write().unwrap().unregister(self.view_id);
        }
    }

    /// 注册一个视图：`widgets` 里每个 id 建一个初值为哨兵的 Label。
    ///
    /// `attrs` / `layout` 的元素是 `(widget_id, 属性名, 绑定原文)`，原文按 `attr_bindings` 入表后的
    /// 三种形态直接写（裸字段名 / `{{…}}` / 含 `{{}}` 的模板串）；建表侧本身的正确性由判据 3 用
    /// 生产函数单独验，这里刻意不重复走一遍 DSL 解析（那需要真实 widget 与布局引擎）。
    fn register(
        widgets: &[u64],
        attrs: &[(u64, &str, &str)],
        layout: &[(u64, &str, &str)],
        fields: &[(&str, &str)],
        dirty: Option<Vec<String>>,
    ) -> Fixture {
        let mut registry = WidgetRegistry::new();
        for &id in widgets {
            registry.insert(id, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, INIT)) as Box<dyn Widget>)));
        }
        let widget_registry = Arc::new(Mutex::new(registry));

        let mut attr_map: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (wid, name, expr) in attrs {
            attr_map.entry(*wid).or_default().push((name.to_string(), expr.to_string()));
        }
        let mut layout_map: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (wid, name, expr) in layout {
            layout_map.entry(*wid).or_default().push((name.to_string(), expr.to_string()));
        }
        let field_map: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(
            fields.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        ));
        let cleared = Arc::new(Mutex::new(Vec::new()));

        let view_id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(MapView {
                fields: field_map.clone(),
                dirty,
                cleared: cleared.clone(),
                auto: Arc::new(Mutex::new(Vec::new())),
                committed: Arc::new(Mutex::new(0)),
                fp_names: &[],
            }) as Box<dyn View>,
        ));
        let info = ViewInfo::new(
            view_id,
            "MapView".to_string(),
            format!("ui/__test_min_replay_{view_id}"),
            Vec::new(),
            Vec::new(),
            widget_registry.clone(),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), Vec::new(), attr_map)
        .with_layout_bindings(layout_map);
        VIEW_REGISTRY.write().unwrap().register(info);

        Fixture { view_id, fields: field_map, registry: widget_registry, cleared }
    }

    /// 读某 widget 的 `text` 终值（判据 4/5/7 的唯一外部可观测量）。
    fn text_of(fx: &Fixture, widget_id: u64) -> String {
        let reg = fx.registry.lock().unwrap();
        let ptr = reg.get(widget_id).unwrap_or_else(|| panic!("widget {widget_id} 未建档"));
        let w = ptr.lock().unwrap();
        w.as_any()
            .downcast_ref::<Label>()
            .expect("测试件应为 Label")
            .text
            .clone()
    }

    /// 可复现的伪随机源（判据 5 的 200 步序列必须每次跑都一模一样，否则失败无法复现）。
    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *seed >> 33
    }

    /// **判据 3（索引一致性）**：`bound_scalar_fields` 与两张绑定表引用的字段集双向包含，
    /// 且**模板/表达式的多字段必须全登记**——漏登一个字段就是「改了字段画面不动」的静默 bug。
    #[test]
    fn field_index_matches_the_produced_binding_tables() {
        // DSL 原形：
        //   VLayout { Label text: {{a}}   Label text: {{a + b * 2}}
        //             Label text: `{{a}}/{{c}}`   Label width: {{a * 2}} }
        // 三形态各占一条，外加一条布局绑定（其字段也必须进索引，否则 B3 的门永远不开）。
        let mut l1 = Component::new("Label".to_string());
        l1.id = 2;
        l1.attributes.insert("text".to_string(), AttrValue::Interpolation("a".to_string()));
        let mut l2 = Component::new("Label".to_string());
        l2.id = 3;
        l2.attributes.insert("text".to_string(), AttrValue::Expression("a + b * 2".to_string()));
        let mut l3 = Component::new("Label".to_string());
        l3.id = 4;
        l3.attributes.insert("text".to_string(), AttrValue::Template("{{a}}/{{c}}".to_string()));
        let mut l4 = Component::new("Label".to_string());
        l4.id = 5;
        l4.attributes.insert("width".to_string(), AttrValue::Expression("a * 2".to_string()));
        let mut root = Component::new("VLayout".to_string());
        root.id = 1;
        root.children = vec![l1, l2, l3, l4];

        let leaf = |id: u64| LayoutResult {
            id,
            name: "Label".to_string(),
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 20.0,
            children: Vec::new(),
        };
        let mut root_layout = LayoutResult {
            id: 1,
            name: "VLayout".to_string(),
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 300.0,
            children: Vec::new(),
        };
        root_layout.children = vec![leaf(2), leaf(3), leaf(4), leaf(5)];

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[root], layout_results: &[root_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let mut info = ViewInfo::new(
            0,
            "MapView".to_string(),
            "ui/__test_index_consistency".to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(registry)),
        )
        .with_view_data(None, callback_handlers, bindings, options_bindings, attr_bindings)
        .with_layout_bindings(layout_bindings);
        assert!(!info.attr_index_ready, "新登记的视图必须处于索引失效态（建表推迟到第一次回放）");

        info.ensure_attr_index();

        // 期望字段集**手写**（而不是再调一次 bound_fields，那只会与实现自证）。
        let expect: HashSet<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(info.bound_scalar_fields, expect, "判据 3：索引键集必须恰好是这三条绑定引用的字段");
        let keys: HashSet<String> = info.field_attrs.keys().cloned().collect();
        assert_eq!(keys, expect, "bound_scalar_fields 必须与 field_attrs 键集一致（派生而非并列维护）");

        // 模板多字段全登记 + 表达式多字段全登记（漏一个即静默不推）。
        assert!(info.field_attrs.contains_key("c"), "模板 `{{a}}/{{c}}` 的第二个字段 c 必须登记");
        assert!(info.field_attrs.contains_key("b"), "表达式 `a + b * 2` 的第二个字段 b 必须登记");

        // a 被四条绑定引用（三条属性 + 一条布局）；布局那条只点亮 B3 的门，不走 set_widget_attr。
        let a_attrs = &info.field_attrs["a"];
        assert_eq!(a_attrs.len(), 4, "字段 a 的四条绑定应全部倒排到位，实际 {a_attrs:?}");
        let layout_hits: Vec<&BoundAttr> = a_attrs.iter().filter(|b| b.layout).collect();
        assert_eq!(layout_hits.len(), 1, "width 绑定须登记为 layout=true（② 的独立通道）");
        assert_eq!(layout_hits[0].widget_id, 5);
        assert_eq!(layout_hits[0].attr, "width");

        // 失效点必须同时清空快照：绑定集变了还沿用旧快照，新增的那条会被判成「字段没变」而永不推送。
        info.field_stamp.insert("a".to_string(), Some("9".to_string()));
        info.invalidate_attr_index();
        info.ensure_attr_index();
        assert!(info.field_stamp.is_empty(), "invalidate + 重建后求值快照必须整体作废");
        assert!(info.attr_index_ready, "重建后回到对齐态");
    }

    /// **判据 4（最小性）**：两 Label 分别绑 `a` / `b`，只改 `a` ⇒ `b` 对应 widget 的
    /// `set_attr` 调用计数必须为 0。
    #[tokio::test]
    async fn only_changed_fields_reach_their_own_widget() {
        let fx = register(&[1, 2], &[(1, "text", "a"), (2, "text", "b")], &[], &[("a", "A1"), ("b", "B1")], None);

        // 首轮没有任何快照 ⇒ 逐条都当「变过」推一次（这也是判据 5 等价性的地基）。
        let first = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert!(first.applied, "非回调、非让路时必须真的执行");
        assert_eq!(first.calls, 2, "首轮应等价于全量：两条绑定各推一次");
        assert_eq!(text_of(&fx, 1), "A1");
        assert_eq!(text_of(&fx, 2), "B1");

        // 只改 a：b 的绑定整条跳过 ⇒ 下发计数恰为 1（等价于「b 的 set_attr 计数为 0」）。
        fx.set("a", "A2");
        let second = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert_eq!(second.calls, 1, "判据 4：只改 a 就只推 a 的绑定，b 一次都不许下发");
        assert_eq!(text_of(&fx, 1), "A2");
        assert_eq!(text_of(&fx, 2), "B1", "b 的 widget 必须保持原值（没被碰过）");

        // 稳态：什么都不改 ⇒ 一条都不推（这正是每帧回调收尾被省下来的那笔成本）。
        let third = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert_eq!(third.calls, 0, "稳态下最小重放必须零下发");
        assert!(third.applied, "零下发也要是「真的跑完」，不是让路");
    }

    /// **判据 5（等价性，防倒退主判据）**：随机 200 步字段改写序列下，全量重放与最小重放产出的
    /// **全部绑定属性终值逐一相等**。
    ///
    /// 绑定集合刻意覆盖三形态 + 两条「求值失败」的负向条目：失败时两侧都必须**保持原值**，
    /// 这类不一致最容易写成「一侧清空、一侧保留」而长期无人发现。
    #[tokio::test]
    async fn min_replay_equals_full_replay_over_random_sequence() {
        let widgets = [11u64, 12, 13, 14, 15, 16];
        let attrs: &[(u64, &str, &str)] = &[
            (11, "text", "a"),                    // 形态 1：裸字段名
            (12, "text", "{{a * 2}}"),            // 形态 2：表达式（依赖 a）
            (13, "text", "{{a}} / {{b}}"),        // 形态 3：模板混排、**跨两个字段**
            (14, "text", "{{b - a}}"),            // 表达式同时依赖 a 与 b
            (15, "text", "no_such"),              // 负向：视图没这个字段 ⇒ 永不推送
            (16, "text", "{{a +}}"),              // 负向：语法错 ⇒ 出诊断、永不推送
        ];
        let fields = [("a", "1"), ("b", "2")];

        // 两个视图共用同一张绑定表、同一条字段值序列，唯一区别是收尾走哪条入口。
        let full_fx = register(&widgets, attrs, &[], &fields, None);
        let min_fx = register(&widgets, attrs, &[], &fields, None);

        let pool = ["0", "1", "7", "12", "3.5", "x"]; // 末项非数值 ⇒ 表达式求值失败，两侧须同样不动
        let mut seed = 0x2025_1125_u64;
        for step in 0..200usize {
            // 每步随机改写一个字段。
            let name = if lcg(&mut seed).is_multiple_of(2) { "a" } else { "b" };
            let value = pool[(lcg(&mut seed) as usize) % pool.len()];
            full_fx.set(name, value);
            min_fx.set(name, value);

            let full = WidgetFactory::apply_attr_bindings(full_fx.view_id).await;
            let min = WidgetFactory::apply_attr_bindings_min(min_fx.view_id).await;
            if step == 0 {
                // 非空断言：首轮四条可求值绑定都必须真的下发（否则下面的相等比较是空集上的自证）。
                assert_eq!(full.calls, 4, "首轮全量应推四条，实际 {full:?}");
                assert_eq!(min.calls, 4, "首轮最小重放必须等价于全量，实际 {min:?}");
            }
            assert!(min.applied, "第 {step} 步最小重放未执行（让路？）");

            for id in widgets {
                let a = text_of(&full_fx, id);
                let b = text_of(&min_fx, id);
                assert_eq!(a, b, "第 {step} 步（{name}={value}）后 widget {id} 终值分叉：全量 {a:?} vs 最小 {b:?}");
            }
        }

        // 负向条目的终局断言：求值失败绝不拿空串覆盖已有值（两侧同值已由上面循环钉住）。
        assert_eq!(text_of(&min_fx, 15), INIT, "缺字段的裸字段绑定必须保持原值");
        assert_eq!(text_of(&min_fx, 16), INIT, "语法错的表达式绑定必须保持原值，绝不下传空串");
        assert_ne!(text_of(&min_fx, 13), INIT, "模板绑定确实被推过（否则以上断言可能全是 INIT）");
    }

    /// **V1 对照档**：`HYGUI_REPLAY_STRICT` 的 `strict` 入参只许改变**成本**，不许改变**终值**。
    ///
    /// 为什么单独立一条而不靠判据 5 覆盖：判据 5 比的是两条**函数**（`apply_attr_bindings` vs
    /// `_min`），而 V1 要拿它当「同一 exe 里交叉跑两档」的测量档，量的是 `apply_callback_replay`
    /// 这个**分派点**——分派错了（例如 strict 档误走了门、或 `changed_layout` 填反）判据 5 看不见。
    /// 附带钉住两件事：① strict 档的下发数必须**恒等于**可求值绑定条数（否则 after 的「快」可能
    /// 只是少推了东西）；② 门关时两档的计时读数恒 0（kill-switch 不得在仪表之外引入开销）。
    #[tokio::test]
    async fn strict_replay_stage_matches_min_replay_end_state() {
        let widgets = [21u64, 22, 23, 24, 25];
        let attrs: &[(u64, &str, &str)] = &[
            (21, "text", "a"),            // 形态 1：裸字段名，只依赖 a
            (22, "text", "{{a + b}}"),    // 形态 2：表达式，跨两个字段
            (23, "text", "{{b}}/{{a}}"),  // 形态 3：模板混排，跨两个字段
            (24, "text", "no_such"),      // 负向：视图没这个字段 ⇒ 两档都必须保持原值
            (25, "text", "b"),            // 只依赖 b 的绑定 ⇒ 改 a 时它就是被省下来的那一条
        ];
        let fields = [("a", "1"), ("b", "2")];
        let strict_fx = register(&widgets, attrs, &[], &fields, None);
        let min_fx = register(&widgets, attrs, &[], &fields, None);

        // 池内只放数值：非数值会让 `a + b` 求值失败而**少推一条**，那条负向路径已由判据 5 覆盖，
        // 在此只会把「两档各推几条」的期望复杂化，故本测用 24（缺字段）保留一条负向即可。
        let pool = ["0", "5", "9"];
        // 每轮必须真的把字段改成一个**新值**：写回同值 ⇒ 该字段「没变」，最小档会零下发，
        // 下面的期望计数就错了（判据 4 已单独覆盖「同值不推」这一档，此处不重复掺进来）。
        let mut prev = [("a".to_string(), "1".to_string()), ("b".to_string(), "2".to_string())];
        let mut seed = 0x2026_1111_u64;
        for step in 0..60usize {
            let name = if lcg(&mut seed).is_multiple_of(2) { "a" } else { "b" };
            let old = prev.iter_mut().find(|(k, _)| k == name).unwrap();
            let mut idx = (lcg(&mut seed) as usize) % pool.len();
            if pool[idx] == old.1 {
                idx = (idx + 1) % pool.len();
            }
            let value = pool[idx];
            old.1 = value.to_string();
            strict_fx.set(name, value);
            min_fx.set(name, value);

            let (strict, s_attr, s_layout) = WidgetFactory::apply_callback_replay(strict_fx.view_id, true).await;
            let (min, m_attr, m_layout) = WidgetFactory::apply_callback_replay(min_fx.view_id, false).await;

            // 全量档每轮都推满四条可求值绑定（第五条缺字段 ⇒ 两侧都不推）。
            assert_eq!(strict.calls, 4, "第 {step} 步 strict 档应等价于全量下发，实际 {strict:?}");
            assert!(
                strict.applied && strict.changed_layout,
                "strict 档不做「有没有变」的判定 ⇒ 两个布尔必须恒真，实际 {strict:?}"
            );
            if step == 0 {
                // 首轮无快照 ⇒ 最小档必须等价于全量（判据 5 的地基，也是「首帧不错」的前提）。
                assert_eq!(min.calls, 4, "第 0 步最小档应整表推一次，实际 {min:?}");
            } else {
                // 只改一个字段 ⇒ 另一个字段独占的那条绑定（21 或 25）必须被整条省下。
                assert_eq!(
                    min.calls, 3,
                    "第 {step} 步只改 {name}，另一字段独占的绑定应零下发（降幅正是 V1 要量的那笔）"
                );
                assert!(min.calls < strict.calls, "两档成本未分叉 ⇒ V1 量不到降幅，实际 {min:?}");
            }

            for id in widgets {
                assert_eq!(
                    text_of(&strict_fx, id),
                    text_of(&min_fx, id),
                    "第 {step} 步（{name}={value}）两档终值分叉：widget {id}"
                );
            }

            // 门关 ⇒ 两档计时恒 0；门开（`HYGUI_PERF=1` 下跑测试）时不断言，避免依赖机器速度。
            if !crate::common::perf::enabled() {
                assert_eq!((s_attr, s_layout, m_attr, m_layout), (0, 0, 0, 0), "门关不得产生任何计时");
            }
        }
        assert_eq!(text_of(&min_fx, 24), INIT, "缺字段的绑定在两档下都必须保持原值");
        assert_ne!(text_of(&min_fx, 23), INIT, "模板绑定确实被推过（否则上面的相等断言全是空集自证）");
    }

    /// **降级粒度定案 A（2026-11-13 用户拍板：属性级冻结）**：混排模板里**任一**标记求值失败
    /// ⇒ **整个属性保持原值**，绝不下发「其余标记已刷新、失败标记是空洞」的半旧文本。
    ///
    /// 为何要单独立一条而不靠判据 5：判据 5 比的是「两条函数终值相等」，两侧同样冻结 ⇒ 它只能
    /// 保证**不漂移**，保证不了**冻结粒度**。粒度是能被单方面改掉的语义（V3 实机正是发现三层
    /// 口径不一致才拍板），故必须有一条直接拿「整串旧 vs 带洞下发」当断言对象的门禁。
    ///
    /// 三条绑定各自代一种形态，一次跑清三个判点：
    /// - 31 混排模板（一好一坏）⇒ 整条不动（定案 A 的本体）；
    /// - 32 整值表达式 ⇒ 整条不动（与 A5 既有口径同一条，不新增行为）；
    /// - 33 模板但只有纯字段（其中一个缺值）⇒ **照常刷新**：缺值不算失败，不得被误扇进冻结。
    #[tokio::test]
    async fn template_eval_failure_freezes_the_whole_attribute() {
        let fx = register(
            &[31, 32, 33],
            &[
                (31, "text", "共 {{total}} 项 · 已用 {{round(used / total * 100)}}%"),
                (32, "text", "{{used / total}}"),
                (33, "text", "[{{total}}/{{no_such}}]"),
            ],
            &[],
            &[("total", "20"), ("used", "6")],
            None,
        );

        // 首轮全部可求值：三条都推一次。
        let first = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert!(first.applied, "首轮必须真的执行");
        assert_eq!(first.calls, 3, "首轮三条绑定都应下发，实际 {first:?}");
        let ok_31 = text_of(&fx, 31);
        assert_eq!(ok_31, "共 20 项 · 已用 30%", "先确认整句确实推上去过（否则下面的「不变」是空集自证）");
        let ok_32 = text_of(&fx, 32);
        assert_ne!(ok_32, INIT, "整值表达式首轮应正常下发");
        assert_eq!(text_of(&fx, 33), "[20/]", "纯字段缺值出空串但不算失败 ⇒ 整句照常下发");

        // total 置 0 ⇒ 31 的第二个标记除零、32 整值失败；33 只引用纯字段，仍应刷新。
        fx.set("total", "0");
        let second = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert!(second.applied);
        assert_eq!(
            second.calls, 1,
            "定案 A：失败的两条不得产生任何 set_widget_attr（带洞文本不能下屏），实际 {second:?}"
        );
        assert_eq!(text_of(&fx, 31), ok_31, "定案 A：模板里任一标记失败 ⇒ 整属性保持原值，不下带洞文本");
        assert_eq!(text_of(&fx, 32), ok_32, "整值表达式失败同样整条不动");
        assert_eq!(text_of(&fx, 33), "[0/]", "未失败的模板不得被连带冻结（缺值 ≠ 失败）");

        // 反向确认：冻结发生在**下发口**而不是解释器里——库层仍会合成出带空洞的串。
        // 这条把「为何需要单独的粒度门禁」写在代码里：拿 render_template 的输出直接上屏就错。
        const SRC: &str = "共 {{total}} 项 · {{used / total}}";
        let (composed, had_diag) = {
            // 字段表的守卫不能跨过下面的求值调用：MapView::get_field 锁的是同一张表，
            // 持着它再叫 get_field 就是自锁。
            let fields = fx.fields.lock().unwrap();
            let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
            let (s, d) = huiyu_gui_ui::tree::interp::render_template(SRC, &get);
            (s, d.is_some())
        };
        assert!(had_diag, "除零应回报诊断");
        assert_eq!(composed, "共 0 项 · ", "库层只负责合成：失败标记在串里留空洞");
        let view: Box<dyn View> = Box::new(MapView {
            fields: fx.fields.clone(),
            dirty: None,
            cleared: Arc::new(Mutex::new(Vec::new())),
            auto: Arc::new(Mutex::new(Vec::new())),
            committed: Arc::new(Mutex::new(0)),
            fp_names: &[],
        });
        assert_eq!(
            WidgetFactory::eval_binding_expr(&*view, SRC),
            None,
            "下发口按定案 A 冻成整条不动（同一段原文：库层合成出带洞串，下发层回 None）"
        );

        // 恢复可用值后必须重新推得动（冻结不得把绑定烧死：快照记的是字段值，不是推送成败）。
        fx.set("total", "8");
        let third = WidgetFactory::apply_attr_bindings_min(fx.view_id).await;
        assert_eq!(third.calls, 3, "恢复后三条都应重新下发（含未失败的 33），实际 {third:?}");
        assert_eq!(text_of(&fx, 31), "共 8 项 · 已用 75%", "求值恢复后整句必须跟上，不得永久停在旧值");
    }

    /// **判据 6（三档交叉）的执行侧读数**：`view_dirty_fields` 的三态必须严格区分
    /// 「未参与（未知）」与「参与且无脏字段」，且脏集只在**真的回灌过**之后才清。
    ///
    /// 档位决策本身（`None ⇒ 全量`、`空 ⇒ 跳过`、`非空 ⇒ 只回灌名单`）由
    /// `callback_pump::view_sync_plan_covers_the_three_tiers_and_strict_fallback` 直喂参数覆盖；
    /// 本条补的是它够不着的那一半：`sync_view_data*` 到底清不清脏集。
    #[tokio::test]
    async fn dirty_set_three_states_and_partial_sync() {
        let widgets = [1u64];
        let attrs: &[(u64, &str, &str)] = &[(1, "text", "a")];
        let fields = [("a", "1")];

        // 态 1：不参与协议（存量视图 / 手写 impl View）⇒ 读数必须是 `None`（**未知**），不是空集。
        let plain = register(&widgets, attrs, &[], &fields, None);
        assert_eq!(WidgetFactory::view_dirty_fields(plain.view_id), None, "未参与协议 ⇒ 未知");

        // 态 2：参与且无脏字段 ⇒ `Some(空)`，与态 1 绝不能混同（混同即跳过整轮 = 静默丢数据）。
        let idle = register(&widgets, attrs, &[], &fields, Some(Vec::new()));
        assert_eq!(WidgetFactory::view_dirty_fields(idle.view_id), Some(Vec::new()), "参与且无脏字段");

        // 态 3：参与且有脏字段 ⇒ 名单原样读出。
        let rows = register(&widgets, attrs, &[], &fields, Some(vec!["rows".to_string()]));
        assert_eq!(
            WidgetFactory::view_dirty_fields(rows.view_id),
            Some(vec!["rows".to_string()]),
            "脏集必须原样搬运"
        );

        // 空名单入口：`sync_view_data_for` 直接返回 ⇒ **不得**清脏集（清了就是把「没回灌」固化成
        // 「已回灌」，那笔改动会永久丢失）。
        WidgetFactory::sync_view_data_for(rows.view_id, &[]).await;
        assert!(rows.cleared().is_empty(), "空脏集路径整轮跳过，绝不该触达 clear_dirty");
        assert_eq!(
            WidgetFactory::view_dirty_fields(rows.view_id),
            Some(vec!["rows".to_string()]),
            "跳过后脏集必须原样留着，等下一次真的回灌"
        );

        // 非空名单入口：跑完必须清（否则脏集只增不减，B4 的节流退化成永远全量）。
        WidgetFactory::sync_view_data_for(rows.view_id, &[("rows".to_string())]).await;
        assert_eq!(rows.cleared().as_slice(), &[1usize], "回灌做完应当清一次，且清的是那 1 个脏字段");
        assert_eq!(WidgetFactory::view_dirty_fields(rows.view_id), Some(Vec::new()), "清完回到空脏集态");

        // 全量入口同样要清（`HYGUI_SYNC_STRICT=1` 走的就是这条路，两档不能留下不同的脏集状态）。
        WidgetFactory::sync_view_data(idle.view_id).await;
        assert_eq!(idle.cleared().as_slice(), &[0usize], "全量回灌也应清一次脏集（本次长度为 0）");
    }

    ///  专用：带**自动标脏注入面**的视图（指纹 diff 结果 / 名单 / 提交留痕），自动反注册。
    struct DiffFixture {
        view_id: ViewId,
        committed: Arc<Mutex<usize>>,
    }

    impl DiffFixture {
        fn committed(&self) -> usize {
            *self.committed.lock().unwrap()
        }
    }

    impl Drop for DiffFixture {
        fn drop(&mut self) {
            VIEW_REGISTRY.write().unwrap().unregister(self.view_id);
        }
    }

    /// 注册一个  自动标脏视图：`dirty` = 手动脏集三态（与 [`register`] 同形）；`auto` =
    /// 指纹 diff 报出的变化字段；`fp_names` = 指纹名单（`collection_field_names` 读数）；
    /// `bound` = 该视图的数据绑定字段名单。§19 根治后这三者只用于构造视图，
    /// 未参与协议（`dirty = None`）时并档恒为全量，不再按 `fp_names` / `bound` 裁决升档。
    /// `widget_registry` 留空：sync 里各 `set_*_data` 都不命中，debug 日志后正常收尾，
    /// 恰好还能验证「commit 落在回灌完成点」不依赖组件存在。
    fn register_diff(
        dirty: Option<&[&str]>,
        auto: &[&str],
        fp_names: &'static [&'static str],
        bound: &[&str],
    ) -> DiffFixture {
        let auto_state: Arc<Mutex<Vec<String>>> =
            Arc::new(Mutex::new(auto.iter().map(|s| s.to_string()).collect()));
        let committed = Arc::new(Mutex::new(0usize));
        let options_bindings: Vec<(String, u64)> =
            bound.iter().map(|f| (f.to_string(), 1u64)).collect();

        let view_id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(MapView {
                fields: Arc::new(Mutex::new(HashMap::new())),
                dirty: dirty.map(|d| d.iter().map(|s| s.to_string()).collect()),
                cleared: Arc::new(Mutex::new(Vec::new())),
                auto: auto_state,
                committed: committed.clone(),
                fp_names,
            }) as Box<dyn View>,
        ));
        let info = ViewInfo::new(
            view_id,
            "MapView".to_string(),
            format!("ui/__test_auto_dirty_{view_id}"),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(WidgetRegistry::new())),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), options_bindings, HashMap::new());
        VIEW_REGISTRY.write().unwrap().register(info);

        DiffFixture { view_id, committed }
    }

    /// **集合自动标脏的执行侧读数**：`view_dirty_fields` 的并档，
    /// 以及 `commit_collection_snapshot` 的落点（只有真的回灌做完才推进快照）。
    /// 并档规则本身由 `callback_pump::collection_diff_merge_never_introduces_silence` 直喂
    /// 参数覆盖；本条钉的是接线：三态读数从注册表走出来、commit 挂在 `clear_dirty` 同一位置。
    #[tokio::test]
    async fn auto_dirty_fingerprint_never_narrows_unparticipating_and_commits_at_the_right_spots() {
        // §19 根治：未参与协议 + 指纹报了变化 ⇒ 仍然全量（None），绝不升成 Only(auto)。
        // 等长就地改指纹看不见，收窄会静默跳过那几张表。
        let a = register_diff(None, &["rows"], &["rows"], &["rows"]);
        assert_eq!(
            WidgetFactory::view_dirty_fields(a.view_id),
            None,
            "未参与协议的视图即使指纹有变也必须全量回灌（§19）"
        );

        // 未参与视图永不产生 Skip：回灌做完 + 快照提交后 diff 变空 ⇒ 读数仍是 `None`（全量）。
        WidgetFactory::sync_view_data(a.view_id).await;
        assert_eq!(a.committed(), 1, "回灌确实做完 ⇒ 提交一次指纹快照");
        assert_eq!(
            WidgetFactory::view_dirty_fields(a.view_id),
            None,
            "快照提交后 diff 为空 ⇒ 仍是「未知 ⇒ 全量」，任何情况都不该 Skip"
        );

        // 名单外绑定字段（非 Vec 的 `tree_data`）⇒ 与全体未参与视图同口径，一律全量。
        let b = register_diff(None, &["rows"], &["rows"], &["rows", "tree_data"]);
        assert_eq!(
            WidgetFactory::view_dirty_fields(b.view_id),
            None,
            "自动标脏不得收窄未参与视图的回灌范围"
        );

        // 手动参与者：auto 作并集补漏，手动名单在前（并档规则 1 的接线面）。
        let c = register_diff(Some(&["rows"]), &["dept_options"], &["rows", "dept_options"], &["rows", "dept_options"]);
        assert_eq!(
            WidgetFactory::view_dirty_fields(c.view_id),
            Some(vec!["rows".to_string(), "dept_options".to_string()]),
            "手动脏集与自动标脏并集构成本轮回灌名单（节流收益只留给手动参与者）"
        );

        // 空名单入口（Skip 档）不得 commit：快照推进只认可真的做过回灌，diff 差异必须留给下一轮。
        let d = register_diff(None, &["rows"], &["rows"], &["rows"]);
        WidgetFactory::sync_view_data_for(d.view_id, &[]).await;
        assert_eq!(d.committed(), 0, "整轮跳过回灌 ⇒ 不推进快照，指纹差异不得被无声消耗");
    }

    /// **判据 7（重入）的硬断言**：回调内 `await apply_attr_bindings_min(自己)` 必须转投消息并
    /// 立即返回，而且**绝不写求值快照**——写了快照就等于把「这一轮没推」固化成「已推」，
    /// 该字段此后的改动会永久静默丢失。
    #[tokio::test]
    async fn min_replay_inside_callback_is_deferred() {
        let fx = register(&[1, 2], &[(1, "text", "a"), (2, "text", "b")], &[], &[("a", "A1"), ("b", "B1")], None);
        let view_id = fx.view_id;

        // 先正常跑一轮建立快照（首轮 = 全量，两条都推）。
        let warm = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(warm.calls, 2, "预热轮应等价全量");

        // 改字段后，在「本任务正在为该视图跑回调」的作用域里调用最小重放：必须降级。
        fx.set("a", "A9");
        let (replay, _yields) =
            crate::app::callback_pump::scoped(view_id, WidgetFactory::apply_attr_bindings_min(view_id)).await;
        assert!(!replay.applied, "降级轮不得声称自己推过");
        assert_eq!(replay.calls, 0, "降级轮一条都不许下发");
        assert_eq!(text_of(&fx, 1), "A1", "降级轮的字段改动不该在这一帧生效（语义为「下帧生效」）");

        // 关键反向断言：降级轮没写快照 ⇒ 下一轮正常回放必须把 a 补推回来。
        let after = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(after.calls, 1, "若降级轮写了快照，这里会是 0（字段改动被永久丢弃）");
        assert_eq!(text_of(&fx, 1), "A9", "补推后终值必须追上模型");
    }

    /// 建一个「一个 `Input`(101) 绑 `meeting_id` + 一个 `Label`(102) 绑 `status`」的视图。
    ///
    /// 与 [`register`] 的分工：`register` 只建 Label，够不到 `Input::set_attr` 的三条早退与
    /// 编辑态护栏；`advice §8.1` 的判据必须在真实 `Input` 上验。
    type InputTestHarness = (ViewId, Arc<Mutex<WidgetRegistry>>, Arc<Mutex<HashMap<String, String>>>);

    fn register_input_fixture(
        text: &str,
    ) -> InputTestHarness {
        use crate::component::widget::input::Input;
        let mut registry = WidgetRegistry::new();
        let mut inp = Input::new();
        inp.set_text(text);
        registry.insert(101, Arc::new(Mutex::new(Box::new(inp) as Box<dyn Widget>)));
        registry.insert(102, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, INIT)) as Box<dyn Widget>)));
        let widget_registry = Arc::new(Mutex::new(registry));

        let mut attr_map: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        attr_map.entry(101).or_default().push(("text".to_string(), "meeting_id".to_string()));
        attr_map.entry(102).or_default().push(("text".to_string(), "status".to_string()));

        let field_map: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(
            [("meeting_id".to_string(), text.to_string()), ("status".to_string(), "idle".to_string())]
                .into_iter()
                .collect(),
        ));
        let view_id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(MapView {
                fields: field_map.clone(),
                dirty: None,
                cleared: Arc::new(Mutex::new(Vec::new())),
                auto: Arc::new(Mutex::new(Vec::new())),
                committed: Arc::new(Mutex::new(0)),
                fp_names: &[],
            }) as Box<dyn View>,
        ));
        let info = ViewInfo::new(
            view_id,
            "MapView".to_string(),
            format!("ui/__test_input_{view_id}"),
            Vec::new(),
            Vec::new(),
            widget_registry.clone(),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), Vec::new(), attr_map);
        VIEW_REGISTRY.write().unwrap().register(info);
        (view_id, widget_registry, field_map)
    }

    /// 改/读 fixture 里那个 `Input`(101)。
    fn with_input<R>(
        reg: &Arc<Mutex<WidgetRegistry>>,
        f: impl FnOnce(&mut crate::component::widget::input::Input) -> R,
    ) -> R {
        let reg = reg.lock().unwrap();
        let ptr = reg.get(101).unwrap();
        let mut w = ptr.lock().unwrap();
        let inp = w
            .as_any_mut()
            .downcast_mut::<crate::component::widget::input::Input>()
            .expect("101 应为 Input");
        f(inp)
    }

    fn input_text(reg: &Arc<Mutex<WidgetRegistry>>) -> String {
        with_input(reg, |i| i.text.clone())
    }

    /// **advice §8.1 回归①**：`Input` 的 `text: {{field}}` 与 `Label` 走**同一条**下发路——
    /// 回调改字段后，最小重放必须把新值送进框里。
    ///
    /// 这条先钉住「框架的重放路径本身不排斥 Input」这一事实（现实中「框不变而 Label 变」的病例，
    /// 病因不在推不推，而在两条：护栏拒收被记成已送达，以及未编辑的框反盖新模型——见后两条回归）。
    #[tokio::test]
    async fn input_text_binding_follows_model_like_label() {
        let (view_id, reg, fields) = register_input_fixture("824117093");
        let first = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(first.calls, 2, "首轮 = 全量口径，两条都推");
        assert_eq!(input_text(&reg), "824117093");

        fields.lock().unwrap().insert("meeting_id".to_string(), "658627924".to_string());
        fields.lock().unwrap().insert("status".to_string(), "created 658627924".to_string());
        let second = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(second.calls, 2);
        assert_eq!(second.refused, 0);
        assert_eq!(input_text(&reg), "658627924", "框必须与 Label 同轮追上模型");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// **advice §8.1 回归②**：被编辑态护栏拒收的那一轮**不得**把字段记成「已送达」。
    ///
    /// 记了就是「框里还是旧值」被固化成「已推过新值」：失焦后模型再怎么重放，这一字段都被
    /// 求值快照整条跳过，框内永久停在旧值——而同一轮回调写的 Label 已是新值（§8.1 的最终形态）。
    #[tokio::test]
    async fn guard_refused_delivery_does_not_poison_field_stamp() {
        let (view_id, reg, _fields) = register_input_fixture("824117093");
        // 造「焦点内且用户刚改过」：`is_editing()` = `is_focused && editing`。
        with_input(&reg, |i| {
            i.set_focused(true);
            i.insert_char('X');
        });
        let refused = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(refused.refused, 1, "焦点内编辑态：这一条必须被护栏拒收");
        assert!(input_text(&reg).ends_with('X'), "拒收 = 框内文本不动");

        // 失焦（用户说完了）：护栏自动放行。模型**没变**，正确实现仍须补推一次。
        with_input(&reg, |i| i.set_focused(false));
        let replay = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(replay.calls, 1, "拒收轮若写了快照，这里会是 0（字段被永久跳过）");
        assert_eq!(input_text(&reg), "824117093", "补推后终值必须追上模型");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 换肤时 token 变了、但绑定引用的字段没变，最小重放也必须重新求值含 `var(--token)` 的绑定。
    ///
    /// 对应「全部组件」侧栏选中竖条 `{{side_active == index ? "var(--primary)" : "transparent"}}`
    /// 与隔离环 `border-color`：切蓝/绿/紫主题时 `side_active` 不变，若沿用字段求值快照跳过，
    /// 竖条与隔离环就会停在旧主题色，而只有文字色（表达式还引用了 `side_hover`）跟着变。
    #[tokio::test]
    #[allow(clippy::await_holding_lock)] // 测试串行锁，临界区内无 await
    async fn token_change_replays_bindings_whose_fields_did_not_change() {
        use huiyu_gui_ui::style::color_style::ColorStyle;
        let _serial = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap();
        let mut registry = WidgetRegistry::new();
        registry.insert(301, Arc::new(Mutex::new(Box::new(Label::new(0.0, 0.0, "bar")) as Box<dyn Widget>)));
        let widget_registry = Arc::new(Mutex::new(registry));
        let field_map: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(
            [("side_active".to_string(), "0".to_string())].into_iter().collect(),
        ));
        let view_id = next_test_view_id();
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(Box::new(MapView {
            fields: field_map.clone(),
            dirty: None,
            cleared: Arc::new(Mutex::new(Vec::new())),
            auto: Arc::new(Mutex::new(Vec::new())),
            committed: Arc::new(Mutex::new(0)),
            fp_names: &[],
        }) as Box<dyn View>));
        let attr_map: HashMap<u64, Vec<(String, String)>> = HashMap::from([(
            301,
            vec![(
                "background-color".to_string(),
                "{{side_active == 0 ? \"var(--primary)\" : \"transparent\"}}".to_string(),
            )],
        )]);
        let info = ViewInfo::new(
            view_id,
            "MapView".to_string(),
            format!("ui/__test_token_{view_id}"),
            Vec::new(),
            Vec::new(),
            widget_registry.clone(),
        )
        .with_view_data(Some(view_ref), HashMap::new(), HashMap::new(), Vec::new(), attr_map);
        VIEW_REGISTRY.write().unwrap().register(info);

        crate::ui::style_sheet::set_style_tokens(
            [("primary".to_string(), "#2f6fed".to_string())].into_iter().collect(),
        );
        assert_eq!(WidgetFactory::apply_attr_bindings_min(view_id).await.calls, 1);
        assert_eq!(
            WidgetFactory::apply_attr_bindings_min(view_id).await.calls, 0,
            "字段与 token 均未变时应跳过"
        );

        crate::ui::style_sheet::set_style_tokens(
            [("primary".to_string(), "#7a4fe8".to_string())].into_iter().collect(),
        );
        let replay = WidgetFactory::apply_attr_bindings_min(view_id).await;
        assert_eq!(replay.calls, 1, "换肤后即使 side_active 没变，含 var(--primary) 的绑定也必须重推");
        let ptr = widget_registry.lock().unwrap().get(301).unwrap();
        let w = ptr.lock().unwrap();
        let label = w.as_any().downcast_ref::<Label>().unwrap();
        assert!(
            matches!(label.background_color, Some(ColorStyle::Color(c)) if c.red == 0x7a && c.green == 0x4f && c.blue == 0xe8),
            "活件底色必须追上新 token：{:?}",
            label.background_color
        );
        drop(w);
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
        crate::ui::style_sheet::set_style_tokens(HashMap::new());
    }

    /// **advice §8.1 回归③**：用户没碰过的框不参与 widget→model 反写。
    ///
    /// 否则一次点击就能让陈旧框把回调刚写的模型字段盖回旧值（框与模型双双停在旧值，
    /// 而同一回调写的其他字段已是新值）；用户真打过字的框仍然反写，打完字不会被吞。
    #[test]
    fn untouched_input_never_writes_back_to_model() {
        use crate::component::widget::input::Input;
        let mut registry = WidgetRegistry::new();
        let mut inp = Input::new();
        inp.set_text("824117093");
        registry.insert(201, Arc::new(Mutex::new(Box::new(inp) as Box<dyn Widget>)));
        registry.set_reverse_bindings([(201u64, "meeting_id".to_string())].into_iter().collect());

        assert!(registry.get_input_bindings().is_empty(), "未编辑的框不得反写模型");

        {
            let ptr = registry.get(201).unwrap();
            let mut w = ptr.lock().unwrap();
            w.as_any_mut().downcast_mut::<Input>().unwrap().insert_char('Z');
        }
        let snap = registry.get_input_bindings();
        assert_eq!(snap.len(), 1, "用户打过字 ⇒ 框内文本说了算");
        assert_eq!(snap[0].0, "meeting_id");
        assert_eq!(snap[0].1, "824117093Z");

        // 一次被接受的模型推入把闩复位（框与模型重新一致）⇒ 又不再反写。
        {
            let ptr = registry.get(201).unwrap();
            let mut w = ptr.lock().unwrap();
            w.as_any_mut().downcast_mut::<Input>().unwrap().set_attr("text", "824117093");
        }
        assert!(registry.get_input_bindings().is_empty(), "推入被接受后闩位复位");
    }
}
/// Repeater 展开：委托按项克隆注入父容器、`{{字段}}`/`{{index}}` 烘值、按 index 增量复用、事件反查。
///
/// 直接测 `WidgetFactory::expand_repeaters_in`（纯改树函数，不触全局注册表）与主递归的
/// `model`/`data` 绑定登记，覆盖计划测试矩阵：展开数量、无残留 `{{}}`、增量复用保号 + 尾部增删、
/// 反查索引、委托子节点不建 widget。
#[cfg(test)]
mod repeater_expand_tests {
    use super::*;
    use crate::component::widget::list::{FieldGettable, ListItemData};
    use std::sync::Arc;

    /// 夹具 id 基址（M106·B 顺带根治的一处存量测试缺陷）。
    ///
    /// `COMPONENT_ID_COUNTER` 是进程级 `AtomicU64` 从 1 递增（`tokenizer.rs`），与下面手写的
    /// 50/51/60/70 这类小值**同域** ⇒ 并行跑窄子集时，计数器可能在同一棵树换号途中正好发出 50，
    /// 骨架与 Repeater 锚点同号 ⇒ `expand_repeaters_in` 的
    /// `children.retain(|c| !old_top_ids.contains(&c.id))` 把锚点自己摘掉（表现为注入项少一行）。
    /// 全量跑时计数器早已越过该区间故不复现。抬到 4e9 即与换号域彻底分离，本模块因此
    /// **任意子集**可复现。⚠ 只动夹具与注释，不动任何断言逻辑。
    const FID: u64 = 4_000_000_000;

    #[derive(Clone)]
    struct TItem {
        name: String,
    }
    impl FieldGettable for TItem {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            if name == "name" {
                Some(huiyu_gui_common::Value::String(self.name.clone()))
            } else {
                None
            }
        }
    }
    fn items(names: &[&str]) -> Vec<Arc<dyn ListItemData>> {
        names.iter().map(|n| Arc::new(TItem { name: n.to_string() }) as Arc<dyn ListItemData>).collect()
    }

    /// 委托模板：`VLayout { Label(text: {{name}})  Label(text: "序号 {{index}}") }`。
    fn make_delegate() -> Component {
        let mut l1 = Component::new("Label".to_string());
        l1.id = FID + 52;
        l1.attributes.insert("text".to_string(), AttrValue::Interpolation("name".to_string()));
        let mut l2 = Component::new("Label".to_string());
        l2.id = FID + 53;
        l2.attributes.insert("text".to_string(), AttrValue::String("序号 {{index}}".to_string()));
        let mut row = Component::new("VLayout".to_string());
        row.id = FID + 51;
        row.children.push(l1);
        row.children.push(l2);
        row
    }
    /// 父容器 children = `[Repeater(id=FID+50){ 委托 }]`（用 model 绑定 items 字段）。
    fn repeater_children() -> Vec<Component> {
        let mut rep = Component::new("Repeater".to_string());
        rep.id = FID + 50;
        rep.attributes.insert("model".to_string(), AttrValue::Interpolation("items".to_string()));
        rep.children.push(make_delegate());
        vec![rep]
    }

    fn run(
        children: &mut Vec<Component>,
        it: &[Arc<dyn ListItemData>],
        state: &mut HashMap<u64, RepeaterRenderState>,
        index_map: &mut HashMap<u64, (u64, usize)>,
    ) -> bool {
        let map: HashMap<u64, &[Arc<dyn ListItemData>]> =
            [(FID + 50u64, it)].into_iter().collect();
        let source = ItemSource::View(&map);
        let mut changed = false;
        let mut enclosing_map = HashMap::new();
        let mut items_log = HashMap::new();
        WidgetFactory::expand_repeaters_in(ExpandRepeatersInArgs { children, source: &source, repeater_state: state, parent_tag: Some("VLayout"), depth: 0, enclosing: None, changed: &mut changed, index_map, enclosing_map: &mut enclosing_map, items_log: &mut items_log });
        changed
    }

    /// 递归收集子树里是否残留未烘的 `{{` 标记。
    fn has_residual(node: &Component) -> bool {
        let hit = |m: &HashMap<String, AttrValue>| {
            m.values().any(|v| match v {
                AttrValue::Interpolation(_) => true,
                AttrValue::Template(s) | AttrValue::String(s) => s.contains("{{"),
                _ => false,
            })
        };
        hit(&node.attributes)
            || node.children.iter().any(has_residual)
    }

    #[test]
    fn expands_one_clone_per_item_with_baked_values() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        let changed = run(&mut children, &items(&["A", "B", "C"]), &mut state, &mut index_map);
        assert!(changed);
        // Repeater 锚点保留在首位，其后紧跟 3 个注入兄弟。
        assert_eq!(children.len(), 4, "应为 Repeater + 3 注入项");
        assert_eq!(children[0].tag, "Repeater");
        // 注入项已烘值、无残留 {{}}，且 {{index}} 落到序号。
        for (i, row) in children[1..].iter().enumerate() {
            assert!(!has_residual(row), "第 {i} 项仍有未烘值标记");
            let name = match row.children[0].attributes.get("text") {
                Some(AttrValue::String(s)) => s.clone(),
                other => panic!("期望字面 String，实为 {other:?}"),
            };
            let idx = match row.children[1].attributes.get("text") {
                Some(AttrValue::String(s)) => s.clone(),
                other => panic!("期望字面 String，实为 {other:?}"),
            };
            let want = ["A", "B", "C"][i];
            assert_eq!(name, want);
            assert_eq!(idx, format!("序号 {i}"));
        }
        // 展开记账槽位数 = 模型长度。
        assert_eq!(state.get(&(FID + 50)).unwrap().slots.len(), 3);
    }

    #[test]
    fn same_count_and_values_skips_rebuild() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        assert!(run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map));
        let len_after_first = children.len();
        // 相同数据再跑一次：签名一致 → 不产生变更（不重建）。
        let changed = run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);
        assert!(!changed, "数据未变不应触发重建");
        assert_eq!(children.len(), len_after_first, "重复注入不应改变兄弟数量");
    }

    #[test]
    fn incremental_reuse_keeps_head_ids_and_appends_tail() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        run(&mut children, &items(&["A", "B", "C"]), &mut state, &mut index_map);
        let head_ids: Vec<u64> = children[1..].iter().map(|c| c.id).collect();

        // 3 → 5：前 3 项复用旧 id（保号），尾部 +2。
        let it5 = items(&["A", "B", "C", "D", "E"]);
        run(&mut children, &it5, &mut state, &mut index_map);
        assert_eq!(children.len(), 6, "Repeater + 5 注入项");
        let new_head_ids: Vec<u64> = children[1..4].iter().map(|c| c.id).collect();
        assert_eq!(head_ids, new_head_ids, "前 3 项应复用同一批 id");
        assert_eq!(state.get(&(FID + 50)).unwrap().slots.len(), 5);

        // 5 → 2：截断到 2，且仍是最初那两项的 id。
        run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);
        assert_eq!(children.len(), 3, "Repeater + 2 注入项");
        let shrunk_ids: Vec<u64> = children[1..].iter().map(|c| c.id).collect();
        assert_eq!(&head_ids[..2], &shrunk_ids[..], "保留项 id 不变");
    }

    #[test]
    fn reverse_lookup_maps_injected_ids_to_repeater_index() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);
        // 注入项自身 + 其后代都应能反查到 (FID+50, index)。
        let row1 = &children[1];
        let row2 = &children[2];
        assert_eq!(index_map.get(&row1.id), Some(&(FID + 50u64, 0usize)));
        assert_eq!(index_map.get(&row1.children[0].id), Some(&(FID + 50u64, 0usize)));
        assert_eq!(index_map.get(&row2.id), Some(&(FID + 50u64, 1usize)));
        assert_eq!(index_map.get(&row2.children[1].id), Some(&(FID + 50u64, 1usize)));
    }

    #[test]
    fn model_and_data_both_register_options_binding_and_skip_delegate_children() {
        // model / data 两种写法都应进 options_bindings；委托子节点不应建 widget。
        let mut rep_model = Component::new("Repeater".to_string());
        rep_model.id = FID + 60;
        rep_model.attributes.insert("model".to_string(), AttrValue::Interpolation("items".to_string()));
        let mut rep_data = Component::new("Repeater".to_string());
        rep_data.id = FID + 61;
        rep_data.attributes.insert("data".to_string(), AttrValue::Interpolation("rows".to_string()));
        // 两个 Repeater 都带一个委托 Label（id=FID+70/71），主递归不应为它们建 widget。
        let mut d1 = make_delegate();
        d1.id = FID + 70;
        let mut d2 = make_delegate();
        d2.id = FID + 71;
        rep_model.children.push(d1);
        rep_data.children.push(d2);

        let comps = vec![rep_model, rep_data];
        let lr = |id: u64| LayoutResult { id, name: "Repeater".to_string(), x: 0.0, y: 0.0, width: 10.0, height: 10.0, children: Vec::new() };
        let layouts = vec![lr(FID + 60), lr(FID + 61)];

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        assert!(options_bindings.contains(&("items".to_string(), FID + 60u64)), "model 应登记 options 绑定");
        assert!(options_bindings.contains(&("rows".to_string(), FID + 61u64)), "data 应登记 options 绑定");
        // 委托子节点（Label id=FID+70/71 及其内 FID+52/53）不得进主注册表建 widget。
        assert!(registry.get(FID + 70).is_none() && registry.get(FID + 71).is_none(), "委托子节点不应建 widget");
    }

    /// 外层数据项：含 `rows: Vec<TItem>` 子列表字段，`get_field_items` 转发子列表供内层展开。
    #[derive(Clone)]
    struct TGroup {
        title: String,
        rows: Vec<TItem>,
    }
    impl FieldGettable for TGroup {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            if name == "title" {
                Some(huiyu_gui_common::Value::String(self.title.clone()))
            } else {
                None
            }
        }
        fn get_field_items(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            if name == "rows" {
                Some(self.rows.iter().cloned().map(|i| Box::new(i) as Box<dyn ListItemData>).collect())
            } else {
                None
            }
        }
    }

    /// 两层嵌套展开：外层 Repeater 逐组展开，内层 Repeater 以「外层当前项」的 `rows` 就地展开，
    /// `{{index}}` 为就近（内层）序号，并正确登记 enclosing / items_log / 分层 index_map。
    #[test]
    fn nested_repeater_expands_per_outer_item() {
        let mut inner_label = Component::new("Label".to_string());
        inner_label.id = FID + 90;
        inner_label.attributes.insert("text".to_string(), AttrValue::String("{{name}}#{{index}}".to_string()));
        let mut inner_rep = Component::new("Repeater".to_string());
        inner_rep.id = FID + 80;
        inner_rep.attributes.insert("model".to_string(), AttrValue::Interpolation("rows".to_string()));
        inner_rep.children.push(inner_label);

        let mut title_label = Component::new("Label".to_string());
        title_label.id = FID + 61;
        title_label.attributes.insert("text".to_string(), AttrValue::Interpolation("title".to_string()));
        let mut row_tmpl = Component::new("VLayout".to_string());
        row_tmpl.id = FID + 60;
        row_tmpl.children.push(title_label);
        row_tmpl.children.push(inner_rep);

        let mut outer_rep = Component::new("Repeater".to_string());
        outer_rep.id = FID + 50;
        outer_rep.attributes.insert("model".to_string(), AttrValue::Interpolation("groups".to_string()));
        outer_rep.children.push(row_tmpl);
        let mut children = vec![outer_rep];

        let groups: Vec<Arc<dyn ListItemData>> = vec![
            Arc::new(TGroup { title: "G1".into(), rows: vec![TItem { name: "a".into() }, TItem { name: "b".into() }] }) as Arc<dyn ListItemData>,
            Arc::new(TGroup { title: "G2".into(), rows: vec![TItem { name: "x".into() }] }) as Arc<dyn ListItemData>,
        ];

        let map: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, groups.as_slice())].into_iter().collect();
        let source = ItemSource::View(&map);
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        let mut enclosing_map = HashMap::new();
        let mut items_log = HashMap::new();
        let mut changed = false;
        WidgetFactory::expand_repeaters_in(ExpandRepeatersInArgs { children: &mut children, source: &source, repeater_state: &mut state, parent_tag: None, depth: 0, enclosing: None, changed: &mut changed, index_map: &mut index_map, enclosing_map: &mut enclosing_map, items_log: &mut items_log });
        assert!(changed);
        assert_eq!(children.len(), 3, "外层应为 Repeater + 2 行");

        for (i, expect) in [(0usize, ("G1", vec!["a", "b"])), (1, ("G2", vec!["x"]))] {
            let row = &children[1 + i];
            assert_eq!(row.tag, "VLayout");
            match row.children[0].attributes.get("text") {
                Some(AttrValue::String(s)) => assert_eq!(s, expect.0),
                other => panic!("标题应为字面 String，实为 {other:?}"),
            }
            let inner_pos = row.children.iter().position(|c| c.tag == "Repeater").expect("应有内层 Repeater");
            let inner_rid = row.children[inner_pos].id;
            // 内层 model 绑定保持未烘（属内层作用域，外层烘值不下探）。
            match row.children[inner_pos].attributes.get("model") {
                Some(AttrValue::Interpolation(f)) => assert_eq!(f, "rows"),
                other => panic!("内层 model 应保留 Interpolation(rows)，实为 {other:?}"),
            }
            assert_eq!(enclosing_map.get(&inner_rid), Some(&(FID + 50u64, i)), "内层外层归属登记");
            assert!(items_log.contains_key(&inner_rid), "内层数据快照应登记");
            let inner_injected = &row.children[inner_pos + 1..];
            assert_eq!(inner_injected.len(), expect.1.len(), "第 {i} 组内层展开数应等于行数");
            for (j, lbl) in inner_injected.iter().enumerate() {
                match lbl.attributes.get("text") {
                    Some(AttrValue::String(s)) => assert_eq!(s, &format!("{}#{}", expect.1[j], j), "内层烘值 name/就近 index"),
                    other => panic!("内层 Label 应为字面 String，实为 {other:?}"),
                }
                assert_eq!(index_map.get(&lbl.id), Some(&(inner_rid, j)), "内层就近反查");
            }
            assert_eq!(index_map.get(&row.children[0].id), Some(&(FID + 50u64, i)), "外层标题反查 (FID+50,i)");
        }
    }

    /// 快路径判据：签名相等 ⇒ 判「无需重建」；任一被模板引用的行值变化 ⇒ 判需要重建。
    #[test]
    fn scan_decides_by_signature_without_touching_tree() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);
        let len_before = children.len();

        let same = items(&["A", "B"]);
        let map: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, same.as_slice())].into_iter().collect();
        let mut seen = std::collections::HashSet::new();
        assert!(
            !WidgetFactory::scan_repeaters_need_rebuild(&children, &map, &state, &mut seen),
            "同数据应判为无需重建"
        );
        assert_eq!(seen.len(), 1, "命中的 Repeater 应登记进 seen");
        assert_eq!(children.len(), len_before, "判据只读，不得改树");

        let changed = items(&["A", "Z"]);
        let map2: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, changed.as_slice())].into_iter().collect();
        let mut seen2 = std::collections::HashSet::new();
        assert!(
            WidgetFactory::scan_repeaters_need_rebuild(&children, &map2, &state, &mut seen2),
            "行值变化必须判为需要重建"
        );
    }

    /// 无记账（首次同步）或项数变化 ⇒ 必须重建。
    #[test]
    fn scan_requires_rebuild_without_state_or_count_change() {
        let children = repeater_children();
        let one = items(&["A"]);
        let map: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, one.as_slice())].into_iter().collect();
        let mut seen = std::collections::HashSet::new();
        assert!(
            WidgetFactory::scan_repeaters_need_rebuild(&children, &map, &HashMap::new(), &mut seen),
            "无记账必须重建"
        );

        // 有记账但项数不同。
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);
        let three = items(&["A", "B", "C"]);
        let map3: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, three.as_slice())].into_iter().collect();
        let mut seen3 = std::collections::HashSet::new();
        assert!(
            WidgetFactory::scan_repeaters_need_rebuild(&children, &map3, &state, &mut seen3),
            "项数变化必须重建"
        );
    }

    /// 含内层 Repeater：外层值与项数都没变，也必须判为需要重建（外层签名覆盖不到内层数据）。
    #[test]
    fn scan_forces_rebuild_for_nested_repeater() {
        let mut inner_label = Component::new("Label".to_string());
        inner_label.attributes.insert("text".to_string(), AttrValue::String("{{name}}".to_string()));
        let mut inner_rep = Component::new("Repeater".to_string());
        inner_rep.id = FID + 80;
        inner_rep.attributes.insert("model".to_string(), AttrValue::Interpolation("rows".to_string()));
        inner_rep.children.push(inner_label);
        let mut title = Component::new("Label".to_string());
        title.attributes.insert("text".to_string(), AttrValue::Interpolation("title".to_string()));
        let mut row_tmpl = Component::new("VLayout".to_string());
        row_tmpl.children.push(title);
        row_tmpl.children.push(inner_rep);
        let mut outer = Component::new("Repeater".to_string());
        outer.id = FID + 50;
        outer.attributes.insert("model".to_string(), AttrValue::Interpolation("groups".to_string()));
        outer.children.push(row_tmpl);
        let mut children = vec![outer];

        let groups: Vec<Arc<dyn ListItemData>> = vec![Arc::new(TGroup {
            title: "G1".into(),
            rows: vec![TItem { name: "a".into() }],
        }) as Arc<dyn ListItemData>];
        let map: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, groups.as_slice())].into_iter().collect();
        let source = ItemSource::View(&map);
        let mut state = HashMap::new();
        let mut changed = false;
        let mut index_map = HashMap::new();
        let mut enclosing_map = HashMap::new();
        let mut items_log = HashMap::new();
        WidgetFactory::expand_repeaters_in(ExpandRepeatersInArgs { children: &mut children, source: &source, repeater_state: &mut state, parent_tag: None, depth: 0, enclosing: None, changed: &mut changed, index_map: &mut index_map, enclosing_map: &mut enclosing_map, items_log: &mut items_log });
        assert!(state.get(&(FID + 50)).unwrap().nested, "记账应记下 nested=true");

        let mut seen = std::collections::HashSet::new();
        assert!(
            WidgetFactory::scan_repeaters_need_rebuild(&children, &map, &state, &mut seen),
            "含内层 Repeater 必须每次重建"
        );
    }

    /// 同数量、仅一行值变化：必须走重建（不能命中 `already_built` 快路径），且新值已烘进注入节点。
    ///
    /// 这条路径此前没有覆盖：既有用例只测「同数据跳过」与「项数增减」，同数量改值一旦被快路径
    /// 误判，整页就会停在旧值上。
    #[test]
    fn same_count_value_change_rebuilds_and_rebakes() {
        let mut children = repeater_children();
        let mut state = HashMap::new();
        let mut index_map = HashMap::new();
        run(&mut children, &items(&["A", "B"]), &mut state, &mut index_map);

        let changed = run(&mut children, &items(&["A", "X"]), &mut state, &mut index_map);
        assert!(changed, "同数量但行值变化必须重建");
        assert_eq!(children.len(), 3, "Repeater + 2 注入项");
        match children[2].children[0].attributes.get("text") {
            Some(AttrValue::String(s)) => assert_eq!(s, "X", "第二项应烘成新值"),
            other => panic!("期望字面 String，实为 {other:?}"),
        }
    }

    // ==================== M106·B：槽位差分（RepeaterDelta）====================

    /// 手写槽位分组的简写（差分本体不依赖 `HashMap`，无需绕 `repeater_slot_groups` 造表）。
    fn g(slots: &[&[u64]]) -> Vec<Vec<u64>> {
        slots.iter().map(|s| s.to_vec()).collect()
    }

    /// 用嵌套夹具跑一轮展开（上面的 `run` 只供非嵌套的 `items`，且内层夹具无需 model id 绑定）。
    fn run_nested(
        children: &mut Vec<Component>,
        groups: &[Arc<dyn ListItemData>],
        state: &mut HashMap<u64, RepeaterRenderState>,
        index_map: &mut HashMap<u64, (u64, usize)>,
    ) {
        let map: HashMap<u64, &[Arc<dyn ListItemData>]> = [(FID + 50u64, groups)].into_iter().collect();
        let source = ItemSource::View(&map);
        let mut changed = false;
        let mut enclosing_map = HashMap::new();
        let mut items_log = HashMap::new();
        WidgetFactory::expand_repeaters_in(ExpandRepeatersInArgs { children, source: &source, repeater_state: state, parent_tag: None, depth: 0, enclosing: None, changed: &mut changed, index_map, enclosing_map: &mut enclosing_map, items_log: &mut items_log });
    }

    /// 三列划分与行位登记：survivor = 两集之交、created = 右减左、removed = 左减右。
    #[test]
    fn slot_diff_splits_created_survivor_and_removed() {
        let d = WidgetFactory::diff_repeater_slots(&g(&[&[1, 2], &[3, 4]]), &g(&[&[1, 2], &[9, 10]]));
        assert_eq!(d.survivor, vec![1, 2], "两槽都在的 id 进 survivor");
        assert_eq!(d.created, vec![9, 10]);
        assert_eq!(d.removed, vec![3, 4]);
        assert!(d.index_aligned, "保号且未换槽");
        assert_eq!(d.slot_of.get(&1), Some(&0usize));
        assert_eq!(d.slot_of.get(&9), Some(&1usize), "created 也要登记行位，供 C 回写骨架");
        assert_eq!(d.slot_of.get(&3), None, "removed 已不在右集，不该有行位");
    }

    /// 集合相同、只是整体下移一格：`created/removed` 全空，但 `index_aligned` 必须为假。
    /// 这正是「按槽数算前缀长度」那种写法会静默放过的形态（改成按业务 key 复用时必现）。
    #[test]
    fn slot_diff_flags_survivors_that_changed_slot() {
        let d = WidgetFactory::diff_repeater_slots(&g(&[&[7]]), &g(&[&[], &[7]]));
        assert_eq!(d.survivor, vec![7]);
        assert!(d.created.is_empty() && d.removed.is_empty());
        assert!(!d.index_aligned, "保号却换槽 ⇒ 复用的已不是原来那一行");
        assert_eq!(d.slot_of.get(&7), Some(&1usize));
    }

    /// 右集不自洽（同一 id 出现在两处）：只计一次，但自检必须报错。
    #[test]
    fn slot_diff_rejects_self_inconsistent_right_side() {
        let cross = WidgetFactory::diff_repeater_slots(&g(&[&[6]]), &g(&[&[6], &[6]]));
        assert_eq!(cross.survivor, vec![6], "重复出现只登记一次");
        assert_eq!(cross.slot_of.len(), 1);
        assert!(!cross.index_aligned, "同一 id 落在两槽 ⇒ 表不自洽，无从判定行位");

        // 同槽内重复同样按不自洽处理（`repeater_slot_groups` 不会产出这种表，手写表时兜住）。
        let dup = WidgetFactory::diff_repeater_slots(&g(&[]), &g(&[&[8, 8]]));
        assert_eq!(dup.created, vec![8]);
        assert!(!dup.index_aligned);
    }

    /// 首轮（左集空）全算 created；反向（右集空）全算 removed。
    #[test]
    fn slot_diff_of_empty_side_is_all_created_or_all_removed() {
        let first = WidgetFactory::diff_repeater_slots(&[], &g(&[&[1, 2], &[3]]));
        assert_eq!(first.created, vec![1, 2, 3]);
        assert!(first.survivor.is_empty() && first.removed.is_empty());
        assert!(first.index_aligned, "首轮无从失配");

        let last = WidgetFactory::diff_repeater_slots(&g(&[&[1, 2], &[3]]), &[]);
        assert_eq!(last.removed, vec![1, 2, 3]);
        assert!(last.created.is_empty() && last.survivor.is_empty());
        assert!(last.slot_of.is_empty());
    }

    /// 行值翻动在 id 层面完全看不见（三列全空、自检通过），但每行烘出来的文本已经换了。
    /// 这条钉住「diff 为空 ≠ 本轮无事」——即 C 必须继续跑 A 的重烘而不只看三列。
    #[test]
    fn same_rows_with_new_values_are_invisible_to_the_id_diff() {
        let rows = g(&[&[11, 12], &[13, 14]]);
        let d = WidgetFactory::diff_repeater_slots(&rows, &rows);
        assert_eq!(d.survivor, vec![11, 12, 13, 14]);
        assert!(d.created.is_empty() && d.removed.is_empty() && d.index_aligned);
    }

    /// `repeater_slot_groups` 只聚本 Repeater 的槽，槽数按最大槽位 + 1，且**槽内按 id 定序**
    /// （`HashMap` 迭代序随机 ⇒ 不排序就无法逐位断言，C 侧建件顺序也会跟着抖）。
    #[test]
    fn slot_groups_partition_only_the_target_repeater() {
        let rid = FID + 50;
        let other = FID + 80;
        let map: HashMap<u64, (u64, usize)> = [
            (301u64, (rid, 0)),
            (302u64, (rid, 0)),
            (300u64, (rid, 2)),
            (401u64, (other, 0)),
        ]
        .into_iter()
        .collect();
        let groups = WidgetFactory::repeater_slot_groups(Some(&map), rid);
        assert_eq!(groups.len(), 3, "槽数取最大槽位 + 1");
        assert_eq!(groups[0], vec![301, 302], "槽内按 id 定序，与哈希迭代序无关");
        assert_eq!(groups[1], Vec::<u64>::new(), "第 1 槽无人登记 ⇒ 留空而非压缩掉");
        assert_eq!(groups[2], vec![300]);
        assert!(groups.iter().all(|gr| !gr.contains(&401)), "别的 Repeater 的 id 不得混进来");
    }

    /// 首轮（`index_map` 尚未建）与「表里没有这个 Repeater」都给空表，不得 panic。
    #[test]
    fn slot_groups_of_missing_table_or_unknown_repeater_is_empty() {
        assert!(WidgetFactory::repeater_slot_groups(None, FID + 50).is_empty());
        let map: HashMap<u64, (u64, usize)> = [(501u64, (FID + 50u64, 0))].into_iter().collect();
        assert!(WidgetFactory::repeater_slot_groups(Some(&map), FID + 99).is_empty());
    }

    /// 端到端 ①：真走 `expand_repeaters_in`，把两轮展开的反查表喂给差分，验证框架的
    /// 「前缀保号 + 尾部增删」在集合层面确实长成 C 期望的样子（3→5 只 created、5→2 只 removed）。
    #[test]
    fn real_expansion_diff_is_prefix_reuse_with_tail_append() {
        let mut children = repeater_children();
        let mut state = HashMap::new();

        // 首轮：左集取「尚未展开」的空表 ⇒ 全 created。
        let mut round1 = HashMap::new();
        run(&mut children, &items(&["A", "B", "C"]), &mut state, &mut round1);
        let left = WidgetFactory::repeater_slot_groups(Some(&round1), FID + 50);
        let d0 = WidgetFactory::diff_repeater_slots(
            &WidgetFactory::repeater_slot_groups(None, FID + 50),
            &left,
        );
        assert_eq!(left.len(), 3);
        assert_eq!(d0.created.len(), 9, "3 槽 × (行容器 + 2 Label) = 9 个 id");
        assert!(d0.survivor.is_empty() && d0.removed.is_empty(), "首轮既无复用也无下架");
        assert!(d0.index_aligned);

        // 3 → 5：前 3 槽整批保号，只追加尾部 2 槽。
        let it5 = items(&["A", "B", "C", "D", "E"]);
        let mut round2 = HashMap::new();
        run(&mut children, &it5, &mut state, &mut round2);
        let right = WidgetFactory::repeater_slot_groups(Some(&round2), FID + 50);
        let d = WidgetFactory::diff_repeater_slots(&left, &right);
        assert_eq!(right.len(), 5);
        assert_eq!(d.survivor.len(), 9, "前 3 行的 9 个 id 全部保号");
        assert_eq!(d.created.len(), 6, "尾部 +2 行 × 3 id");
        assert!(d.removed.is_empty());
        assert!(d.index_aligned, "前缀复用不产生位移");
        // survivor 的行位必须与上一轮一致（差分给的槽号可直接用于 C 的行级回写）。
        for (slot, group) in left.iter().enumerate() {
            for &id in group {
                assert_eq!(d.slot_of.get(&id), Some(&slot), "id={id} 的槽位应与上一轮相同");
            }
        }

        // 5 → 2：截断，保留的仍是最初那两行的 id。
        let mut round3 = HashMap::new();
        run(&mut children, &items(&["A", "B"]), &mut state, &mut round3);
        let d2 = WidgetFactory::diff_repeater_slots(
            &right,
            &WidgetFactory::repeater_slot_groups(Some(&round3), FID + 50),
        );
        assert_eq!(d2.survivor.len(), 6);
        assert_eq!(d2.removed.len(), 9, "第 3~5 行的 9 个 id 全部下架");
        assert!(d2.created.is_empty());
        assert!(d2.index_aligned);
    }

    /// 端到端 ②：内层 Repeater 每轮整批改号，而外层 delta 三列全空、自检照旧通过
    /// ——这就是 D 闸门条件「`!st.nested` 是正确性所需而非保守」的证据。
    ///
    /// 同例顺手钉住「外层每槽 4 个 id 里恰有 1 个不会建件」：[`WidgetFactory::collect_ids_into`]
    /// 无条件递归，把内层 Repeater 的**委托母版**也收了进来，而 `locate` 给 Repeater 锚点
    /// 返回空 `children`（见其 `parent.tag == "Repeater"` 臂），工厂的子递归据此自然跳过模板。
    #[test]
    fn nested_template_blinds_outer_delta_to_inner_churn() {
        let mut inner_label = Component::new("Label".to_string());
        inner_label.attributes.insert("text".to_string(), AttrValue::String("{{name}}#{{index}}".to_string()));
        let mut inner_rep = Component::new("Repeater".to_string());
        inner_rep.attributes.insert("model".to_string(), AttrValue::Interpolation("rows".to_string()));
        inner_rep.children.push(inner_label);
        let mut title = Component::new("Label".to_string());
        title.attributes.insert("text".to_string(), AttrValue::Interpolation("title".to_string()));
        let mut row_tmpl = Component::new("VLayout".to_string());
        row_tmpl.children.push(title);
        row_tmpl.children.push(inner_rep);
        let mut outer = Component::new("Repeater".to_string());
        outer.id = FID + 50;
        outer.attributes.insert("model".to_string(), AttrValue::Interpolation("groups".to_string()));
        outer.children.push(row_tmpl);
        let mut children = vec![outer];

        let groups: Vec<Arc<dyn ListItemData>> = vec![Arc::new(TGroup {
            title: "G1".into(),
            rows: vec![TItem { name: "a".into() }, TItem { name: "b".into() }],
        }) as Arc<dyn ListItemData>];

        let mut state = HashMap::new();
        assert!(!state.contains_key(&(FID + 50)), "首轮前无记账");
        let mut round1 = HashMap::new();
        run_nested(&mut children, &groups, &mut state, &mut round1);
        assert!(state.get(&(FID + 50)).unwrap().nested, "夹具必须是含内层的形态");
        let inner_rid = round1
            .values()
            .map(|(r, _)| *r)
            .find(|r| *r != FID + 50)
            .expect("内层 Repeater 的注入项应已登记");

        let left_outer = WidgetFactory::repeater_slot_groups(Some(&round1), FID + 50);
        let left_inner = WidgetFactory::repeater_slot_groups(Some(&round1), inner_rid);
        assert_eq!(left_outer.len(), 1, "本轮只有一组");
        assert_eq!(left_outer[0].len(), 4, "外层每槽 = 行容器 + 标题 + 内层锚点 + 内层委托母版");
        assert_eq!(left_inner.iter().map(|s| s.len()).sum::<usize>(), 2, "内层展开两行");

        // 那个「进账却不建件」的 id 就是内层委托母版：它是内层锚点的子节点，而锚点拿不到子布局。
        let row = &children[1];
        let ip = row.children.iter().position(|c| c.tag == "Repeater").expect("行内应有内层锚点");
        let master = row.children[ip].children[0].id;
        assert!(left_outer[0].contains(&master), "母版 id 也被无条件递归收了进来");
        let layouts = huiyu_gui_ui::tree::locate::locate(&children);
        let anchor = WidgetFactory::find_layout_ref(&layouts, row.children[ip].id)
            .expect("内层锚点应有自己的布局项");
        assert!(anchor.children.is_empty(), "锚点子布局为空 ⇒ 母版不会进主注册表");

        // 第二轮：数据一模一样。外层 delta 全空且自检通过，内层 id 却被整批改掉。
        let mut round2 = HashMap::new();
        run_nested(&mut children, &groups, &mut state, &mut round2);
        let d = WidgetFactory::diff_repeater_slots(
            &left_outer,
            &WidgetFactory::repeater_slot_groups(Some(&round2), FID + 50),
        );
        assert_eq!(d.survivor.len(), 4);
        assert!(d.created.is_empty() && d.removed.is_empty(), "外层看不到任何变化");
        assert!(d.index_aligned, "外层自检照旧通过 ⇒ 单看 delta 会误判成「本轮无事」");

        let right_inner = WidgetFactory::repeater_slot_groups(Some(&round2), inner_rid);
        let li: HashSet<u64> = left_inner.iter().flatten().copied().collect();
        let ri: HashSet<u64> = right_inner.iter().flatten().copied().collect();
        assert_eq!(li.len(), 2);
        assert_eq!(ri.len(), 2);
        assert!(li.is_disjoint(&ri), "内层注入项整批改号：{li:?} 与 {ri:?} 不得有交集");
    }
}
/// M106·C/D 的验收单测：闸门逐条钉拒因，增量档钉「与全量档等价」。
///
/// 与既有两组的分工：`repeater_expand_tests` 钉改树（展开 / 保号 / 反查），
/// `grid_delegate_e2e_tests` 钉网格虚拟化；这里钉的是**分流决策**（D 的每条判据各钉一个拒因，
/// 防「一条永真」）与**建件腿换形后的不变量**（C 的件表守恒 / 反查账 / 作用域外几何 / 烘值指纹）。
/// 端到端几例一律走生产入口 `expand_repeater_content`，不自建第二份判据——否则测的是测试代码自己。
#[cfg(test)]
mod repeater_incremental_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::label::Label;
    use crate::component::widget::list::{FieldGettable, ListItemData};
    use std::sync::Arc;

    /// 夹具 id 基址。与 `repeater_expand_tests::FID`（4e9）同一条理由：`COMPONENT_ID_COUNTER` 从 1
    /// 递增、与手写 id 同域，并行窄跑时可能在同一棵树换号途中撞号 ⇒ 取另一段彻底分离的区间。
    const FID: u64 = 5_000_000_000;
    /// 基线里 Repeater 锚点的 id（闸门 ①②③⑦ 全以它为键）。
    const RID: u64 = FID + 10;
    /// 基线：3 行 → 4 行，每行 2 个 id（行根 + 其内 Label，与 `collect_ids_into` 的登记同形）。
    const OLD_ROWS: [u64; 3] = [FID + 100, FID + 120, FID + 140];
    const NEW_ROWS: [u64; 4] = [FID + 100, FID + 120, FID + 140, FID + 160];

    // ==================== 一）纯函数档：七条件逐条钉 ====================

    #[derive(Clone)]
    struct Row {
        title: String,
        /// **M106·X2a** 夹具用的行作用域显隐位（模板写 `hidden: {{off}}`，即 `if`/`else` 折叠后的形态）。
        /// 缺省 `false` ⇒ 既有各例的签名与行为一字不变（签名只覆盖模板引用到的字段）。
        off: bool,
        /// **M106·X2b** 夹具用的样式面字段：行根 `opacity: {{alpha}}`、行内 `Button { padding-left: {{pad}} }`。
        /// 缺省空串 ⇒ 同理不进既有各例的签名（模板没引用到它，`repeater_signature` 就不看它）。
        alpha: String,
        pad: String,
    }
    impl FieldGettable for Row {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "title" => Some(huiyu_gui_common::Value::String(self.title.clone())),
                // 布尔原样交出：烘值链（`Value::to_string` → `bake_as_literal` → `attr_bool`）认
                // `"true"/"false"` 两个字符串形态，与 DSL 里手写 `hidden: true` 同一条出口。
                "off" => Some(huiyu_gui_common::Value::Bool(self.off)),
                // 样式面两位一律给**文本**：`opacity` 不在 `is_typed_layout_attr` 里、烘出 `String`，
                // `padding-left` 在表内、烘出 `Number(v, Some("px"))` —— 两种形态都要被样式指纹看见。
                "alpha" => Some(huiyu_gui_common::Value::String(self.alpha.clone())),
                "pad" => Some(huiyu_gui_common::Value::String(self.pad.clone())),
                _ => None,
            }
        }
    }
    fn rows(names: &[&str]) -> Vec<Arc<dyn ListItemData>> {
        names
            .iter()
            .map(|n| Arc::new(Row {
                title: n.to_string(),
                off: false,
                alpha: String::new(),
                pad: String::new(),
            }) as Arc<dyn ListItemData>)
            .collect()
    }
    /// 带显隐位的行集：`(标题, 是否 hidden)`。X2a 两例专用。
    fn rows_flagged(pairs: &[(&str, bool)]) -> Vec<Arc<dyn ListItemData>> {
        pairs
            .iter()
            .map(|(n, off)| Arc::new(Row {
                title: n.to_string(),
                off: *off,
                alpha: String::new(),
                pad: String::new(),
            }) as Arc<dyn ListItemData>)
            .collect()
    }
    /// 带样式面字段的行集：`(标题, opacity, padding-left)`。X2b 的端到端例专用。
    fn rows_styled(triples: &[(&str, &str, &str)]) -> Vec<Arc<dyn ListItemData>> {
        triples
            .iter()
            .map(|(n, alpha, pad)| Arc::new(Row {
                title: n.to_string(),
                off: false,
                alpha: alpha.to_string(),
                pad: pad.to_string(),
            }) as Arc<dyn ListItemData>)
            .collect()
    }

    fn label(id: u64, text: AttrValue) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), text);
        c
    }

    /// 委托母版：`VLayout { Label(text: {{title}}) }` —— 绑定原样都在，正是 ⑤b/⑤c 的扫描对象。
    /// ⚠ 母版 id **不进** `repeater_item_index`（工厂不为它建件），故不出现在下面任何一列里。
    fn master() -> Component {
        let mut m = Component::new("VLayout".to_string());
        m.id = FID + 11;
        m.children.push(label(FID + 12, AttrValue::Interpolation("title".to_string())));
        m
    }

    /// 一行注入项（已烘值）：根 `base` + 子 Label `base + 1`。
    fn injected_row(base: u64) -> Component {
        let mut r = Component::new("VLayout".to_string());
        r.id = base;
        r.children.push(label(base + 1, AttrValue::String("已烘".to_string())));
        r
    }

    /// 展开后的树：`root VLayout { head, Repeater{母版}, 行…, foot }`（注入件紧随锚点，与生产同形）。
    fn tree(row_bases: &[u64], master: Component) -> Vec<Component> {
        let mut anchor = Component::new("Repeater".to_string());
        anchor.id = RID;
        anchor.attributes.insert("model".to_string(), AttrValue::Interpolation("words".to_string()));
        anchor.children.push(master);
        let mut root = Component::new("VLayout".to_string());
        root.id = FID + 1;
        root.children.push(label(FID + 2, AttrValue::String("头部".to_string())));
        root.children.push(anchor);
        for b in row_bases {
            root.children.push(injected_row(*b));
        }
        root.children.push(label(FID + 3, AttrValue::String("尾部".to_string())));
        vec![root]
    }

    /// 把整棵展开树包进一个容器，模拟「Repeater 嵌在某容器内层」的页面写法。
    fn wrapped(tag: &str, inner: Vec<Component>) -> Vec<Component> {
        let mut w = Component::new(tag.to_string());
        w.id = FID + 500;
        w.children = inner;
        vec![w]
    }

    /// 按 id 就地取节点（测试侧改树用：塞残留绑定、换浮层 tag）。
    fn node_mut(nodes: &mut [Component], id: u64) -> Option<&mut Component> {
        for n in nodes.iter_mut() {
            if n.id == id {
                return Some(n);
            }
            if !n.children.is_empty()
                && let Some(hit) = node_mut(&mut n.children, id) {
                    return Some(hit);
                }
        }
        None
    }

    /// 注入子 id → (rid, 槽号)：每行 2 个 id。
    fn index_of_rows(row_bases: &[u64]) -> HashMap<u64, (u64, usize)> {
        let mut m = HashMap::new();
        for (slot, base) in row_bases.iter().enumerate() {
            m.insert(*base, (RID, slot));
            m.insert(base + 1, (RID, slot));
        }
        m
    }

    fn state_of(sig: &str, nested: bool) -> HashMap<u64, RepeaterRenderState> {
        let st = RepeaterRenderState { signature: sig.to_string(), nested, template_scanned: true, ..Default::default() };
        [(RID, st)].into_iter().collect()
    }

    /// 一轮闸门入参（基线 = 一切合规：单个顶层非嵌套 Repeater、母版干净、3→4 行、变化面远小于整页）。
    struct GateCase {
        updates: Vec<(u64, Vec<Arc<dyn ListItemData>>)>,
        old_sigs: HashMap<u64, String>,
        old_index: HashMap<u64, (u64, usize)>,
        new_index: HashMap<u64, (u64, usize)>,
        enclosing: HashMap<u64, (u64, usize)>,
        state: HashMap<u64, RepeaterRenderState>,
        components: Vec<Component>,
        page_size: usize,
    }

    fn gate_case() -> GateCase {
        GateCase {
            updates: vec![(RID, rows(&["A", "B", "C", "D"]))],
            old_sigs: [(RID, "3|A|B|C".to_string())].into_iter().collect(),
            old_index: index_of_rows(&OLD_ROWS),
            new_index: index_of_rows(&NEW_ROWS),
            enclosing: HashMap::new(),
            state: state_of("4|A|B|C|D", false),
            components: tree(&NEW_ROWS, master()),
            page_size: 40,
        }
    }

    fn plan(c: &GateCase) -> Option<RepeaterDelta> {
        WidgetFactory::repeater_incremental_plan(RepeaterIncrementalPlanArgs { updates: &c.updates, old_sigs: &c.old_sigs, old_index: &c.old_index, new_index: &c.new_index, enclosing: &c.enclosing, state: &c.state, components: &c.components, page_size: c.page_size })
    }

    #[test]
    fn gate_admits_plain_tail_growth_and_reports_slot_numbers() {
        let d = plan(&gate_case()).expect("基线形态必须放行");
        assert_eq!(d.created.len(), 2, "第 4 行的 2 个 id 该新建");
        assert_eq!(d.survivor.len(), 6, "前 3 行的 id 全部原地复用");
        assert!(d.removed.is_empty());
        assert!(d.index_aligned);
        // `slot_of` 给的是右集行位：C 补记 `repeater_state.slots` 时按它落槽。
        assert_eq!(d.slot_of.get(&(FID + 160)), Some(&3usize));
    }

    #[test]
    fn gate_rejects_when_more_than_one_repeater_changed() {
        let mut c = gate_case();
        let other = RepeaterRenderState { signature: "9".to_string(), ..Default::default() };
        c.updates.push((FID + 20, rows(&["X"])));
        c.old_sigs.insert(FID + 20, "8".to_string());
        c.state.insert(FID + 20, other);
        assert!(plan(&c).is_none(), "①：两个作用域同轮改件表 ⇒ 三列对账不再自洽");
    }

    /// ① 的另一半：只看结构差会漏掉「行数没变、值变了」——所以判据必须落在**签名比对**上。
    /// 本例即那种形态：新旧 delta 三列全空，但签名不同 ⇒ 只有一个变化者，闸门放行（不是漏烘）。
    #[test]
    fn gate_admits_value_only_change_and_does_not_call_it_unchanged() {
        let mut c = gate_case();
        c.new_index = index_of_rows(&OLD_ROWS); // 结构一字未动
        c.components = tree(&OLD_ROWS, master());
        c.updates = vec![(RID, rows(&["A2", "B2", "C2"]))];
        c.state = state_of("3|A2|B2|C2", false);
        let d = plan(&c).expect("同数换值必须仍走增量重烘，而不是被判成「本轮无事」");
        assert!(d.created.is_empty() && d.removed.is_empty());
        assert_eq!(d.survivor.len(), 6);
    }

    #[test]
    fn gate_rejects_when_update_has_no_expansion_record() {
        let mut c = gate_case();
        c.updates.push((FID + 30, rows(&["X"]))); // 报了它、展开后却查无记账
        assert!(plan(&c).is_none(), "①：连展开都没做成，形态未知即全量");
    }

    #[test]
    fn gate_rejects_nested_repeater() {
        let mut c = gate_case();
        c.state.get_mut(&RID).unwrap().nested = true;
        assert!(plan(&c).is_none(), "②：内层注入项每轮整批改号，外层 delta 对它完全失明");
    }

    #[test]
    fn gate_rejects_enclosed_anchor() {
        let mut c = gate_case();
        c.enclosing.insert(RID, (FID + 20, 0));
        assert!(plan(&c).is_none(), "①：本锚点嵌在别的 Repeater 模板里，不是顶层");
    }

    /// **M106·F（判据⑧）→ M106·X1 收窄后的一半**：锚点落在「内容子件不进主注册表」那批宿主内层时，
    /// 除单层 `ScrollView` 外一律显式拒。
    ///
    /// 这条不是泛泛的保守，是把 M106·E 真机复采量到的两头不讨好一次堵住：宿主内层的 survivor
    /// 恒过不了 C 的前置复核（五轮全白付一遍差分与对账，落空于 `survivor-unbuilt`），而侥幸只剩
    /// created 时又会把新行建进渲染器不看的那张表（新行不上屏）。拒在闸门里 = 一条可读拒因。
    ///
    /// X1 只把 `ScrollView` 那一类接上了落地腿（C 的 2c 腿通知宿主重建内层账），其余宿主各自还缺
    /// 一条「换子树但留住宿主实例」的入口 ⇒ 必须继续拒。名单与 [`WidgetFactory::inner_host_tag`] 逐条对齐。
    #[test]
    fn gate_rejects_when_the_repeater_lives_inside_an_inner_host() {
        for host in [
            "Badge", "Dialog", "Drawer", "FloatLayout", "Splitter", "MenuBar", "ToolBar",
            "SpeedDial", "Dropdown", "Tab",
        ] {
            let mut c = gate_case();
            c.components = wrapped(host, tree(&NEW_ROWS, master()));
            assert!(plan(&c).is_none(), "⑧：{host} 的内容子件由宿主自持，而它还没有 X1 那条落地腿");
        }
    }

    /// **M106·X1 的正面**：单层 `ScrollView` 宿主不再构成拒因，且 delta 必须把**宿主节点 id** 交下去
    ///（C 的 2c 腿靠它定位实例）。「能不能增量」与「怎么落地」必须是同一个判定，否则 C 拿到一个
    /// 不知道宿主的 delta 就等于拿到一个必落空的账。
    #[test]
    fn gate_admits_a_scrollview_host_and_hands_its_id_down() {
        let mut c = gate_case();
        c.components = wrapped("ScrollView", tree(&NEW_ROWS, master()));
        let d = plan(&c).expect("⑧ 已放宽：单层 ScrollView 宿主必须放行");
        assert_eq!(d.host, Some(FID + 500), "宿主 id 没随 delta 交下去 ⇒ C 的 2c 腿无从定位实例");
        assert_eq!(d.created.len(), 2, "行差分本身不该因宿主而变");
        assert_eq!(d.survivor.len(), 6);
        assert!(d.removed.is_empty());
    }

    /// ⑧ 放宽的**上限**：链上两层宿主仍拒。只同步最内层会把外层那份旧 `content_template` 留在账上
    ///（外层宿主照旧画上一轮的行），两档不等价。
    #[test]
    fn gate_rejects_a_double_inner_host_chain() {
        let mut c = gate_case();
        c.components = wrapped("ScrollView", wrapped("ScrollView", tree(&NEW_ROWS, master())));
        assert!(plan(&c).is_none(), "⑧：两层宿主链上只接了最内层那条腿，外层会停在旧模板");
        // 混排同形：外层换成另一个宿主也照样拒（与两层 ScrollView 是同一个拒因，不是名单遗漏）。
        let mut mixed = gate_case();
        mixed.components = wrapped("Splitter", wrapped("ScrollView", tree(&NEW_ROWS, master())));
        assert!(plan(&mixed).is_none(), "⑧：外层 Splitter + 内层 ScrollView 仍是一条没接上的腿");
    }

    /// **判据⑧b**（M106·X1 新增）：宿主轮次里行子树再嵌一个内层宿主 ⇒ 拒。
    ///
    /// 成因不在锚点的宿主链（那条已由 ⑧ 看过），而在宿主的复用账：`reuse_or_build` 命中旧实例时只
    /// 刷矩形 + 补推烘值，**不换那个嵌套宿主的 `content_template` 快照** ⇒ 那一行永远画上一轮。
    /// 同形态在非宿主轮次是合法的（行里自己嵌一个 ScrollView 照常建件），故本例同时钉住两面。
    ///
    /// ⚠ 靶子必须落在**反查账上已有**的节点（把行内那个 Label 换成宿主 tag）：闸门对注入子树的扫描是按
    /// `repeater_item_index` 的 id 逐个送的（`collect_scope_nodes`），凭空白一个账外节点它看不见——
    /// 而真机的行子树后代全在账上，那种写法才是本判据要拦的。
    #[test]
    fn gate_rejects_a_host_nested_inside_a_hosted_row() {
        let nest = |host: &str, wrapped_in_scrollview: bool| {
            let mut c = gate_case();
            let rows = tree(&NEW_ROWS, master());
            c.components = if wrapped_in_scrollview { wrapped("ScrollView", rows) } else { rows };
            node_mut(&mut c.components, FID + 101).unwrap().tag = host.to_string();
            c
        };
        assert!(plan(&nest("Badge", true)).is_none(), "⑧b：行里嵌 Badge，宿主复用账不会换它的模板");
        assert!(plan(&nest("ScrollView", true)).is_none(), "⑧b：行里再嵌 ScrollView 同形");
        assert!(plan(&nest("Tab", true)).is_none(), "⑧b：行里嵌 Tab 同形");
        // 反面：同样的嵌套只在宿主轮次才拦 —— 非宿主轮次里那是普通子树，不得误杀。
        assert!(plan(&nest("ScrollView", false)).is_some(), "⑧b 只该在宿主轮次累加，普通页面的行内 ScrollView 不该挡路");
    }

    /// ⑧ 的边界：只拦 [`WidgetFactory::inner_host_tag`] 那份名单，普通容器里照常放行。
    /// 误杀「Repeater 套在分组面板里」这类最常见写法的代价是收益面归零，故必须钉住反面。
    #[test]
    fn gate_admits_the_same_shape_under_a_plain_container() {
        for plain in ["VLayout", "HLayout", "GridLayout", "StackLayout"] {
            let mut c = gate_case();
            c.components = wrapped(plain, tree(&NEW_ROWS, master()));
            assert!(plan(&c).is_some(), "⑧ 只拦内层宿主名单，{plain} 不该挡路");
        }
    }

    #[test]
    fn gate_rejects_survivor_that_changed_slot() {
        let mut c = gate_case();
        // 手工造「按业务 key 复用」的形态：前两行对调槽位，id 仍保号——正是 B 阶段
        // 「集合比而非前缀长」那条设计要挡住的场景。
        for base in [FID + 100, FID + 120] {
            for id in [base, base + 1] {
                let (r, slot) = *c.new_index.get(&id).unwrap();
                c.new_index.insert(id, (r, if slot == 0 { 1 } else { 0 }));
            }
        }
        assert!(plan(&c).is_none(), "③：保号却换槽 ⇒ 复用的不是原来那一行的件");
    }

    #[test]
    fn gate_rejects_when_accounting_outstrips_tree() {
        let mut c = gate_case();
        c.new_index.insert(FID + 999, (RID, 5)); // 账上有 id，树上无节点
        assert!(plan(&c).is_none(), "③：delta 与组件树已对不上账");
    }

    #[test]
    fn gate_rejects_floating_host_inside_injected_subtree() {
        let mut c = gate_case();
        node_mut(&mut c.components, FID + 100).unwrap().tag = "Dialog".to_string();
        assert!(plan(&c).is_none(), "④：浮层的开合与摆位只在全量档那条腿里，增量档不跑它");
    }

    #[test]
    fn gate_rejects_residual_binding_on_baked_node() {
        let mut c = gate_case();
        node_mut(&mut c.components, FID + 101)
            .unwrap()
            .attributes
            .insert("text".to_string(), AttrValue::Interpolation("nope".to_string()));
        assert!(plan(&c).is_none(), "⑤：增量档省掉的正是 RE-SYNC 那条腿，残留绑定必须回落");
    }

    /// **M106·X2b**：⑤b 整体撤销 —— 布局族（含几何轴）上的行绑定一律不再构成拒因。
    ///
    /// 拦下集清空后，这条测只能正证「放行」（改造前它钉的是「只放几何轴」那条分界线）。逐个属性名
    /// 钉而不是只钉一位，是为了防「某一位被重新加回拦下集」——那种返工的症状是相关页面静默回落
    /// 整页重建（perf 行里只多一条可读拒因），比画错好查但仍会抵消 M106 的全部收益。
    /// 属性名的取值口径见 [`WidgetFactory::is_layout_attr`] 那张 23 键表（经 kebab→snake 归一）。
    #[test]
    fn gate_admits_row_bound_layout_family_now_that_style_churn_recuts_those_rows() {
        for name in [
            "padding",
            "padding-left",
            "margin-top",
            "space",
            "gap",
            "weight",
            "min-width",
            "opacity",
            "width",
            "height",
            "x",
        ] {
            let mut m = master();
            m.attributes.insert(name.to_string(), AttrValue::Interpolation("pad".to_string()));
            let mut c = gate_case();
            c.components = tree(&NEW_ROWS, m);
            assert!(plan(&c).is_some(), "⑤b 已撤销：母版上 {name} 带行绑定不该再回落整页（它归 C 的样式重切腿）");
        }
    }

    /// **M106·X2a**：⑤b 的第三条界线 —— `hidden` 既不是「只经 locate 解算再由 `apply_widget_rect` 落件」
    /// 的几何轴，也不是靠指纹补推的普通布局族，它**决定件存不存在**（主递归命中即整棵子树不建件、
    /// 不注册绑定）。这类行绑定拦得住却无从补推，正解是 C 的 [`WidgetFactory::reconcile_visibility`]
    /// 把它重切回 created/removed 两列去建/摘，故母版上的 `hidden: {{…}}` 必须放行 —— 否则「Repeater
    /// 行内条件显隐」这条真机最常见的写法整页白回落（Roadmap M106·X2 立项要还的那笔欠债）。
    #[test]
    fn gate_admits_row_bound_hidden_on_master_because_visibility_is_reconciled_in_c() {
        // 表达式形态（`if`/`else` 折叠出的正是这种）。X2a 当时还带一条 `opacity` 反证来钉住「本例外≠整体
        // 放宽」；M106·X2b 撤销⑤b/⑤c 后那半边反证作废（改由上面两条 admit 测正证），而「闸门仍然拦得
        // 住东西」那条通用反证继续由 `gate_rejects_residual_binding_on_baked_node` 承担。
        let mut m = master();
        m.attributes.insert("hidden".to_string(), AttrValue::Expression("off".to_string()));
        let mut c = gate_case();
        c.components = tree(&NEW_ROWS, m);
        assert!(plan(&c).is_some(), "⑤b 例外：`hidden` 带的行绑定由 C 的可见性重切腿接住，不该回落");
    }

    /// **M106·X2b**：⑤c 同⑤b 一起撤销 —— 四张伪类表上的行绑定不再是拒因。
    ///
    /// 四位各钉一遍且刻意用**非布局族**的属性名（`background-color` / `color` 一类）：伪类表在样式
    /// 指纹里是**整表**计入的，不受根表那条 `is_style_axis_attr` 筛选影响——那正是本腿与⑤b 旧判据
    /// 口径不同的地方（`baked_attrs_of` 只读根表，而本腿读得着伪类）。
    #[test]
    fn gate_admits_row_bound_pseudo_class_table_now_that_style_churn_recuts_those_rows() {
        let mut by_hover = master();
        by_hover
            .hover_attributes
            .insert("background-color".to_string(), AttrValue::Interpolation("c".to_string()));
        let mut by_clicked = master();
        by_clicked
            .clicked_attributes
            .insert("color".to_string(), AttrValue::Interpolation("c".to_string()));
        let mut by_pressed = master();
        by_pressed
            .pressed_attributes
            .insert("border-color".to_string(), AttrValue::Interpolation("c".to_string()));
        let mut by_active = master();
        by_active
            .active_attributes
            .insert("font-size".to_string(), AttrValue::Interpolation("c".to_string()));
        for (tag, m) in [("hover", by_hover), ("clicked", by_clicked), ("pressed", by_pressed), ("active", by_active)] {
            let mut c = gate_case();
            c.components = tree(&NEW_ROWS, m);
            assert!(plan(&c).is_some(), "⑤c 已撤销：:{tag} 表上的行绑定改由样式指纹接住，不该回落整页");
        }
    }

    #[test]
    fn gate_rejects_when_churn_overshoots_the_page() {
        let mut c = gate_case();
        // 同一批变化，但整页只有 3 件：2/3 超过 3/5 ⇒ 增量对账本身不比整树重建便宜。
        c.page_size = 3;
        assert!(plan(&c).is_none(), "⑦：分母取整页件数（与 Roadmap 字面的口径差写在函数文档里）");
    }

    /// **M106·X2b 的定集**：样式面 = 根表里的布局族成员（去掉几何轴与 `hidden`）+ 四张伪类表**整表**。
    ///
    /// 钉到**键名单逐字相等**而不是只钉「改了就不等」，是因为这份名单漂了的症状是「某类属性静默
    /// 停在旧值」——与改造前一模一样，而闸门已不再拦、端到端例也不覆盖每一位，因而再也看不出来。
    /// 前缀序号同时钉住排序稳定性（五张 `HashMap` 迭代序不保证一致，不排序就会把一字未改比成不等）。
    #[test]
    fn style_face_covers_layout_family_and_pseudo_classes_only() {
        let mut n = Component::new("VLayout".to_string());
        n.id = FID + 900;
        for (k, v) in [
            ("padding-left", AttrValue::Number(4.0, Some("px".to_string()))),
            ("opacity", AttrValue::String("0.5".to_string())),
            ("weight", AttrValue::Weight(1)),
            ("width", AttrValue::MatchParent),
            ("height", AttrValue::Number(40.0, Some("px".to_string()))),
            ("hidden", AttrValue::Bool(true)),
            ("text", AttrValue::String("标题".to_string())),
            ("background-color", AttrValue::String("#eeeeee".to_string())),
        ] {
            n.attributes.insert(k.to_string(), v);
        }
        n.hover_attributes.insert("background-color".to_string(), AttrValue::String("#ffffff".to_string()));
        n.active_attributes.insert("color".to_string(), AttrValue::String("#000000".to_string()));

        let keys: Vec<String> = WidgetFactory::style_fingerprint_of(&n).into_iter().map(|(k, _)| k).collect();
        assert_eq!(
            keys,
            vec![
                "0:opacity".to_string(),
                "0:padding_left".to_string(),
                "0:weight".to_string(),
                "1:background_color".to_string(),
                "4:color".to_string(),
            ],
            "样式面名单漂了：根表只该留布局族（去几何轴、去 hidden），伪类表按表序号前缀整表计入且须有序"
        );

        // 值参与比较（不是只看键）：改 padding 的值 ⇒ 指纹不等 ⇒ 那一行会被重造。
        let mut bumped = n.clone();
        bumped.attributes.insert("padding-left".to_string(), AttrValue::Number(24.0, Some("px".to_string())));
        assert_ne!(
            WidgetFactory::style_fingerprint_of(&n),
            WidgetFactory::style_fingerprint_of(&bumped),
            "只改样式值而键名未变 ⇒ 指纹看不见，重造腿恒不触发（X2b 就白做了）"
        );

        // 三种「不该被看见」各钉一遍：它们分别由可见性重切腿与 `apply_widget_rect` 负责，
        // 算进样式面会把同一行摘建两遍（与 `hidden` 那条「同进退」的约定直接冲突）。
        let mut unhidden = n.clone();
        unhidden.attributes.insert("hidden".to_string(), AttrValue::Bool(false));
        assert_eq!(
            WidgetFactory::style_fingerprint_of(&n),
            WidgetFactory::style_fingerprint_of(&unhidden),
            "`hidden` 混进了样式面 ⇒ 同一行被可见性腿与样式腿各摘建一遍"
        );
        let mut taller = n.clone();
        taller.attributes.insert("height".to_string(), AttrValue::Number(80.0, Some("px".to_string())));
        assert_eq!(
            WidgetFactory::style_fingerprint_of(&n),
            WidgetFactory::style_fingerprint_of(&taller),
            "几何轴混进了样式面 ⇒ 动画页每帧重建，反噬增量收益"
        );
        let mut retitled = n.clone();
        retitled.attributes.insert("text".to_string(), AttrValue::String("新标题".to_string()));
        assert_eq!(
            WidgetFactory::style_fingerprint_of(&n),
            WidgetFactory::style_fingerprint_of(&retitled),
            "文本混进了样式面 ⇒ 最常见的改文案也去重建，而 survivor 腿本来推得动它"
        );

        // 同名不串表：同一个属性名同时出现在根表与伪类表时必须是两个条目——五张 HashMap 完全可以
        // 写同一个名字而值不同，不带表序号前缀就会把它们比成同一个条目（伪类那一次变化就漏了）。
        let mut also_hover = n.clone();
        also_hover
            .hover_attributes
            .insert("padding-left".to_string(), AttrValue::Number(8.0, Some("px".to_string())));
        let hk: Vec<String> = WidgetFactory::style_fingerprint_of(&also_hover).into_iter().map(|(k, _)| k).collect();
        assert!(
            hk.contains(&"0:padding_left".to_string()) && hk.contains(&"1:padding_left".to_string()),
            "伪类表序号前缀丢了（根表与 :hover 的同名条目串成一个）：{hk:?}"
        );
    }

    // ==================== 二）端到端档：两档必须画出同一页 ====================

    /// 页面骨架：head / Repeater / foot。head 与 foot 是「作用域之外」的靶子——增量档里
    /// 它们既不该被销毁重建（判据 1），又必须跟着行增删位移（C 的 leg 2b，判据 3 的地基）。
    const PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    Repeater { model: {{words}}
        VLayout { width: match_parent height: 40px background-color: #eeeeee
            Label { text: {{title}} width: match_parent height: 20px }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    struct IncPage;
    impl View for IncPage {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ui/__test_repeater_incremental"
        }
    }
    #[async_trait::async_trait]
    impl CallbackHandler for IncPage {}

    /// 建页并登记：形状照 `grid_delegate_e2e_tests::stage`，只把委托件换成 Repeater。
    fn stage(dsl: &str) -> (ViewId, u64) {
        let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&comps, 1200, 900);
        let rid = find_tag(&comps, "Repeater").expect("页里应有 Repeater 节点");

        let mut registry = WidgetRegistry::new();
        let mut handlers = HashMap::new();
        let mut fields = HashMap::new();
        let mut reverse = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr = HashMap::new();
        let mut layout = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(Box::new(IncPage) as Box<dyn View>));
        let view_id = next_test_view_id();
        let mut info = ViewInfo::new(
            view_id,
            "IncPage".to_string(),
            "ui/__test_repeater_incremental".to_string(),
            comps,
            layouts,
            Arc::new(std::sync::Mutex::new(registry)),
        )
        .with_view_data(Some(view_ref), handlers, fields, options, attr);
        info.window_width = 1200;
        info.window_height = 900;
        VIEW_REGISTRY.write().unwrap().register(info);
        (view_id, rid)
    }

    fn find_tag(nodes: &[Component], tag: &str) -> Option<u64> {
        for n in nodes {
            if n.tag == tag {
                return Some(n.id);
            }
            if let Some(h) = find_tag(&n.children, tag) {
                return Some(h);
            }
        }
        None
    }

    /// 同 `find_tag`，但收全部命中（真机夹具页里有两个 Repeater）。
    fn find_all_tag(nodes: &[Component], tag: &str) -> Vec<u64> {
        let mut out = Vec::new();
        for n in nodes {
            if n.tag == tag {
                out.push(n.id);
            }
            out.extend(find_all_tag(&n.children, tag));
        }
        out
    }

    /// 按字面 `text` 反查节点 id：head / foot 靠它区分，不必给 DSL 另造 id 属性。
    fn find_text(nodes: &[Component], want: &str) -> Option<u64> {
        for n in nodes {
            if let Some(AttrValue::String(s)) = n.attributes.get("text")
                && s == want {
                    return Some(n.id);
                }
            if let Some(h) = find_text(&n.children, want) {
                return Some(h);
            }
        }
        None
    }

    fn tree_of(view_id: ViewId) -> Vec<Component> {
        VIEW_REGISTRY.read().unwrap().get(view_id).map(|vi| vi.components.clone()).unwrap_or_default()
    }

    /// 注入行的根 id（按树上出现顺序 = 行序）。页面根与行根同为 `VLayout`，但行根是根的**直接子**。
    fn row_ids(view_id: ViewId) -> Vec<u64> {
        tree_of(view_id)
            .first()
            .map(|root| root.children.iter().filter(|c| c.tag == "VLayout").map(|c| c.id).collect())
            .unwrap_or_default()
    }
    /// 每行注入件的第一个子件（模板里唯一那张）的 id —— 文本轴与样式轴的读数对象。
    /// `PAGE`/`HIDDEN_PAGE` 里那是 Label，`STYLE_PAGE` 里那是 Button（形状相同，故共用本助手）。
    fn row_label_ids(view_id: ViewId) -> Vec<u64> {
        tree_of(view_id)
            .first()
            .map(|root| {
                root.children
                    .iter()
                    .filter(|c| c.tag == "VLayout")
                    .filter_map(|c| c.children.first().map(|l| l.id))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn reg_of(view_id: ViewId) -> Arc<Mutex<WidgetRegistry>> {
        VIEW_REGISTRY.read().unwrap().get(view_id).expect("视图应在").widget_registry.clone()
    }
    fn ptr_of(view_id: ViewId, id: u64) -> Option<crate::component::widget::widget_trait::WidgetPtr> {
        reg_of(view_id).lock().unwrap().get(id)
    }
    fn alive(view_id: ViewId, ids: &[u64]) -> usize {
        let reg = reg_of(view_id);
        let g = reg.lock().unwrap();
        ids.iter().filter(|id| g.get(**id).is_some()).count()
    }
    fn widget_count(view_id: ViewId) -> usize {
        reg_of(view_id).lock().unwrap().len()
    }
    fn y_of(view_id: ViewId, id: u64) -> f32 {
        ptr_of(view_id, id).expect("件应在").lock().unwrap().get_position().1
    }
    fn item_index(view_id: ViewId) -> HashMap<u64, (u64, usize)> {
        VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().repeater_item_index.clone()
    }

    /// 喂一轮数据给生产的展开入口（真机由 `sync_view_data` 的 Repeater 腿同一条路调用）。
    fn expand(view_id: ViewId, rid: u64, names: &[&str]) {
        WidgetFactory::expand_repeater_content(view_id, &[(rid, rows(names))]);
    }

    /// 判据 1 + 2 + 3 的正面：3→4 行**只**新建第 4 行那两个件，作用域外的实例一律原地守恒，
    /// 反查账与几何跟着新行补齐。
    #[tokio::test]
    async fn growth_reuses_every_survivor_and_extends_the_ledger() {
        let (view_id, rid) = stage(PAGE);
        expand(view_id, rid, &["A", "B", "C"]);
        let head = find_text(&tree_of(view_id), "头部").expect("head 节点应在");
        let foot = find_text(&tree_of(view_id), "尾部").expect("foot 节点应在");
        let before = row_ids(view_id);
        assert_eq!(before.len(), 3, "首轮该烘出 3 行");
        let head_ptr = ptr_of(view_id, head).expect("head 件应在");
        let foot_ptr = ptr_of(view_id, foot).expect("foot 件应在");
        let row_ptrs: Vec<_> = before.iter().map(|id| ptr_of(view_id, *id).expect("行根件应在")).collect();
        let foot_y_before = y_of(view_id, foot);
        let widgets_before = widget_count(view_id);

        expand(view_id, rid, &["A", "B", "C", "D"]);
        let after = row_ids(view_id);
        assert_eq!(after.len(), 4, "第 4 行没注入");
        assert_eq!(&after[..3], &before[..], "前 3 行的 id 没保号");
        // 判据 1 用 `Arc::ptr_eq` 而不是件数相等：后者挡不住「销毁后又建出一张同名同 id 的新件」。
        assert!(Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()), "head 件被换掉 ⇒ 本轮走的是整树重建");
        assert!(Arc::ptr_eq(&foot_ptr, &ptr_of(view_id, foot).unwrap()), "foot 件被换掉 ⇒ 同上");
        for (i, p) in row_ptrs.iter().enumerate() {
            assert!(Arc::ptr_eq(p, &ptr_of(view_id, after[i]).unwrap()), "第 {i} 行的件实例被换掉了");
        }
        // 件数只该涨一行（2 件）+ 至多一张锚点件补建，绝不是整页规模。
        assert!(
            widget_count(view_id) - widgets_before <= 4,
            "3→4 行件数从 {widgets_before} 涨到 {} ⇒ 增量档没省到建件",
            widget_count(view_id)
        );
        // 判据 2：新行进了反查账（点到第 4 行还能查出 item_index=3）。
        let idx = item_index(view_id);
        let last = *after.last().unwrap();
        assert_eq!(idx.get(&last), Some(&(rid, 3usize)), "新行没进反查表");
        assert!(ptr_of(view_id, last).is_some(), "第 4 行的 widget 没建出来");
        // leg 2b：作用域外的几何必须补刷（一行 40px + 间距 10px，foot 至少下移一行的量）。
        let foot_y_after = y_of(view_id, foot);
        assert!(
            foot_y_after - foot_y_before > 20.0,
            "foot 未随新增行下移：{foot_y_before} → {foot_y_after} ⇒ 增量档漏了作用域外几何"
        );
        // 烘值指纹账建起来了（survivor 的同值跳过与下轮换值重推都依赖它）。
        let booked = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().baked_fingerprints.len();
        assert!(booked >= 6, "烘值指纹只记了 {booked} 条 ⇒ 下一轮同值会整批白推");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 判据 1 + 2 的反面：4→2 行必须把尾部的件与账一起摘掉，且仍不碰作用域外的实例。
    #[tokio::test]
    async fn shrink_drops_tail_widgets_and_pulls_the_ancestor_back() {
        let (view_id, rid) = stage(PAGE);
        expand(view_id, rid, &["A", "B", "C", "D"]);
        let head = find_text(&tree_of(view_id), "头部").unwrap();
        let foot = find_text(&tree_of(view_id), "尾部").unwrap();
        let head_ptr = ptr_of(view_id, head).unwrap();
        let foot_y_before = y_of(view_id, foot);
        let gone: Vec<u64> = {
            let mut v: Vec<u64> = item_index(view_id)
                .iter()
                .filter(|(_, (r, i))| *r == rid && *i >= 2)
                .map(|(id, _)| *id)
                .collect();
            v.sort_unstable();
            v
        };
        assert_eq!(gone.len(), 4, "第 3、4 行各 2 个 id 都该在册");

        expand(view_id, rid, &["A", "B"]);
        assert_eq!(row_ids(view_id).len(), 2, "树上的行数没跟着收");
        assert_eq!(alive(view_id, &gone), 0, "被删行的 widget 仍存活 ⇒ 增量档没摘干净");
        assert!(
            item_index(view_id).iter().all(|(_, (r, i))| !(*r == rid && *i >= 2)),
            "反查表留着已删行 ⇒ 点到销毁件还能查出旧行号"
        );
        assert!(Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()), "收行也走成了整树重建");
        let foot_y_after = y_of(view_id, foot);
        assert!(foot_y_before - foot_y_after > 20.0, "foot 没随行数收回：{foot_y_before} → {foot_y_after}");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// ⑤ 类漏烘的照妖镜：行数不变、只换文本 ⇒ delta 三列全空，只有 A 的指纹账能把它推到活件上。
    #[tokio::test]
    async fn value_change_with_stable_ids_reaches_the_live_widget() {
        let (view_id, rid) = stage(PAGE);
        expand(view_id, rid, &["A", "B", "C"]);
        let rows_before = row_ids(view_id);
        let labels = row_label_ids(view_id);
        let ptrs: Vec<_> = rows_before.iter().map(|id| ptr_of(view_id, *id).unwrap()).collect();

        expand(view_id, rid, &["A2", "B2", "C2"]);
        assert_eq!(row_ids(view_id), rows_before, "同数换值把行 id 翻新了 ⇒ 走成了整树重建");
        for (i, p) in ptrs.iter().enumerate() {
            assert!(Arc::ptr_eq(p, &ptr_of(view_id, rows_before[i]).unwrap()), "第 {i} 行的件实例被换掉");
        }
        let texts: Vec<String> = labels
            .iter()
            .map(|id| {
                let w = ptr_of(view_id, *id).expect("行内 Label 件应在");
                let g = w.lock().unwrap();
                g.as_any().downcast_ref::<Label>().expect("应为 Label 件").get_text().to_string()
            })
            .collect();
        assert_eq!(
            texts,
            vec!["A2".to_string(), "B2".to_string(), "C2".to_string()],
            "同数换值没推到活件上 ⇒ 烘值指纹账失守（画面停在旧文案，正是 Roadmap 判据 4 要防的）"
        );
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// C 自己那道前置复核（闸门之外）：`survivor` 里有 id 在件表查无实例 ⇒ 整轮返 `false` 交调用方
    /// 回落，且回落前不得把件表改坏。⚠ 本函数确实在复核之前就把两棵树写进了 `ViewInfo`——那是无害的
    /// （紧随的全量档会按同一份 `components`/`layouts` 重写并覆盖），件表才是不能被半改的那一份。
    #[tokio::test]
    async fn incremental_entry_bails_out_when_the_ledger_lies() {
        let (view_id, rid) = stage(PAGE);
        expand(view_id, rid, &["A", "B"]);
        let comps = tree_of(view_id);
        let layouts = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().layout_results.clone();
        let head = find_text(&comps, "头部").unwrap();
        let head_ptr = ptr_of(view_id, head).unwrap();
        let before = widget_count(view_id);
        let delta = RepeaterDelta {
            created: Vec::new(),
            survivor: vec![head, 12_345_678], // 后者件表查无此件
            removed: Vec::new(),
            slot_of: HashMap::new(),
            index_aligned: true,
            host: None,
        };
        assert!(
            WidgetFactory::build_widgets_incremental_for_view_sync(view_id, &comps, &layouts, &delta).is_err(),
            "账对不上必须返回 Err 交调用方回落全量"
        );
        assert_eq!(widget_count(view_id), before, "回落前件表已被改动 ⇒ 半途失败不再等价");
        assert!(Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()), "head 件被复核之外的腿换掉了");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 与 `PAGE` 同形，只把 Repeater 从顶层挪进 `ScrollView` 的内层容器 —— 这正是真机夹具
    /// `huiyu-gui-example/assets/ui/ac/repeater.ui` 的写法（示例页的滚动列表几乎都长这样）。
    const SCROLL_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    ScrollView { width: match_parent height: 300px background-color: #f0f2f5
        VLayout { width: match_parent height: wrap_content space: 10px
            Repeater { model: {{words}}
                VLayout { width: match_parent height: 40px background-color: #eeeeee
                    Label { text: {{title}} width: match_parent height: 20px }
                }
            }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    /// 同上但**两个** Repeater（真机夹具就是一个顶层项集 + 一个分组集）：首轮两个都无旧账 ⇒
    /// 判据① 拒（变化的有 2 个）⇒ 首轮走全量。这正是真机 f0/f1 的形状。
    const SCROLL_PAGE2: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    ScrollView { width: match_parent height: 500px background-color: #f0f2f5
        VLayout { width: match_parent height: wrap_content space: 10px
            Repeater { model: {{words}}
                VLayout { width: match_parent height: 40px background-color: #eeeeee
                    Label { text: {{title}} width: match_parent height: 20px }
                }
            }
            Repeater { model: {{words}}
                HLayout { width: match_parent height: 40px background-color: #dddddd
                    Label { text: {{title}} width: 100px height: 20px }
                }
            }
            Label { text: "尾部" width: match_parent height: 40px }
        }
    }
}"#;

    /// 某 rid 本轮在反查账里的全部注入 id（行根 + 其内件，按 id 升序）。
    fn injected_ids(view_id: ViewId, rid: u64) -> Vec<u64> {
        let mut v: Vec<u64> = item_index(view_id)
            .iter()
            .filter(|(_, (r, _))| *r == rid)
            .map(|(id, _)| *id)
            .collect();
        v.sort_unstable();
        v
    }

    /// 宿主 `ScrollView` 自己那批内容件的账（`inner_widget_entries` 会顺带触发一次
    /// `ensure_content_widgets`，口径与渲染腿一致）。每次重新取 `ptr_of`：全量档会换掉宿主实例。
    fn host_entries(view_id: ViewId, sv: u64) -> Vec<(u64, crate::component::widget::widget_trait::WidgetPtr)> {
        use crate::component::widget::scrollview::ScrollView;
        let ptr = ptr_of(view_id, sv).expect("ScrollView 宿主件应在主注册表");
        let g = ptr.lock().unwrap();
        let scroll = g
            .as_any()
            .downcast_ref::<ScrollView>()
            .expect("该件应为 ScrollView");
        scroll.inner_widget_entries()
    }
    fn host_ids(view_id: ViewId, sv: u64) -> std::collections::HashSet<u64> {
        host_entries(view_id, sv).into_iter().map(|(id, _)| id).collect()
    }
    /// 宿主账上某个 id 的实例（拿不到 = 那一行没被宿主建出来，屏幕上它就不存在）。
    fn host_ptr(view_id: ViewId, sv: u64, id: u64) -> Option<crate::component::widget::widget_trait::WidgetPtr> {
        host_entries(view_id, sv).into_iter().find(|(k, _)| *k == id).map(|(_, w)| w)
    }

    /// 宿主内层那批注入行的 `(行根, 行内件)`，按行序。
    ///
    /// `row_ids` / `row_label_ids` 只看「页面根的直接子」，而 `SCROLL_PAGE` 的行藏在 `ScrollView` 的
    /// 内层容器里；本助手按「锚点的后继兄弟」取行（那正是 `expand_repeaters_in` 的注入位置），再拿
    /// 反查账过滤掉 foot 那类非注入兄弟 ⇒ 不依赖行 id 的大小关系。
    fn hosted_row_pairs(view_id: ViewId, rid: u64) -> Vec<(u64, u64)> {
        fn walk(nodes: &[Component], rid: u64, idx: &HashMap<u64, (u64, usize)>, out: &mut Vec<(u64, u64)>) -> bool {
            for (i, n) in nodes.iter().enumerate() {
                if n.id == rid {
                    for row in &nodes[i + 1..] {
                        // 只认「锚点属于本 rid」的行：一个宿主里挂两个 Repeater（真机夹具 `ui/ac/repeater` 就这么写）
                        // 时，后一组同样躺在前一组锚点的后继兄弟里，不按 rid 过滤会把它们误当本组行收下。
                        if !matches!(idx.get(&row.id), Some((r, _)) if *r == rid) {
                            continue;
                        }
                        let Some(leaf) = row
                            .children
                            .iter()
                            .find(|c| matches!(idx.get(&c.id), Some((r, _)) if *r == rid))
                        else {
                            continue;
                        };
                        out.push((row.id, leaf.id));
                    }
                    return true;
                }
                if walk(&n.children, rid, idx, out) {
                    return true;
                }
            }
            false
        }
        let idx = item_index(view_id);
        let mut out = Vec::new();
        walk(&tree_of(view_id), rid, &idx, &mut out);
        out.sort_by_key(|(root, _)| idx.get(root).map(|(_, slot)| *slot).unwrap_or(usize::MAX));
        out
    }

    /// 宿主内层账的**画面读数**：`(件 id, x, y, 宽, 高, 文本)`。这六项就是本帧要往屏上贴的东西
    /// （判据 3 的等价口径），而 `inner_widget_entries` 的序随哈希走 ⇒ 必须按 id 排好再比。
    /// 坐标取整到 0.1px：两档走的是同一套浮点算式，真出现亚像素差才是该红的时候。
    fn host_readings(view_id: ViewId, sv: u64) -> Vec<(u64, i32, i32, i32, i32, String)> {
        let mut v: Vec<(u64, i32, i32, i32, i32, String)> = host_entries(view_id, sv)
            .into_iter()
            .map(|(id, w)| {
                let g = w.lock().unwrap();
                let (x, y) = g.get_position();
                let (ww, hh) = g.get_size();
                let text = g
                    .as_any()
                    .downcast_ref::<Label>()
                    .map(|l| l.get_text().to_string())
                    .unwrap_or_default();
                (
                    id,
                    (x * 10.0).round() as i32,
                    (y * 10.0).round() as i32,
                    (ww * 10.0).round() as i32,
                    (hh * 10.0).round() as i32,
                    text,
                )
            })
            .collect();
        v.sort_by_key(|r| r.0);
        v
    }

    /// **M106·E 真机复采抓出的第一个范围缺陷**（钉成回归，不必等 release 重建 + 真机再采一轮）：
    ///
    /// 真机上闸门五轮全放行（`created=4/removed=0/survivor=16…`），五轮却全落空于
    /// `survivor-unbuilt`。根因不在 B 的差分、也不在 D 的闸门，而在 C 前置复核问的那张表：
    /// `build_widgets_recursive` 走到 `ScrollView` 就止步（原文注释「内部自行渲染子组件……不走主
    /// 递归」），行件由宿主的 `cached_widget_map` 自持；而 `WidgetRegistry::contains`/`get` 只查
    /// 顶层 `widgets`（`widget_trait.rs` 里 `find_nested_widget` 的说明就是这条既有口径：
    /// ScrollView / TabControl / Splitter「都持有不进主注册表的内部子件」）⇒ 嵌在宿主里的注入件
    /// 恒被判「没建过件」，增量档在第一道复核就回落整树重建。
    ///
    /// ⚠ **M106·X1 之后本例钉的是另一半**：C 只信 `delta.host` 这一个信号。真机路径上单层 ScrollView
    /// 已由 ⑧ 放行并带上宿主 id（见 `scrollview_hosted_rows_are_reconciled_inside_the_host`），宿主账
    /// 由此并入「有没有实例」那道判定；而本例送的是 `host: None`——即「有人绕过闸门直调 C、把宿主
    /// 内层的行当成普通件塞进来」。那种账必须照旧落空于 `survivor-unbuilt`，绝不能悄悄把行建进
    /// 主表（那正是真机第二缺陷的成因：建进渲染器不看的那张表 = 新行不上屏）。
    #[tokio::test]
    async fn scrollview_hosted_survivors_are_invisible_to_the_incremental_entry() {
        let (view_id, rid1) = stage(SCROLL_PAGE2);
        let rid2 = {
            let both = find_all_tag(&tree_of(view_id), "Repeater");
            assert_eq!(both.len(), 2, "夹具页该有两个 Repeater（真机同形）");
            both[1]
        };
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        // 首轮：两个 Repeater 同时展开 ⇒ 闸门① 拒 ⇒ 整树重建（行件进宿主缓存、不进主表）。
        WidgetFactory::expand_repeater_content(view_id, &[(rid1, rows(&["A", "B", "C"])), (rid2, rows(&["X", "Y"]))]);
        let ids = injected_ids(view_id, rid1);
        assert_eq!(ids.len(), 6, "3 行 × 2 件都该进反查账，实得 {}", ids.len());
        assert_eq!(alive(view_id, &ids), 0, "全量档竟把宿主内层行件建进了主表 ⇒ 盲区前提变了");
        assert!(!ids.is_empty() && ids.iter().all(|id| host_ids(view_id, sv).contains(id)), "全量档的行件应在宿主缓存里（否则本例靶子不成立）");

        // 次轮：只有一个 Repeater 变化 ⇒ 闸门放行；C 的前置复核却在主表查不到那些 survivor。
        WidgetFactory::expand_repeater_content(view_id, &[(rid1, rows(&["A", "B", "C", "D"])), (rid2, rows(&["X", "Y"]))]);
        let ids = injected_ids(view_id, rid1);
        let comps = tree_of(view_id);
        let layouts = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().layout_results.clone();
        let delta = RepeaterDelta {
            created: Vec::new(),
            survivor: ids.clone(),
            removed: Vec::new(),
            slot_of: HashMap::new(),
            index_aligned: true,
            host: None,
        };
        assert_eq!(
            WidgetFactory::build_widgets_incremental_for_view_sync(view_id, &comps, &layouts, &delta).err(),
            Some("survivor-unbuilt"),
            "宿主内层的 survivor 必须落空在 survivor-unbuilt，而不是别的阶段名（真机 perf 行读到的就是它）"
        );
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// **M106·E 真机没暴露、却更严重的那一条 —— 已由判据⑧ 堵住（M106·F）**：单 Repeater 嵌在
    /// `ScrollView` 里时，首轮就只有一个变化的 Repeater ⇒ 闸门① 曾放行，C 也不会落空（survivor 空）
    /// ⇒ **增量档自认做成了**：它把行件建进主注册表。可画面渲染的不是那张表——`create_widget("ScrollView")`
    /// 在建件当时把 `component.children` 快照进 `set_content_template`（`widget_trait.rs` 的 ScrollView 臂），
    /// 行件靠宿主自持的 `cached_widget_map` 画；增量档既不重建宿主也不换它的模板 ⇒ 新行既不上屏也不
    /// 参与命中。判据 3「优化只改速度不改画面」在这类页面上直接红。
    ///
    /// **M106·X1 把它从「整类拒掉」换成「接上落地腿」**：⑧ 现在放行单层 ScrollView，C 的 2c 腿把新
    /// 内容子树送回宿主，由宿主自己重建内层账。本例因此改钉 X1 后的三条不变量（名字也改了）：
    /// 1. 行件**始终不进主表**（那张表渲染器不看，进去 = 双份画 / 漏画的源头）；
    /// 2. 新行进宿主账（= 屏幕上真有第 4 行，且烘的是新值）；
    /// 3. 老行的实例原地守恒（判据 1：滚动偏移 / 输入焦点 / 展开态都挂在实例上）。
    #[tokio::test]
    async fn scrollview_hosted_rows_are_reconciled_inside_the_host() {
        let (view_id, rid) = stage(SCROLL_PAGE);
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");

        // 首轮：3 行。不管走的哪档，行件都只能存在于宿主账上。
        expand(view_id, rid, &["A", "B", "C"]);
        let pairs = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs.len(), 3, "首轮该注入 3 行");
        let first: Vec<u64> = pairs.iter().flat_map(|(r, l)| [*r, *l]).collect();
        assert_eq!(first.len(), 6, "3 行 × 2 件");
        assert_eq!(alive(view_id, &first), 0, "行件漏进主注册表 ⇒ 宿主止步臂的前提变了，本例结论要重写");
        let host = host_ids(view_id, sv);
        assert!(first.iter().all(|id| host.contains(id)), "首轮行件没全在宿主缓存里");
        let roots: Vec<_> = pairs
            .iter()
            .map(|(r, _)| host_ptr(view_id, sv, *r).expect("行根件应在宿主账上"))
            .collect();
        let leaves: Vec<_> = pairs
            .iter()
            .map(|(_, l)| host_ptr(view_id, sv, *l).expect("行内件应在宿主账上"))
            .collect();

        // 增长轮 3→4：⑧ 放行 + 2c 落地 ⇒ 前 3 行原地存活，第 4 行由宿主新建。
        expand(view_id, rid, &["A", "B", "C", "D"]);
        let pairs2 = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs2.len(), 4, "第 4 行没注入");
        assert_eq!(&pairs2[..3], &pairs[..3], "宿主轮次把行 id 翻新了 ⇒ 这一轮走成了整树重建");
        let ids2 = injected_ids(view_id, rid);
        assert_eq!(ids2.len(), 8, "4 行 × 2 件");
        assert_eq!(alive(view_id, &ids2), 0, "增量档把行件塞进了主注册表 ⇒ 屏幕停在旧行集（真机第二缺陷）");
        let host2 = host_ids(view_id, sv);
        for (i, p) in roots.iter().enumerate() {
            let now = host_ptr(view_id, sv, pairs2[i].0).expect("第 3 行行根不在宿主账上");
            assert!(Arc::ptr_eq(p, &now), "第 {i} 行行根被重造 ⇒ 宿主的复用账没生效（滚动/焦点态会一起丢）");
        }
        for (i, p) in leaves.iter().enumerate() {
            let now = host_ptr(view_id, sv, pairs2[i].1).expect("第 3 行行内件不在宿主账上");
            assert!(Arc::ptr_eq(p, &now), "第 {i} 行的行内件被重造 ⇒ 复用表没送到建件臂");
        }
        let (new_root, new_leaf) = pairs2[3];
        assert!(host2.contains(&new_root) && host2.contains(&new_leaf), "第 4 行没进宿主缓存 ⇒ 屏幕上看不见它（判据 3 红灯）");
        let text = {
            let w = host_ptr(view_id, sv, new_leaf).expect("第 4 行行内件应在");
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<Label>().expect("该行内件应为 Label").get_text().to_string()
        };
        assert_eq!(text, "D", "宿主新建的第 4 行烘值不对");
        // 几何：新行排在第 3 行之下 ⇒ 宿主确实按新内容重算了内层布局（而不是停在旧缓存上）。
        let y_at = |id: u64| host_ptr(view_id, sv, id).unwrap().lock().unwrap().get_position().1;
        assert!(y_at(new_leaf) > y_at(pairs2[2].1), "第 4 行没排在第 3 行之下 ⇒ 内层布局没跟着行集重算");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 与 `SCROLL_PAGE` 同形，但行根是**透明** `VLayout`（无 background-color / border）——
    /// 真机聊天 / 会议纪要 / 参会人 Repeater 的行根写法。
    const TRANSPARENT_HOST_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    ScrollView { width: match_parent height: 300px background-color: #f0f2f5
        VLayout { width: match_parent height: wrap_content space: 10px
            Repeater { model: {{words}}
                VLayout { width: match_parent height: 40px
                    Label { text: {{title}} width: match_parent height: 20px }
                }
            }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    /// **M106·X3**：真机 Repeater 的透明行根（无 background-color / border）——`collect_all_widgets`
    /// 对无视觉容器不建 widget，故它们既不在主表、也不在宿主 `cached_widget_map`（`inner_live`）。
    /// 改造前可见性重切把它们一律判成 `survivor-unbuilt` ⇒ 增量腿整轮落空。本例钉住修复后的两条
    /// 不变量：① 增量轮真正做成（老行实例原地复用、新行进宿主账且烘值正确）；② 收尾默认局部刷新
    /// （只标脏宿主 `ScrollView`、不登记整帧重绘，非脏兄弟不进脏集）。
    #[tokio::test]
    async fn transparent_hosted_row_roots_reconcile_and_dirty_only_the_host() {
        let (view_id, rid) = stage(TRANSPARENT_HOST_PAGE);
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        let head = find_text(&tree_of(view_id), "头部").expect("head 节点应在");

        expand(view_id, rid, &["A", "B", "C"]);
        let pairs = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs.len(), 3, "首轮该注入 3 行");
        let host = host_ids(view_id, sv);
        assert!(
            pairs.iter().all(|(r, _)| !host.contains(r)),
            "透明行根本不该建 widget（本例前提不成立）"
        );
        let labels: Vec<_> = pairs
            .iter()
            .map(|(_, l)| host_ptr(view_id, sv, *l).expect("行内 Label 应在宿主账上"))
            .collect();
        let head_ptr = ptr_of(view_id, head).expect("head 件应在");

        // 清掉首轮遗留的脏位，才能读出本轮收尾到底标了什么。
        reg_of(view_id).lock().unwrap().clear_dirty();

        // 3→4：透明行根 survivor 不再误判 `survivor-unbuilt`，增量腿应完整做成。
        expand(view_id, rid, &["A", "B", "C", "D"]);
        let pairs2 = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs2.len(), 4, "第 4 行没注入");
        assert_eq!(&pairs2[..3], &pairs[..3], "宿主轮次把行 id 翻新了 ⇒ 这一轮走成了整树重建");
        for (i, p) in labels.iter().enumerate() {
            let now = host_ptr(view_id, sv, pairs2[i].1).expect("老行行内件不在宿主账上");
            assert!(Arc::ptr_eq(p, &now), "第 {i} 行的行内件被重造 ⇒ 增量落地没生效");
        }
        assert!(
            Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()),
            "head 件被换掉 ⇒ 本轮走了整树重建"
        );
        let (new_root, new_leaf) = pairs2[3];
        assert!(!host_ids(view_id, sv).contains(&new_root), "透明行根不该突然被建件");
        let text = {
            let w = host_ptr(view_id, sv, new_leaf).expect("第 4 行 Label 应在宿主账上");
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<Label>().expect("该行内件应为 Label").get_text().to_string()
        };
        assert_eq!(text, "D", "宿主新建的第 4 行烘值不对");

        // 收尾：局部刷新（默认开）——只标脏宿主，不请求整帧重绘。
        let (dirty, full) = {
            let reg = reg_of(view_id);
            let g = reg.lock().unwrap();
            (g.get_dirty_widgets().clone(), g.needs_full_render())
        };
        assert!(dirty.contains(&sv), "宿主轮次没标脏宿主件 ⇒ 增量结果不会上屏");
        assert!(!dirty.contains(&head), "非脏兄弟进了脏集 ⇒ 局部刷新退化成整帧");
        assert!(!full, "宿主局部刷新不该登记 needs_full_render");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// **M106·X1 的等价性档（判据 3 的非真机口径）**：同一棵「4 行」的新树，先用增量档落地（2c 让
    /// 宿主自己重建内层账），再立刻走一遍整树重建——两档在宿主账上的逐件读数（矩形 + 文本）必须相同。
    ///
    /// 为什么只能这么比：行件不在主表，拿不到「两档各自的位图」；而宿主账就是渲染器读的那份权威，
    /// 它的 (id, x, y, w, h, text) 就是这一帧要贴的东西——而这本账里除了行件还有锚点的静态件（下面
    /// 基线那段），故只钉「净增两件 + 两档逐项相等」。真机那一步的逐帧像素 A/B 仍在 Roadmap 验收里。
    #[tokio::test]
    async fn a_hosted_incremental_round_reads_the_same_as_a_full_rebuild() {
        let (view_id, rid) = stage(SCROLL_PAGE);
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        expand(view_id, rid, &["A", "B", "C"]);
        // 先记下「3 行」时宿主账的基线读数。⚠ 那本账不只装行件：`Repeater` 锚点自己也被宿主建出一件、
        // 以 0 尺寸停在内容区原点（见 `scrollview.rs` 的「锚点落位」腿，目的是保活实例），故件数不能
        // 按「行数 × 每行件数」硬算——只能钉「这一轮净增了几件」。
        let three = host_readings(view_id, sv);
        expand(view_id, rid, &["A", "B", "C", "D"]);
        let incremental = host_readings(view_id, sv);
        assert_eq!(incremental.len(), three.len() + 2, "增量档一轮只该为第 4 行净增两件（行根 + 行内 Label），多出的就是旧账残留：{incremental:?}");
        let three_ids: std::collections::HashSet<u64> = three.iter().map(|r| r.0).collect();
        let fresh: Vec<u64> = incremental.iter().map(|r| r.0).filter(|id| !three_ids.contains(id)).collect();
        assert_eq!(fresh.len(), 2, "新行的两个 id 之外还多出了实例 ⇒ 宿主复用表没接住旧账：{fresh:?}");
        assert_eq!(
            incremental.iter().filter(|r| three_ids.contains(&r.0)).count(),
            three.len(),
            "老行在增量档后少了一件 ⇒ 那一轮把本应复用的实例弄丢了"
        );

        // 同一份树再走一遍全量档：它会把宿主实例连同内层账一起重造。
        let comps = tree_of(view_id);
        let layouts = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().layout_results.clone();
        WidgetFactory::build_widgets_for_view_sync(view_id, &comps, &layouts);
        let full = host_readings(view_id, sv);
        assert_eq!(incremental, full, "两档的宿主内层账不一致 ⇒ 增量档少画或多画了一件");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 真机夹具的形状：`ui/ac/repeater` 就是一个 `ScrollView` 里挂两个 Repeater 分组。本轮只有一组变化
    /// ⇒ ① 放行、⑧ 把宿主 id 交下来，而 2c 送回宿主的是**整个内容子树**（宿主的账本来就是整棵）。
    /// 于是「无辜的那一组」既不在本批三列里、又必须在新账里活得完好——它只能靠复用表兜住。本例钉的
    /// 就是那张表的覆盖面：**未参与本轮差分的内层件不许被重造、不许被摘掉、也不许被错烘**。
    #[tokio::test]
    async fn a_hosted_round_leaves_the_untouched_group_alone() {
        let (view_id, rid1) = stage(SCROLL_PAGE2);
        let rid2 = {
            let both = find_all_tag(&tree_of(view_id), "Repeater");
            assert_eq!(both.len(), 2, "夹具页该有两个 Repeater（真机同形）");
            both[1]
        };
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        // 首轮两组同扩 ⇒ ① 拒 ⇒ 整树重建，两批行件全落宿主账、一个也不进主表。
        WidgetFactory::expand_repeater_content(
            view_id,
            &[(rid1, rows(&["A", "B", "C"])), (rid2, rows(&["X", "Y"]))],
        );
        let g1 = hosted_row_pairs(view_id, rid1);
        let g2 = hosted_row_pairs(view_id, rid2);
        assert_eq!((g1.len(), g2.len()), (3, 2), "首轮两组该各注入 3 / 2 行");
        let inner_text = |id: u64| -> String {
            let w = host_ptr(view_id, sv, id).expect("行内件应在宿主账上");
            let g = w.lock().unwrap();
            g.as_any()
                .downcast_ref::<Label>()
                .expect("该行内件应为 Label")
                .get_text()
                .to_string()
        };
        let keep: Vec<_> = g2
            .iter()
            .map(|(r, l)| {
                (
                    host_ptr(view_id, sv, *r).expect("另一组的行根应在宿主账上"),
                    host_ptr(view_id, sv, *l).expect("另一组的行内件应在宿主账上"),
                )
            })
            .collect();

        // 次轮只动第一组 3→4：第二组的模型数据逐字不变 ⇒ 它的 id、实例、烘值三者都得原封不动。
        WidgetFactory::expand_repeater_content(
            view_id,
            &[(rid1, rows(&["A", "B", "C", "D"])), (rid2, rows(&["X", "Y"]))],
        );
        let g2b = hosted_row_pairs(view_id, rid2);
        assert_eq!(g2b, g2, "未参与本轮差分的那一组被翻了行 id ⇒ 2c 送回去的模板不是它上一轮那份");
        for (i, (root, leaf)) in keep.iter().enumerate() {
            let now_root = host_ptr(view_id, sv, g2b[i].0).expect("另一组的行根不在宿主账上 ⇒ 它被那轮摘掉了");
            let now_leaf = host_ptr(view_id, sv, g2b[i].1).expect("另一组的行内件不在宿主账上");
            assert!(Arc::ptr_eq(root, &now_root), "第 {i} 行的行根被重造 ⇒ 复用表没覆盖本批之外的内层件");
            assert!(Arc::ptr_eq(leaf, &now_leaf), "第 {i} 行的行内件被重造 ⇒ 同上");
        }
        let kept_texts: Vec<String> = g2b.iter().map(|(_, l)| inner_text(*l)).collect();
        assert_eq!(
            kept_texts,
            vec!["X".to_string(), "Y".to_string()],
            "另一组的文本被本轮改动 ⇒ 复用臂按槽位配对时拿错了新树节点"
        );

        // 被改那一组照旧走增量：老行保号、新行带新烘值落进宿主账。
        let g1b = hosted_row_pairs(view_id, rid1);
        assert_eq!(g1b.len(), 4, "被改的那一组没长出新行");
        assert_eq!(&g1b[..3], &g1[..3], "被改那组的老行 id 翻了 ⇒ 这一轮走成了整树重建");
        assert_eq!(inner_text(g1b[3].1), "D", "宿主新建行的烘值不对");
        let all: Vec<u64> = g1b.iter().chain(g2b.iter()).flat_map(|(r, l)| [*r, *l]).collect();
        assert_eq!(alive(view_id, &all), 0, "两组行件只要有一个漏进主注册表，渲染器就看不见它（真机第二缺陷）");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// **M106·X1 的滚动态（判据 1 的真机同形钉）**：宿主轮次不重建宿主实例，故「滚动位置」这个
    /// 挂在实例上的运行期态必须原地存活。dev 等价测历来都跑在 `scroll_offset = 0`（`stage` 建完页
    /// 还滚不动），滚动态是唯一没被常驻测盖住的轴——本例直接写宿主件的 `scroll_offset` 字段再走
    /// 一轮 3→4 增量：宿主实例不被换、偏移不被碰、老行照旧复用、新行照进账。
    #[tokio::test]
    async fn a_hosted_incremental_round_keeps_the_scroll_offset() {
        use crate::component::widget::scrollview::ScrollView;

        let (view_id, rid) = stage(SCROLL_PAGE);
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        expand(view_id, rid, &["A", "B", "C"]);
        let pairs = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs.len(), 3, "首轮该注入 3 行");
        let sv_ptr = ptr_of(view_id, sv).expect("宿主件应在主注册表");
        {
            let mut g = sv_ptr.lock().unwrap();
            let scroll = g
                .as_any_mut()
                .downcast_mut::<ScrollView>()
                .expect("该件应为 ScrollView");
            // 直接写字段（绕开 `set_scroll_offset` 的钳制与 @scroll 冒泡）：模拟用户已把列表滚到中段。
            scroll.scroll_offset = 60.0;
        }
        let roots: Vec<_> = pairs
            .iter()
            .map(|(r, _)| host_ptr(view_id, sv, *r).expect("行根件应在宿主账上"))
            .collect();
        let leaves: Vec<_> = pairs
            .iter()
            .map(|(_, l)| host_ptr(view_id, sv, *l).expect("行内件应在宿主账上"))
            .collect();

        // 增长轮 3→4：⑧ 放行 + 2c 落地 ⇒ 宿主实例原地存活，滚动偏移必须原样保留。
        expand(view_id, rid, &["A", "B", "C", "D"]);
        {
            let now = ptr_of(view_id, sv).expect("宿主件不应消失");
            assert!(
                Arc::ptr_eq(&sv_ptr, &now),
                "宿主实例被换掉 ⇒ 本轮走成了整树重建（滚动位置会随实例一并归零）"
            );
            let g = now.lock().unwrap();
            let scroll = g
                .as_any()
                .downcast_ref::<ScrollView>()
                .expect("该件应为 ScrollView");
            assert_eq!(scroll.scroll_offset, 60.0, "增量轮动到了宿主的滚动偏移 ⇒ 判据 1（运行期态原地存活）失守");
        }
        let pairs2 = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs2.len(), 4, "第 4 行没注入");
        assert_eq!(&pairs2[..3], &pairs[..3], "宿主轮次把行 id 翻新了 ⇒ 这一轮走成了整树重建");
        for (i, p) in roots.iter().enumerate() {
            let now = host_ptr(view_id, sv, pairs2[i].0).expect("老行行根不在宿主账上");
            assert!(Arc::ptr_eq(p, &now), "第 {i} 行行根被重造 ⇒ 复用账没生效");
        }
        for (i, p) in leaves.iter().enumerate() {
            let now = host_ptr(view_id, sv, pairs2[i].1).expect("老行行内件不在宿主账上");
            assert!(Arc::ptr_eq(p, &now), "第 {i} 行行内件被重造 ⇒ 复用表没送到建件臂");
        }
        let ids2 = injected_ids(view_id, rid);
        assert_eq!(ids2.len(), 8, "4 行 × 2 件");
        assert_eq!(alive(view_id, &ids2), 0, "增量档把行件塞进了主注册表 ⇒ 屏幕停在旧行集（真机第二缺陷）");
        let (new_root, new_leaf) = pairs2[3];
        let host2 = host_ids(view_id, sv);
        assert!(host2.contains(&new_root) && host2.contains(&new_leaf), "第 4 行没进宿主缓存 ⇒ 屏幕上没有它");
        let text = {
            let w = host_ptr(view_id, sv, new_leaf).expect("第 4 行行内件应在");
            let g = w.lock().unwrap();
            g.as_any()
                .downcast_ref::<Label>()
                .expect("该行内件应为 Label")
                .get_text()
                .to_string()
        };
        assert_eq!(text, "D", "宿主新建的第 4 行烘值不对");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 与 `SCROLL_PAGE` 同形，只在行根上多一个行作用域显隐位 `hidden: {{off}}`——真机夹具
    /// `conditional_branch.ui` 的行作用域 `When { condition: {{done}} }` 折叠后正是这个形状（单层 ScrollView 宿主）。
    const SCROLL_HIDDEN_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    ScrollView { width: match_parent height: 300px background-color: #f0f2f5
        VLayout { width: match_parent height: wrap_content space: 10px
            Repeater { model: {{words}}
                VLayout { width: match_parent height: 40px background-color: #eeeeee hidden: {{off}}
                    Label { text: {{title}} width: match_parent height: 20px }
                }
            }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    /// **X2a × X1 的交集（conditional_branch 同形端到端）**：行作用域显隐翻转发生在 `ScrollView`
    /// 宿主轮次里。转隐行靠 2c 换模板后宿主重建账时自然摘件（`collect_all_widgets` 见 hidden 整棵
    /// 不建），转显行靠复用表未命中而新建——两向都不许把宿主实例换掉、不许动到别的行。
    #[tokio::test]
    async fn hosted_rows_turning_off_and_on_reconcile_inside_the_host() {
        let (view_id, rid) = stage(SCROLL_HIDDEN_PAGE);
        let sv = find_tag(&tree_of(view_id), "ScrollView").expect("夹具页应有 ScrollView 节点");
        expand_flagged(view_id, rid, &[("A", false), ("B", false), ("C", false)]);
        let pairs = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs.len(), 3, "首轮该注入 3 行");
        let sv_ptr = ptr_of(view_id, sv).expect("宿主件应在主注册表");
        let b_root = pairs[1].0;
        let b_leaf = pairs[1].1;
        let a_ptr = host_ptr(view_id, sv, pairs[0].0).expect("A 行根应在宿主账上");
        let c_ptr = host_ptr(view_id, sv, pairs[2].0).expect("C 行根应在宿主账上");
        let old_b = host_ptr(view_id, sv, b_root).expect("B 行根应在宿主账上");

        // 第 2 行转隐：行 id 保号、宿主实例守恒、B 行的两个件被摘出宿主账、其余行原地存活。
        expand_flagged(view_id, rid, &[("A", false), ("B", true), ("C", false)]);
        let pairs2 = hosted_row_pairs(view_id, rid);
        assert_eq!(pairs2.len(), 3, "转隐不该摘行（与全量档同形：hidden 行仍在树与反查账）");
        assert_eq!(pairs2, pairs, "转隐把行 id 翻新了 ⇒ 这一轮走成了整树重建");
        assert!(
            Arc::ptr_eq(&sv_ptr, &ptr_of(view_id, sv).unwrap()),
            "宿主实例被换掉 ⇒ 转隐轮走成了整树重建"
        );
        assert!(host_ptr(view_id, sv, b_root).is_none(), "转隐行根仍挂在宿主账上 ⇒ 屏幕上它已消失而账还画它");
        assert!(host_ptr(view_id, sv, b_leaf).is_none(), "转隐行内件没跟着摘掉");
        assert!(Arc::ptr_eq(&a_ptr, &host_ptr(view_id, sv, pairs[0].0).unwrap()), "可见行 A 被换掉了");
        assert!(Arc::ptr_eq(&c_ptr, &host_ptr(view_id, sv, pairs[2].0).unwrap()), "可见行 C 被换掉了");
        let ids_off = injected_ids(view_id, rid);
        assert_eq!(alive(view_id, &ids_off), 0, "宿主轮次的行件漏进了主注册表 ⇒ 渲染器不看的那张表被污染（真机第二缺陷）");
        let idx_off = item_index(view_id);
        assert!(idx_off.contains_key(&b_root), "hidden 行被摘出了反查账 ⇒ 与全量档不同形");

        // 再翻回来：B 行补建（只能是新件——上一轮已摘掉），其余行继续守恒。
        expand_flagged(view_id, rid, &[("A", false), ("B", false), ("C", false)]);
        assert!(
            Arc::ptr_eq(&sv_ptr, &ptr_of(view_id, sv).unwrap()),
            "宿主实例被换掉 ⇒ 转显轮走成了整树重建"
        );
        let new_b = host_ptr(view_id, sv, b_root).expect("转显行根没补建 ⇒ 屏幕上第 2 行缺一块");
        assert!(
            !Arc::ptr_eq(&old_b, &new_b),
            "转显行拿回了旧实例 ⇒ 复用表把它上一轮就该摘掉的行又算活了"
        );
        assert!(host_ptr(view_id, sv, b_leaf).is_some(), "转显行内件没跟着补建");
        assert!(Arc::ptr_eq(&a_ptr, &host_ptr(view_id, sv, pairs[0].0).unwrap()), "转显轮动到了 A 行");
        assert!(Arc::ptr_eq(&c_ptr, &host_ptr(view_id, sv, pairs[2].0).unwrap()), "转显轮动到了 C 行");
        let ids_on = injected_ids(view_id, rid);
        assert_eq!(alive(view_id, &ids_on), 0, "宿主轮次的行件漏进了主注册表 ⇒ 渲染器不看的那张表被污染（真机第二缺陷）");
        let text = {
            let w = host_ptr(view_id, sv, b_leaf).expect("B 行内件应在宿主账上");
            let g = w.lock().unwrap();
            g.as_any().downcast_ref::<Label>().expect("应为 Label 件").get_text().to_string()
        };
        assert_eq!(text, "B", "补建行的文本不对");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    // ==================== 三）M106·X2a：行作用域显隐的重切腿 ====================

    /// 与 `PAGE` 同形，只在行根上多一个行作用域显隐位 `hidden: {{off}}` —— 这正是框架把
    /// `Case` / `When` / `Else` 折叠后的产物（见 `conditional_branch.ui` 首行说明与
    /// `case_when::fold_case_when`），也是 Roadmap M106·X2 那条「整体落在收益面之外」的写法。
    const HIDDEN_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    Repeater { model: {{words}}
        VLayout { width: match_parent height: 40px background-color: #eeeeee hidden: {{off}}
            Label { text: {{title}} width: match_parent height: 20px }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    /// 同 `expand`，但每行带一个显隐位。
    fn expand_flagged(view_id: ViewId, rid: u64, pairs: &[(&str, bool)]) {
        WidgetFactory::expand_repeater_content(view_id, &[(rid, rows_flagged(pairs))]);
    }

    /// **X2a 的正面**：行数一字不变、只翻某几行的 `hidden` ⇒ 增量档必须**自己完成建/摘**：既不能
    /// 落空回落（改造前这类页面只能整页重建），也不能把转隐的行留在件表里空转（屏幕上它已看不见了）。
    /// 顺带钉住三条「与全量档同形」：行 id 保号、hidden 行仍留在反查账、其余行的实例原地存活。
    #[tokio::test]
    async fn turning_rows_off_and_on_reconciles_widgets_instead_of_bailing() {
        let (view_id, rid) = stage(HIDDEN_PAGE);
        expand_flagged(view_id, rid, &[("A", false), ("B", false), ("C", false)]);
        let rows_all = row_ids(view_id);
        assert_eq!(rows_all.len(), 3, "首轮树上该注入 3 行");
        assert_eq!(alive(view_id, &rows_all), 3, "首轮全可见 ⇒ 3 个行根都该建出来");
        let labels = row_label_ids(view_id);
        let head = find_text(&tree_of(view_id), "头部").unwrap();
        let head_ptr = ptr_of(view_id, head).unwrap();
        let ptrs: Vec<_> = rows_all.iter().map(|id| ptr_of(view_id, *id).unwrap()).collect();

        // 第 2 行转隐：闸门① 看得到它（签名覆盖 `off`），C 的重切腿把这一行的两个 id 并进 removed。
        expand_flagged(view_id, rid, &[("A", false), ("B", true), ("C", false)]);
        assert_eq!(row_ids(view_id), rows_all, "转隐不该换行 id（换号 ⇒ 退化成整树重建）");
        assert_eq!(alive(view_id, &rows_all), 2, "转隐行的件没摘掉 ⇒ 屏幕上它已消失而件表还挂着它");
        assert_eq!(alive(view_id, &labels), 2, "行内后代件须同批摘除（hidden 截断整棵子树）");
        assert!(ptr_of(view_id, rows_all[1]).is_none(), "转隐行根实例仍存活");
        assert!(
            Arc::ptr_eq(&ptrs[0], &ptr_of(view_id, rows_all[0]).unwrap()),
            "可见行被换掉了 ⇒ 本轮走的是整树重建（X2a 的回落护栏生效）"
        );
        assert!(Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()), "作用域外的 head 也换了实例 ⇒ 同上");
        // 反查账与全量档同形：hidden 行**仍**在册（全量档也保留它，只是不为它建件）。
        let idx = item_index(view_id);
        assert!(idx.contains_key(&rows_all[1]), "hidden 行被摘出了反查账 ⇒ 与全量档不同形");

        // 再翻回来：重切腿把它并进 created 原地补建，其余行的实例继续守恒（判据 1）。
        expand_flagged(view_id, rid, &[("A", false), ("B", false), ("C", false)]);
        assert_eq!(alive(view_id, &rows_all), 3, "转显行没补建出来 ⇒ 屏幕上第 2 行永远缺一块");
        assert_eq!(alive(view_id, &labels), 3, "行内后代件没跟着补建");
        assert!(
            !Arc::ptr_eq(&ptrs[1], &ptr_of(view_id, rows_all[1]).unwrap()),
            "该行的件上一轮已被摘掉，这一轮只能新建（拿回旧实例 ⇒ 重切腿读错了账）"
        );
        assert!(
            Arc::ptr_eq(&ptrs[0], &ptr_of(view_id, rows_all[0]).unwrap()),
            "转显那轮动到了别的行 ⇒ 又走成了整树重建"
        );
        let texts: Vec<String> = labels
            .iter()
            .map(|id| {
                let w = ptr_of(view_id, *id).expect("行内 Label 件应在");
                let g = w.lock().unwrap();
                g.as_any().downcast_ref::<Label>().expect("应为 Label 件").get_text().to_string()
            })
            .collect();
        assert_eq!(texts, vec!["A".to_string(), "B".to_string(), "C".to_string()], "补建行的文本不对");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// **X2a 的静态档位**：首轮就带着 `hidden` 展开时，那批「生而为 hidden」的节点根本不该进
    /// created 腿（全量档也不会为它们建件）。改造前 `collect_ids_into` 无条件递归会把它们记进账里，
    /// 于是 C 的前置复核恒落空于 `survivor-unbuilt` ⇒ 这类页面白付一遍差分与对账再整树重建。
    #[tokio::test]
    async fn rows_born_hidden_never_reach_the_created_leg() {
        let (view_id, rid) = stage(HIDDEN_PAGE);
        expand_flagged(view_id, rid, &[("A", true), ("B", false), ("C", true)]);
        let rows_all = row_ids(view_id);
        assert_eq!(rows_all.len(), 3, "注入与反查不看可见性，3 行都该在树上");
        assert_eq!(alive(view_id, &rows_all), 1, "只有第 2 行该有件");
        assert_eq!(item_index(view_id).len(), 6, "hidden 行的 id 仍须进反查账（与全量档同形）");

        // 第二轮把两端翻回来：三个行根都该有件，且中间那行原地存活（没被上一轮的 hidden 带累）。
        let mid = ptr_of(view_id, rows_all[1]).unwrap();
        expand_flagged(view_id, rid, &[("A", false), ("B", false), ("C", false)]);
        assert_eq!(alive(view_id, &rows_all), 3, "转显的两侧行没补建出来");
        assert!(Arc::ptr_eq(&mid, &ptr_of(view_id, rows_all[1]).unwrap()), "一直可见的那行被换掉了");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    // ==================== 四）M106·X2b：样式面的原地重造 ====================

    /// 与 `PAGE` 同形，行根多一个 `opacity: {{alpha}}`、行内换成带 `padding-left: {{pad}}` 的 Button ——
    /// 两位都是「只在建件期折进控件字段 / 全局表、survivor 腿没有运行期下发口」的样式面成员
    /// （依据见 [`StyleFingerprint`] 里登记的那条口径缺口）。
    ///
    /// ⚠ 靶子为什么必须落在**控件自有字段**上：`VLayout`/`HLayout` 的建件臂**不读** padding（那四位
    /// 只是 `set_attr` 上去的一张运行期镜像，画面上看不出差别），拿容器 padding 当读数会钉出一条
    /// 永真的正证。而 `Button.padding_left` 由 `locate::get_padding` 在建件期灌入、`Button::render`
    /// 真的按它折算内缘；`opacity` 落全局表 `ALPHA_OWN`（`create_widget` 无条件 `set_widget_alpha_own`）
    /// —— 两位都能从活件上直接读出，且都不在 `baked_attrs_of` 的补推覆盖面里。
    const STYLE_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 10px padding: 20px background-color: #ffffff
    Label { text: "头部" width: match_parent height: 40px }
    Repeater { model: {{words}}
        VLayout { width: match_parent height: 40px background-color: #eeeeee opacity: {{alpha}}
            Button { text: {{title}} width: match_parent height: 30px padding-left: {{pad}} }
        }
    }
    Label { text: "尾部" width: match_parent height: 40px }
}"#;

    /// 同 `expand`，但每行带样式面两个字段（`alpha` → 行根 opacity，`pad` → 行内 Button 的 padding-left）。
    fn expand_style(view_id: ViewId, rid: u64, triples: &[(&str, &str, &str)]) {
        WidgetFactory::expand_repeater_content(view_id, &[(rid, rows_styled(triples))]);
    }

    /// 行内 Button 的 `padding-left` 读数。⚠ 每次都重新 `ptr_of`：重造会换实例，拿着旧 `Arc` 读等于没读。
    fn button_pad_of(view_id: ViewId, id: u64) -> f32 {
        let ptr = ptr_of(view_id, id).expect("行内 Button 件应在");
        let g = ptr.lock().unwrap();
        g.as_any().downcast_ref::<Button>().expect("该行内件应为 Button").padding_left
    }

    /// 节点自身登记的生效透明度（全局表 `ALPHA_OWN` 的唯一读取口；未登记 = 255 = 不透明）。
    fn alpha_own(id: u64) -> u8 {
        crate::component::widget::widget_trait::widget_alpha_own(id)
    }

    /// **X2b 的正面**：行数、行序、行文本全部一字不动，只改中间那一行的两个样式值 ⇒
    /// 1. 闸门不再拦（⑤b/⑤c 已撤销，改造前这一轮整页回落）；
    /// 2. C 的样式重切腿把**那一行**（行根 + 行内件）并进 removed+created 原地重造，其余两行与作用域
    ///    外的 head 逐位守恒（判据 1）；
    /// 3. 重造出来的件确实带着新样式值，没重造的行没被串改（判据 3：与整树重建那一帧同值）；
    /// 4. 重造行**回账正确**——下一轮只改文本时它继续原地存活，不再被误判成脏行。
    #[tokio::test]
    async fn a_styled_row_is_rebuilt_in_place_instead_of_bailing_the_page() {
        let (view_id, rid) = stage(STYLE_PAGE);
        expand_style(view_id, rid, &[("A", "1", "4px"), ("B", "1", "4px"), ("C", "1", "4px")]);
        let rows_all = row_ids(view_id);
        let inner = row_label_ids(view_id);
        assert_eq!(rows_all.len(), 3, "首轮该注入 3 行");
        assert_eq!(alive(view_id, &rows_all), 3, "首轮行根没建齐");
        assert_eq!(alive(view_id, &inner), 3, "首轮行内 Button 没建齐");
        let roots: Vec<_> = rows_all.iter().map(|id| ptr_of(view_id, *id).unwrap()).collect();
        let btns: Vec<_> = inner.iter().map(|id| ptr_of(view_id, *id).unwrap()).collect();
        let head = find_text(&tree_of(view_id), "头部").unwrap();
        let head_ptr = ptr_of(view_id, head).unwrap();
        let row_b_y = y_of(view_id, rows_all[1]);
        assert_eq!(alpha_own(rows_all[1]), 255, "首轮 `opacity: 1` 该折成不透明");
        assert_eq!(button_pad_of(view_id, inner[1]), 4.0, "首轮 `padding-left: 4px` 没灌进 Button");

        // ---- 第二轮：只改第 2 行的样式值（文本、行数、行序全不动）----
        expand_style(view_id, rid, &[("A", "1", "4px"), ("B", "0.5", "24px"), ("C", "1", "4px")]);
        assert_eq!(row_ids(view_id), rows_all, "重造不该换行 id（换号 ⇒ 这一轮走成了整树重建）");
        assert!(
            Arc::ptr_eq(&roots[0], &ptr_of(view_id, rows_all[0]).unwrap())
                && Arc::ptr_eq(&roots[2], &ptr_of(view_id, rows_all[2]).unwrap()),
            "样式没变的行被换掉了 ⇒ 脏行判多了，或整轮回落全量"
        );
        assert!(
            Arc::ptr_eq(&btns[0], &ptr_of(view_id, inner[0]).unwrap())
                && Arc::ptr_eq(&btns[2], &ptr_of(view_id, inner[2]).unwrap()),
            "没脏那两行的行内件被换掉了 ⇒ 重切不是按行做的"
        );
        assert!(
            !Arc::ptr_eq(&roots[1], &ptr_of(view_id, rows_all[1]).unwrap()),
            "第 2 行行根没重造 ⇒ 样式值推不过去，正是改造前那条静默失效"
        );
        assert!(
            !Arc::ptr_eq(&btns[1], &ptr_of(view_id, inner[1]).unwrap()),
            "第 2 行行内件没重造 ⇒ 「以行为单位」那条规矩失守（行根新、行内旧 = 与全量档不等价）"
        );
        assert!(Arc::ptr_eq(&head_ptr, &ptr_of(view_id, head).unwrap()), "作用域外的 head 也换了实例 ⇒ 整树重建");
        assert_eq!(alpha_own(rows_all[1]), 128, "重造出来的行根没带上新 opacity（`0.5` 该折成 128）");
        assert_eq!(button_pad_of(view_id, inner[1]), 24.0, "重造出来的 Button 没带上新 padding-left");
        assert_eq!(alpha_own(rows_all[0]), 255, "没重造的行的透明度被串改");
        assert_eq!(button_pad_of(view_id, inner[0]), 4.0, "没重造的行的 padding 被串改");
        assert!((y_of(view_id, rows_all[1]) - row_b_y).abs() < 0.01, "行数未变，重造行却丢了原位");

        // ---- 第三轮：只改第 3 行的文本（样式面之外）----
        let roots2: Vec<_> = rows_all.iter().map(|id| ptr_of(view_id, *id).unwrap()).collect();
        expand_style(view_id, rid, &[("A", "1", "4px"), ("B", "0.5", "24px"), ("C2", "1", "4px")]);
        for (i, p) in roots2.iter().enumerate() {
            assert!(
                Arc::ptr_eq(p, &ptr_of(view_id, rows_all[i]).unwrap()),
                "第 {i} 行在「只改文本」那轮被重造了 ⇒ 文本被算进了样式面，或上一轮重造的行没正确回账"
            );
        }
        assert_eq!(alpha_own(rows_all[1]), 128, "只改文本那轮把重造行的样式抹回了缺省");
        let texts: Vec<String> = inner
            .iter()
            .map(|id| {
                let ptr = ptr_of(view_id, *id).expect("行内 Button 件应在");
                let g = ptr.lock().unwrap();
                g.as_any().downcast_ref::<Button>().expect("该行内件应为 Button").label.clone()
            })
            .collect();
        assert_eq!(
            texts,
            vec!["A".to_string(), "B".to_string(), "C2".to_string()],
            "只换文本的那轮没推到活件上（判据 4）"
        );
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }
}
/// `Case` / `When` / `Else` 组件折叠后的**下游集成**测试。
///
/// 折叠语义本身（互斥表达式、容错、严格档、幂等、行作用域）由
/// `huiyu-gui-ui/src/tree/case_when.rs` 的单元测试覆盖；此处钉住折叠产物与
/// `build_widgets_recursive` / `layout_bindings` / `substitute_layout_attrs` /
/// `is_hidden_component` 的整条运行期链路。
#[cfg(test)]
mod case_when_integration_tests {
    use super::*;
    use huiyu_gui_ui::tree::case_when::fold_case_when;
    use huiyu_gui_ui::tree::interp;

    /// 取某组件折叠后 `hidden` 的表达式原文（非表达式形态返回 `None`）。
    fn hidden_expr(c: &Component) -> Option<String> {
        match c.attributes.get("hidden") {
            Some(AttrValue::Expression(e)) => Some(e.clone()),
            _ => None,
        }
    }

    fn fmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn parse_layout_folds_case_when_and_aligns_layout_results() {
        let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"VLayout {
                Case {
                    When { condition: {{mode == 0}} Label { text: "A" } }
                    Else { Label { text: "B" } }
                }
            }"#,
        );
        assert_eq!(comps[0].children.len(), 2, "Case/When/Else 应在解析期平铺");
        assert_eq!(hidden_expr(&comps[0].children[0]).as_deref(), Some("!(mode == 0)"));
        assert_eq!(hidden_expr(&comps[0].children[1]).as_deref(), Some("(mode == 0)"));
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        assert_eq!(layouts[0].children.len(), 2, "layout_results 应与平铺后的树逐位对齐");
        for (c, l) in comps[0].children.iter().zip(layouts[0].children.iter()) {
            assert_eq!(c.id, l.id, "layout.id == component.id 必须保持");
        }
    }

    /// `Case` 分支直接内嵌 `Repeater` 时，锚点 `hidden` 叠加到注入顶层节点不得覆盖
    /// 节点自身已有的 `hidden: {{flag}}`（Interpolation 形态）——与 `case_when::combine_hidden_attr` 同源。
    #[test]
    fn combine_hidden_text_preserves_existing_interpolation() {
        let mut node = Component::new("Label".to_string());
        node.attributes.insert("hidden".into(), AttrValue::Interpolation("flag".into()));
        WidgetFactory::combine_hidden_text(&mut node, "!(a)");
        assert_eq!(hidden_expr(&node).as_deref(), Some("(flag) || (!(a))"));
    }

    /// 真机缺陷回归（演示页五分区互斥分支全显的根因）：条件链落在 **ScrollView 内层**时，折叠出的
    /// `hidden: {{表达式}}` 必须按 `is_layout_attr` 分流进 `layout_bindings`，而非 `attr_bindings`。
    /// 否则 `apply_layout_bindings` 永不解析回填、组件树里 `hidden` 恒为未解析 `Expression`，
    /// `is_hidden_component`→`attr_bool` 对 Expression 返 `None` ⇒ 判不出隐藏 ⇒ 互斥分支全显。
    /// 走真实 `build_widgets_recursive` 的 ScrollView 分支（`register_scrollview_inner_bindings`）：
    /// 改造前该函数无 `layout_bindings` 通道、把 Expression 一律塞进 `attr_bindings` ⇒ 本断言必红。
    #[test]
    fn scrollview_inner_conditional_hidden_routes_to_layout_bindings() {
        // ScrollView(id=1) { VLayout(id=2) { Label(id=3, if:{{mode==0}}), Label(id=4, else) } }
        let mut inner = Component::new("VLayout".to_string());
        inner.id = 2;
        let mut case = Component::new("Case".to_string());
        let mut when_b = Component::new("When".to_string());
        when_b.attributes.insert("condition".to_string(), AttrValue::Expression("mode == 0".into()));
        let mut a = Component::new("Label".to_string());
        a.id = 3;
        a.attributes.insert("text".to_string(), AttrValue::String("A".into()));
        when_b.children.push(a);
        let mut else_b = Component::new("Else".to_string());
        let mut b = Component::new("Label".to_string());
        b.id = 4;
        b.attributes.insert("text".to_string(), AttrValue::String("B".into()));
        else_b.children.push(b);
        case.children.push(when_b);
        case.children.push(else_b);
        inner.children.push(case);

        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 1;
        sv.children.push(inner);

        // 解析期已脱糖 Case/When/Else（此处再跑一次验证幂等）。
        let mut comps = vec![sv];
        fold_case_when(&mut comps);
        // 折叠后两支都应是未解析的 hidden 表达式（此时尚未回填具体值）。
        assert!(hidden_expr(&comps[0].children[0].children[0]).is_some());
        assert!(hidden_expr(&comps[0].children[0].children[1]).is_some());

        let sv_layout = LayoutResult { id: 1, name: "ScrollView".to_string(), x: 0.0, y: 0.0, width: 400.0, height: 300.0, children: Vec::new() };

        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();

        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &[sv_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        // 折叠出的 hidden 必须进 layout_bindings（按内层 Label 的 component.id），且不得留在 attr_bindings。
        for id in [3u64, 4] {
            assert!(
                layout_bindings.get(&id).map(|v| v.iter().any(|(k, _)| k == "hidden")).unwrap_or(false),
                "id={id} 折叠出的 hidden 应分流进 layout_bindings，实际: {:?}",
                layout_bindings.get(&id)
            );
            assert!(
                !attr_bindings.get(&id).map(|v| v.iter().any(|(k, _)| k == "hidden")).unwrap_or(false),
                "id={id} 的 hidden 不应留在 attr_bindings（那样 apply_layout_bindings 不解析、locate 读不到 ⇒ 全显）"
            );
        }
    }

    /// 本通道补齐 height 轴后的真机形态验收：落在 **ScrollView 内层**的「绑定长文本 + 多行 +
    /// `height: wrap_content`」Label，必须把 `text` 额外登记进 `layout_bindings`。
    ///
    /// 立项根因：locate 的 Label 臂只在 `text` 为**字面量**时才按可用宽折行算行数，绑定形态恒按
    /// 单行计高 ⇒ 学生端详情页「范文节选」（113 字）运行期只显一行、并压到下方「标注好词」行上。
    /// ScrollView 的内容件由宿主自持排版，历史上只有 `register_scrollview_inner_bindings` 能把它们
    /// 登进这张表；漏登 ⇒ `apply_layout_bindings` 永不解析回填 ⇒ 无论测量臂多正确都吃不到值。
    #[test]
    fn scrollview_inner_multiline_bound_label_routes_to_layout_bindings() {
        // ScrollView(id=1){ VLayout(id=2){ 多行正文(id=3) + 定高标题(id=4) } }
        let mut body = Component::new("Label".to_string());
        body.id = 3;
        body.attributes.insert("text".to_string(), AttrValue::Interpolation("essay_text".into()));
        body.attributes.insert("width".to_string(), AttrValue::MatchParent);
        body.attributes.insert("height".to_string(), AttrValue::WrapContent);
        body.attributes.insert("multiline".to_string(), AttrValue::Bool(true));

        // 同一段绑定文本，但盒高已显式声明 ⇒ 不依赖内容测量，不得进通道（否则白付整树重建）。
        let mut title = Component::new("Label".to_string());
        title.id = 4;
        title.attributes.insert("text".to_string(), AttrValue::Interpolation("essay_title".into()));
        title.attributes.insert("width".to_string(), AttrValue::MatchParent);
        title.attributes.insert("height".to_string(), AttrValue::Number(24.0, Some("px".into())));
        title.attributes.insert("multiline".to_string(), AttrValue::Bool(true));

        let mut inner = Component::new("VLayout".to_string());
        inner.id = 2;
        inner.children.push(body);
        inner.children.push(title);

        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 1;
        sv.children.push(inner);

        let sv_layout = LayoutResult { id: 1, name: "ScrollView".to_string(), x: 0.0, y: 0.0, width: 400.0, height: 300.0, children: Vec::new() };
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        // 具名持有组件树：下方的「烘值 → 复量高度」还要回头取件（`&[sv]` 会把 sv 移进临时数组）。
        let comps = vec![sv];
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &[sv_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let has_text = |id: u64, table: &HashMap<u64, Vec<(String, String)>>| {
            table.get(&id).map(|v| v.iter().any(|(k, _)| k == "text")).unwrap_or(false)
        };
        assert!(
            has_text(3, &layout_bindings),
            "id=3 的多行绑定正文应额外分流进 layout_bindings，实际: {:?}",
            layout_bindings.get(&3)
        );
        // 普通文本绑定照旧仍走 attr 通道（把值推给控件），两条通道并存、互不取代。
        assert!(has_text(3, &attr_bindings), "id=3 的 text 仍须留在 attr_bindings 供控件刷新");
        assert!(
            !has_text(4, &layout_bindings),
            "id=4 声明了定高、不依赖内容测量，不得进 layout_bindings（白重排），实际: {:?}",
            layout_bindings.get(&4)
        );

        // ── 决定性一步：通道只负责登记与回填，能否显出完整正文最终取决于 locate 的测量臂 ──
        // 取回多行正文件（ScrollView → VLayout → Label）。
        let essay = &comps[0].children[0].children[0];
        // 绑定态：`text` 非字面量 ⇒ 测量臂早退，恒按单行计（详情页范文被裁成一行的根因）。
        let bound_h = huiyu_gui_ui::tree::locate::content_size_with_width(essay, "height", 300.0);
        // 走生产同款出口把解析出的长正文烘回组件树，再量一次：应显著变高（按可用宽折成多行）。
        let long_text = "秋天悄悄走进校园。操场边的枫叶红得像火，银杏叶黄得像金，阳光透过枝叶洒在跑道上。\
                         下课铃响了，孩子们在树下欢蹦乱跳，笑声在风里传得很远。到了傍晚，校园万籁俱寂，\
                         只有几只鸟儿在枝头说悄悄话。";
        let resolved: HashMap<u64, Vec<(String, String)>> =
            HashMap::from([(3u64, vec![("text".to_string(), long_text.to_string())])]);
        let mut tree = vec![essay.clone()];
        WidgetFactory::substitute_layout_attrs(&mut tree, &resolved);
        let baked_h = huiyu_gui_ui::tree::locate::content_size_with_width(&tree[0], "height", 300.0);
        assert!(
            baked_h > bound_h * 3.0,
            "烘值后应按可用宽折行显著变高（绑定态恒单行 ⇒ 烘后须多行），实际 bound={bound_h} baked={baked_h}"
        );
    }

    /// 真机端到端复现（补齐上方「仅验分流」回归测试的盲区）：ScrollView 内层条件链折叠出的
    /// `hidden` 表达式，必须真正走通运行期 `apply_layout_bindings` 的
    /// 「解析 → `substitute_layout_attrs` 按 id 写回具体值 → 真实 `is_hidden_component` 截断」整条链路。
    /// 早期回归测试只断言 `hidden` 进了 `layout_bindings`、且用**本地 helper** 就地重算表达式，
    /// 既没调用真实的 `substitute_layout_attrs`，也没用真实的 `is_hidden_component`（`attr_bool`
    /// 判定 `String("true"/"false")`），正好漏掉了「五分区互斥分支全显」这一真机缺陷的下游环节。
    /// 本用例走与生产**同一条求值出口**（`interp::render_template`）把 hidden 解析成具体文本，
    /// 再经真实写回与真实截断，mode=0 时必须「A 可见、B(else) 隐藏」。
    #[test]
    fn scrollview_inner_conditional_hidden_substitutes_and_truncates() {
        // ScrollView(id=1){ VLayout(id=2){ A(id=3, if:{{mode==0}}), B(id=4, else) } }
        let mut inner = Component::new("VLayout".to_string());
        inner.id = 2;
        let mut case = Component::new("Case".to_string());
        let mut when_b = Component::new("When".to_string());
        when_b.attributes.insert("condition".to_string(), AttrValue::Expression("mode == 0".into()));
        let mut a = Component::new("Label".to_string());
        a.id = 3;
        a.attributes.insert("text".to_string(), AttrValue::String("A".into()));
        when_b.children.push(a);
        let mut else_b = Component::new("Else".to_string());
        let mut b = Component::new("Label".to_string());
        b.id = 4;
        b.attributes.insert("text".to_string(), AttrValue::String("B".into()));
        else_b.children.push(b);
        case.children.push(when_b);
        case.children.push(else_b);
        inner.children.push(case);

        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 1;
        sv.children.push(inner);

        // 解析期已脱糖 Case/When/Else（此处再跑一次验证幂等）。
        let mut comps = vec![sv];
        fold_case_when(&mut comps);

        // 真实登记：走 build_widgets_recursive 的 ScrollView 分支，拿到 layout_bindings。
        let sv_layout = LayoutResult { id: 1, name: "ScrollView".to_string(), x: 0.0, y: 0.0, width: 400.0, height: 300.0, children: Vec::new() };
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &[sv_layout], registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        // 模拟 apply_layout_bindings 的「解析」步（mode=0）：对每条 hidden 走**同一出口**
        // `interp::render_template` 求成具体文本，组装 `resolved`（id → [(attr,val)]）。
        let fields = fmap(&[("mode", "0")]);
        let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (id, attrs) in &layout_bindings {
            for (attr_name, expr) in attrs {
                if attr_name != "hidden" {
                    continue;
                }
                let (out, diag) = interp::render_template(expr, &get);
                if diag.is_none() {
                    resolved.entry(*id).or_default().push((attr_name.clone(), out));
                }
            }
        }
        // 两支的 hidden 都应被解析成具体值（否则下游根本不会写回）。
        assert!(resolved.contains_key(&3) && resolved.contains_key(&4),
            "两支 hidden 都应解析出具体值，实际 resolved: {resolved:?}");

        // 真实写回 + 真实截断（生产同款函数，非本地 helper）。
        WidgetFactory::substitute_layout_attrs(&mut comps, &resolved);
        let a = &comps[0].children[0].children[0]; // 分支 A id=3
        let b = &comps[0].children[0].children[1]; // 分支 B(else) id=4
        assert!(
            !huiyu_gui_ui::tree::locate::is_hidden_component(a),
            "mode=0 时命中支 A 应可见"
        );
        assert!(
            huiyu_gui_ui::tree::locate::is_hidden_component(b),
            "mode=0 时 else 支 B 应隐藏——若此断言变红，即复现『互斥分支全显』真机缺陷（写回后 attr_bool 判不出 String）"
        );
    }
}
///  声明式 Action 的构建期无头单测：`collect_action_definitions` 的解析/摘除/text 回退，
/// `apply_action_bindings` 的三消费（Button/ToolButton/MenuItem）折叠到同一 handler + 同一快捷键，
/// 未登记引用的静默跳过，以及 collect→register→apply 端到端。均用唯一 action id 规避进程级表并行串扰。
#[cfg(test)]
mod action_k3_tests {
    use super::*;

    fn str_attr(c: &mut Component, k: &str, v: &str) {
        c.attributes.insert(k.to_string(), AttrValue::String(v.to_string()));
    }

    fn action_comp(id: &str, text: &str, shortcut: &str, handler: &str) -> Component {
        let mut c = Component::new("Action".to_string());
        str_attr(&mut c, "id", id);
        str_attr(&mut c, "text", text);
        str_attr(&mut c, "shortcut", shortcut);
        str_attr(&mut c, "on-trigger", handler);
        c
    }

    fn consumer(tag: &str, action_id: &str) -> Component {
        let mut c = Component::new(tag.to_string());
        str_attr(&mut c, "action", action_id);
        c
    }

    fn s_get(c: &Component, k: &str) -> Option<String> {
        match c.attributes.get(k) {
            Some(AttrValue::String(s)) => Some(s.clone()),
            _ => None,
        }
    }

    fn tag_present(comps: &[Component], tag: &str) -> bool {
        comps.iter().any(|c| c.tag == tag)
    }

    #[test]
    fn collect_parses_and_strips_action_nodes() {
        let aid = "__k3_wc1_save__";
        let mut root = Component::new("VLayout".to_string());
        root.children.push(action_comp(aid, "保存", "Ctrl+S", "on_save"));
        root.children.push(consumer("Button", aid));
        let mut comps = vec![root];
        let defs = WidgetFactory::collect_action_definitions(&mut comps, "ui_collect");
        assert_eq!(defs.len(), 1);
        assert_eq!(defs[0].id, aid);
        assert_eq!(defs[0].text, "保存");
        assert_eq!(defs[0].shortcut.as_deref(), Some("Ctrl+S"));
        assert_eq!(defs[0].handler, "on_save");
        assert_eq!(defs[0].owner, "ui_collect");
        // Action 节点已从树中摘除，Button 保留（递归下探 children）。
        assert!(!tag_present(&comps[0].children, "Action"));
        assert!(tag_present(&comps[0].children, "Button"));
    }

    #[test]
    fn collect_text_defaults_to_id_when_missing() {
        let mut c = Component::new("Action".to_string());
        str_attr(&mut c, "id", "__k3_wc2_only_id__");
        str_attr(&mut c, "on-trigger", "on_x");
        let mut comps = vec![c];
        let defs = WidgetFactory::collect_action_definitions(&mut comps, "ui_collect2");
        assert!(comps.is_empty(), "唯一节点是 Action ⇒ 摘除后树应空");
        assert_eq!(defs[0].text, "__k3_wc2_only_id__", "text 缺省应回退 id");
    }

    #[test]
    fn three_consumers_resolve_to_same_handler_and_shortcut() {
        let aid = "__k3_wc3_shared__";
        // 先登记（进程级表、用唯一 id 规避并行串扰）。
        assert!(crate::app::action::register_action(crate::app::action::ActionDef {
            id: aid.into(),
            text: "保存".into(),
            shortcut: Some("Ctrl+S".into()),
            handler: "on_save".into(),
            owner: "ui_wc3".into(),
        }));
        let mut comps = vec![
            consumer("Button", aid),
            consumer("ToolButton", aid),
            consumer("MenuItem", aid),
        ];
        WidgetFactory::apply_action_bindings(&mut comps);
        // 三处 @click 折叠到同一 handler。
        assert_eq!(s_get(&comps[0], "@click").as_deref(), Some("on_save"));
        assert_eq!(s_get(&comps[1], "@click").as_deref(), Some("on_save"));
        assert_eq!(s_get(&comps[2], "@click").as_deref(), Some("on_save"));
        // 文本缺省取 ActionDef.text（Button→text，ToolButton/MenuItem→label）。
        assert_eq!(s_get(&comps[0], "text").as_deref(), Some("保存"));
        assert_eq!(s_get(&comps[1], "label").as_deref(), Some("保存"));
        assert_eq!(s_get(&comps[2], "label").as_deref(), Some("保存"));
        // MenuItem 行尾快捷键提示取 ActionDef.shortcut；Button 不设 shortcut。
        assert_eq!(s_get(&comps[2], "shortcut").as_deref(), Some("Ctrl+S"));
        assert!(!comps[0].attributes.contains_key("shortcut"));
    }

    #[test]
    fn unresolved_action_reference_is_silently_skipped() {
        let mut comps = vec![consumer("Button", "__k3_wc4_unregistered__")];
        WidgetFactory::apply_action_bindings(&mut comps);
        assert!(!comps[0].attributes.contains_key("@click"));
        assert!(!comps[0].attributes.contains_key("text"));
    }

    #[test]
    fn collect_then_apply_end_to_end_same_handler() {
        // 完整复现构建期两步：collect 摘除+返回 defs → 逐个 register_action → apply 折叠三消费。
        let aid = "__k3_wc5_e2e__";
        let mut root = Component::new("VLayout".to_string());
        root.children.push(action_comp(aid, "提交", "Ctrl+Enter", "on_submit"));
        root.children.push(consumer("Button", aid));
        root.children.push(consumer("MenuItem", aid));
        let mut comps = vec![root];
        let defs = WidgetFactory::collect_action_definitions(&mut comps, "ui_wc5");
        for d in &defs {
            crate::app::action::register_action(d.clone());
        }
        WidgetFactory::apply_action_bindings(&mut comps);
        assert!(!tag_present(&comps[0].children, "Action"));
        // Button 与 MenuItem 折叠到同一 handler（判据 3）。
        let kids = &comps[0].children;
        let btn = kids.iter().find(|c| c.tag == "Button").unwrap();
        let mi = kids.iter().find(|c| c.tag == "MenuItem").unwrap();
        assert_eq!(s_get(btn, "@click").as_deref(), Some("on_submit"));
        assert_eq!(s_get(mi, "@click").as_deref(), Some("on_submit"));
        assert_eq!(s_get(mi, "shortcut").as_deref(), Some("Ctrl+Enter"));
    }
}
///  `StackLayout` 构建期折叠（`fold_stack_layouts`）：非当前页折叠成 `hidden`。
///
/// 覆盖：绑定档逐页 `hidden: 表达式` 形态、静态档 `Bool(true)`、缺省页 0、浮层子件跳过、
/// 与子件原有 `hidden` 并存、递归下探、幂等；以及**判据5 懒渲染端到端**（折叠 → 登记 layout_bindings
/// 解析当前页 → substitute → 真实 `is_hidden_component` 截断 → `build_widgets_recursive` 只建当前页）。
#[cfg(test)]
mod stack_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::interp;
    use huiyu_gui_ui::tree::locate::is_hidden_component;

    fn fmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn page(id: u64, text: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c
    }

    /// 造一个 `StackLayout`（id=1），`current` 取值由入参给（可为 `None` = 未写）。
    fn stack(current: Option<AttrValue>, n: usize) -> Component {
        let mut s = Component::new("StackLayout".to_string());
        s.id = 1;
        if let Some(v) = current {
            s.attributes.insert("current".to_string(), v);
        }
        s.children = (0..n).map(|j| page(10 + j as u64, &format!("p{j}"))).collect();
        s
    }

    fn hidden_expr(c: &Component) -> Option<String> {
        match c.attributes.get("hidden") {
            Some(AttrValue::Expression(e)) => Some(e.clone()),
            _ => None,
        }
    }

    #[test]
    fn binding_current_folds_each_page_to_hidden_expression() {
        // current: {{page}}（Interpolation）⇒ 每页折叠为 `hidden: (page) != 下标`、current 被移除。
        let mut comps = vec![stack(Some(AttrValue::Interpolation("page".into())), 3)];
        WidgetFactory::fold_stack_layouts(&mut comps);
        let s = &comps[0];
        assert!(!s.attributes.contains_key("current"), "折叠后须移除 current");
        for j in 0..3usize {
            assert_eq!(
                hidden_expr(&s.children[j]).as_deref(),
                Some(format!("(page) != {j}").as_str()),
                "第 {j} 页 hidden 表达式应为 (page) != {j}"
            );
        }
    }

    #[test]
    fn static_current_hides_others_without_binding() {
        // current: 1（Number）⇒ 非第 1 页直接 hidden: Bool(true)，第 1 页不写 hidden、无绑定。
        let mut comps = vec![stack(Some(AttrValue::Number(1.0, None)), 3)];
        WidgetFactory::fold_stack_layouts(&mut comps);
        let s = &comps[0];
        assert!(!s.attributes.contains_key("current"));
        assert!(matches!(s.children[0].attributes.get("hidden"), Some(AttrValue::Bool(true))));
        assert!(!s.children[1].attributes.contains_key("hidden"), "当前页不应被写 hidden");
        assert!(matches!(s.children[2].attributes.get("hidden"), Some(AttrValue::Bool(true))));
    }

    #[test]
    fn absent_current_defaults_to_first_page() {
        // 未写 current ⇒ 静态缺省页 0：仅第 0 页可见。
        let mut comps = vec![stack(None, 3)];
        WidgetFactory::fold_stack_layouts(&mut comps);
        let s = &comps[0];
        assert!(!s.children[0].attributes.contains_key("hidden"));
        assert!(matches!(s.children[1].attributes.get("hidden"), Some(AttrValue::Bool(true))));
        assert!(matches!(s.children[2].attributes.get("hidden"), Some(AttrValue::Bool(true))));
    }

    #[test]
    fn floating_child_is_skipped_by_fold() {
        // 浮层子件（Popup）不受 current 约束：折叠不得给它写 hidden。
        let mut s = stack(Some(AttrValue::Number(0.0, None)), 2);
        let mut pop = Component::new("Popup".to_string());
        pop.id = 99;
        s.children.push(pop);
        let mut comps = vec![s];
        WidgetFactory::fold_stack_layouts(&mut comps);
        assert!(
            !comps[0].children[2].attributes.contains_key("hidden"),
            "浮层子件必须跳过折叠（保持 overlay 可见）"
        );
    }

    #[test]
    fn fold_preserves_existing_hidden_of_page() {
        // 子件原有 `hidden: {{flag}}` 与折叠条件并存 ⇒ 合成 `(flag) || (page) != 下标`。
        let mut s = stack(Some(AttrValue::Interpolation("page".into())), 2);
        s.children[1]
            .attributes
            .insert("hidden".to_string(), AttrValue::Interpolation("flag".into()));
        let mut comps = vec![s];
        WidgetFactory::fold_stack_layouts(&mut comps);
        assert_eq!(hidden_expr(&comps[0].children[1]).as_deref(), Some("(flag) || (page) != 1"));
    }

    #[test]
    fn fold_recurses_into_nested_stack() {
        // 嵌套：外层 StackLayout 的子件里又有一个 StackLayout，两层都须折叠。
        let mut inner = stack(Some(AttrValue::Number(1.0, None)), 2);
        inner.id = 5;
        let mut outer = Component::new("StackLayout".to_string());
        outer.id = 1;
        outer.attributes.insert("current".to_string(), AttrValue::Number(0.0, None));
        // 外层第 0 页 = 一个普通 Label，第 1 页 = 内层 StackLayout。
        let mut head = page(7, "head");
        head.id = 7;
        outer.children.push(head);
        outer.children.push(inner);
        let mut comps = vec![outer];
        WidgetFactory::fold_stack_layouts(&mut comps);
        // 外层：静态页 0 ⇒ 第 1 页（内层 Stack）整体被写 Bool(true) hidden。
        assert!(matches!(comps[0].children[1].attributes.get("hidden"), Some(AttrValue::Bool(true))));
        // 内层：静态页 1 ⇒ 内层第 0 页 hidden、第 1 页不写；内层 current 已移除。
        let nested = &comps[0].children[1];
        assert!(!nested.attributes.contains_key("current"), "内层 current 也应被移除");
        assert!(matches!(nested.children[0].attributes.get("hidden"), Some(AttrValue::Bool(true))));
        assert!(!nested.children[1].attributes.contains_key("hidden"));
    }

    #[test]
    fn fold_binding_output_form_is_pinned() {
        // 钉住绑定档折叠的确切输出形态（三页各自的 hidden 表达式）。生产里每个视图只在 register
        // 时跑一遍 `fold_stack_layouts`，重建克隆的是已折叠树、不再跑本 pass，故不涉及幂等。
        let comps = {
            let mut c = vec![stack(Some(AttrValue::Interpolation("page".into())), 3)];
            WidgetFactory::fold_stack_layouts(&mut c);
            c
        };
        let exprs: Vec<Option<String>> = comps[0].children.iter().map(hidden_expr).collect();
        assert_eq!(
            exprs,
            vec![
                Some("(page) != 0".into()),
                Some("(page) != 1".into()),
                Some("(page) != 2".into()),
            ]
        );
    }

    #[test]
    fn mutual_exclusivity_at_eval_time_only_current_page_visible() {
        // 折叠出的是运行期 hidden 表达式 ⇒ 每个 page 取值下恰有一页可见。
        let mut comps = vec![stack(Some(AttrValue::Interpolation("page".into())), 3)];
        WidgetFactory::fold_stack_layouts(&mut comps);
        let kids = &comps[0].children;
        for current in 0..3usize {
            let fields = fmap(&[("page", current.to_string().as_str())]);
            let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
            let visible: Vec<usize> = (0..3)
                .filter(|&j| {
                    let e = hidden_expr(&kids[j]).unwrap();
                    match interp::ast_of(&e) {
                        Ok(ast) => match interp::eval(&ast, &get) {
                            Ok(v) => v.to_string() != "true",
                            Err(_) => true,
                        },
                        Err(_) => true,
                    }
                })
                .collect();
            assert_eq!(visible, vec![current], "page={current} 应仅第 {current} 页可见，实得 {visible:?}");
        }
    }

    #[test]
    fn judged_lazy_render_only_current_page_builds_widget() {
        // 判据5 端到端（懒渲染计数 hook）：3 页 StackLayout current:{{page}}，走
        // 折叠 → build_widgets_recursive 登记 layout_bindings → 解析 page=1 → substitute_layout_attrs
        // 真实 is_hidden_component 截断 → 再跑一次 build_widgets_recursive，注册表里
        // **只有当前页建件**（非当前页不建控件），证明「不进渲染」。
        let mut comps = vec![stack(Some(AttrValue::Interpolation("page".into())), 3)];
        WidgetFactory::fold_stack_layouts(&mut comps);

        let layout_of = |id: u64| LayoutResult { id, name: "Label".into(), x: 0.0, y: 0.0, width: 100.0, height: 50.0, children: vec![] };
        let stack_layout = LayoutResult {
            id: 1,
            name: "StackLayout".into(),
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
            children: vec![layout_of(10), layout_of(11), layout_of(12)],
        };

        // 第一遍登记（折叠后 hidden 仍是未解析 Expression）：三页 hidden 都应进 layout_bindings。
        let mut registry = WidgetRegistry::new();
        let mut ch: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr_b: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_b: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: std::slice::from_ref(&stack_layout), registry: &mut registry, callback_handlers: &mut ch, bindings: &mut bindings, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr_b, layout_bindings: &mut layout_b, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        for j in [10u64, 11, 12] {
            assert!(
                layout_b.get(&j).map(|v| v.iter().any(|(k, _)| k == "hidden")).unwrap_or(false),
                "第 {} 页 hidden 应分流进 layout_bindings", j - 10
            );
        }

        // 解析 page=1 走与生产同一出口（render_template），组装 resolved 后 substitute 写回具体值。
        let fields = fmap(&[("page", "1")]);
        let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (id, attrs) in &layout_b {
            for (name, expr) in attrs {
                if name != "hidden" {
                    continue;
                }
                let (out, diag) = interp::render_template(expr, &get);
                if diag.is_none() {
                    resolved.entry(*id).or_default().push((name.clone(), out));
                }
            }
        }
        WidgetFactory::substitute_layout_attrs(&mut comps, &resolved);

        // 真实截断：page=1 时仅第 1 页未被隐藏。
        assert!(is_hidden_component(&comps[0].children[0]), "page=1 时第 0 页应判为 hidden");
        assert!(!is_hidden_component(&comps[0].children[1]), "page=1 时第 1 页应可见");
        assert!(is_hidden_component(&comps[0].children[2]), "page=1 时第 2 页应判为 hidden");

        // 重建计数 hook：对折叠+回填后的树再跑一次 build_widgets_recursive，非当前页不建件。
        let mut reg2 = WidgetRegistry::new();
        let mut ch2: HashMap<(u64, EventType), String> = HashMap::new();
        let mut b2 = HashMap::new();
        let mut r2 = HashMap::new();
        let mut o2 = Vec::new();
        let mut ab2: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut lb2: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: std::slice::from_ref(&stack_layout), registry: &mut reg2, callback_handlers: &mut ch2, bindings: &mut b2, reverse_bindings: &mut r2, options_bindings: &mut o2, attr_bindings: &mut ab2, layout_bindings: &mut lb2, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        assert!(reg2.get(11).is_some(), "当前页 id=11 必须建件");
        assert!(reg2.get(10).is_none(), "非当前页 id=10 不得建件（懒渲染判据5）");
        assert!(reg2.get(12).is_none(), "非当前页 id=12 不得建件（懒渲染判据5）");
    }
}
/// advice.md §6.1 · **运行时切页**加固单测：`current: {{i}}` 走 `binding_base` 分支，
/// 折叠出的是 `hidden: Expression((i) != j)`——这本就是既有 `apply_layout_bindings` 通道，
/// 状态改 `i` 后重解析+重排+重建，目标页天然切过去。本组测试**不改生产代码**，只把
/// 「切页契约」钉成常驻断言，防止未来重构悄悄把绑定臂挪走或误把 `current` 变成一次性求值。
///
/// 与 `stack_layout_tests` 的分工：那边覆盖折叠形态 / 判据5 端到端 / 静态缺省；
/// 本模块覆盖**跨状态迁移**、**嵌套独立绑定**、**常量分支不参与运行时切换**（负向断言）。
#[cfg(test)]
mod stack_layout_runtime_switch_tests {
    use super::*;
    use huiyu_gui_ui::tree::interp;
    use huiyu_gui_ui::tree::locate::is_hidden_component;

    fn page(id: u64, text: &str) -> Component {
        let mut c = Component::new("Label".to_string());
        c.id = id;
        c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
        c
    }

    fn fmap(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// 折叠 + 用给定状态求值 → 返回可见页索引集合（0..n）。
    /// 与生产 `apply_layout_bindings` 同源：`AttrValue::Expression` 走 `wrap_expr_binding`
    /// 补 `{{}}` 后进 `interp::render_template` 求值为 `"true"`/`"false"`，再由 `substitute_layout_attrs`
    /// 经 `parse_layout_value` 烘回 `AttrValue::String`，最后交给 `is_hidden_component` 判定。
    fn visible_pages(comps: &[Component], n: usize, fields: &HashMap<String, String>) -> Vec<usize> {
        let get = |name: &str| -> Option<String> { fields.get(name).cloned() };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for j in 0..n {
            let child = &comps[0].children[j];
            if let Some(AttrValue::Expression(e)) = child.attributes.get("hidden") {
                // 与生产同一入口：Expression 需 wrap 成 `{{...}}` 才吃进 render_template
                // （见 wrap_expr_binding，widget_factory.rs L5564）。
                let wrapped = format!("{{{{{e}}}}}");
                let (out, diag) = interp::render_template(&wrapped, &get);
                if diag.is_none() {
                    resolved.entry(child.id).or_default().push(("hidden".into(), out));
                }
            }
        }
        let mut clone = comps.to_vec();
        WidgetFactory::substitute_layout_attrs(&mut clone, &resolved);
        (0..n).filter(|&j| !is_hidden_component(&clone[0].children[j])).collect()
    }

    /// **正向切页**：`current: {{page}}` 的三页折叠树，切 `page=0/1/2` 时恰有对应页可见——
    /// 与 `stack_layout_tests::mutual_exclusivity_at_eval_time_only_current_page_visible` 相比，
    /// 本用例多走一次「substitute 回填 → is_hidden_component 判定」的**真实截断出口**，
    /// 把折叠 → 反应式绑定 → 截断三段串成一条不断链的通路，防止某一环悄悄掉链子。
    #[test]
    fn runtime_switch_flips_target_page_only() {
        let mut s = Component::new("StackLayout".to_string());
        s.id = 1;
        s.attributes.insert("current".to_string(), AttrValue::Interpolation("page".into()));
        s.children = (0..3).map(|j| page(10 + j as u64, &format!("p{j}"))).collect();
        let mut comps = vec![s];
        WidgetFactory::fold_stack_layouts(&mut comps);

        for cur in 0..3usize {
            let fields = fmap(&[("page", cur.to_string().as_str())]);
            assert_eq!(
                visible_pages(&comps, 3, &fields),
                vec![cur],
                "page={cur} 应仅第 {cur} 页通过截断，实得 {:?}",
                visible_pages(&comps, 3, &fields),
            );
        }
    }

    /// **负向锁定**：`current: 1`（Number 常量）走的是另一分支——非当前页直接 `hidden: Bool(true)`，
    /// 无绑定、无表达式。即使运行时改了状态字段 `page` 也不会切页；本用例锁死这一「不参与反应式」
    /// 契约，防止重构误把 Number 也塞进 `binding_base` 分支引入隐形反应。
    #[test]
    fn constant_current_does_not_respond_to_state_change() {
        let mut s = Component::new("StackLayout".to_string());
        s.id = 1;
        s.attributes.insert("current".to_string(), AttrValue::Number(1.0, None));
        s.children = (0..3).map(|j| page(10 + j as u64, &format!("p{j}"))).collect();
        let mut comps = vec![s];
        WidgetFactory::fold_stack_layouts(&mut comps);

        // 无论 fields 里 page=0 / page=2，可见页集合恒为 [1]（常量分支已折叠为固定 bool）。
        for fake in ["0", "2", "9"] {
            let fields = fmap(&[("page", fake)]);
            assert_eq!(
                visible_pages(&comps, 3, &fields),
                vec![1],
                "常量 current=1 不得受 page={fake} 影响（折叠后无绑定）",
            );
        }
    }

    /// **嵌套独立绑定**：外层 `current: {{a}}` + 内层 `current: {{b}}`，两层各自折叠成
    /// 各自的表达式（`(a) != i` / `(b) != j`）。运行时只改 `a` 时不应影响内层折叠结果；反之亦然。
    #[test]
    fn nested_bound_stacks_fold_independently() {
        let mut inner = Component::new("StackLayout".to_string());
        inner.id = 20;
        inner.attributes.insert("current".to_string(), AttrValue::Interpolation("b".into()));
        inner.children = (0..2).map(|j| page(30 + j as u64, &format!("i{j}"))).collect();

        let mut outer = Component::new("StackLayout".to_string());
        outer.id = 1;
        outer.attributes.insert("current".to_string(), AttrValue::Interpolation("a".into()));
        outer.children = vec![page(10, "only"), inner];
        // 让 outer 只有 2 个子件（第 1 个是普通 Label、第 2 个是内层 StackLayout），
        // 这样 a=1 时可见的是内层 StackLayout 本身。

        let mut comps = vec![outer];
        WidgetFactory::fold_stack_layouts(&mut comps);
        let outer_ref = &comps[0];
        // 外层两个子件都写了 hidden 表达式，绑定基名都是 `a`。
        for (i, kid) in outer_ref.children.iter().enumerate() {
            match kid.attributes.get("hidden") {
                Some(AttrValue::Expression(e)) => {
                    assert!(e.contains("(a)"), "外层第 {i} 页 hidden 应含 (a)，实得 {e}");
                    assert!(e.contains(&format!("!= {i}")));
                }
                other => panic!("外层第 {i} 页 hidden 应为 Expression，实得 {other:?}"),
            }
        }
        // 内层同样独立折叠成 (b) != j；与外层 a 无耦合。
        let inner_ref = &outer_ref.children[1];
        for (j, kid) in inner_ref.children.iter().enumerate() {
            match kid.attributes.get("hidden") {
                Some(AttrValue::Expression(e)) => {
                    assert!(e.contains("(b)"), "内层第 {j} 页 hidden 应含 (b)，实得 {e}");
                    assert!(e.contains(&format!("!= {j}")));
                    assert!(!e.contains("(a)"), "内层折叠不应混入外层绑定基名 a");
                }
                other => panic!("内层第 {j} 页 hidden 应为 Expression，实得 {other:?}"),
            }
        }
    }

    /// **切页后重建的懒渲染契约**（与 `judged_lazy_render_only_current_page_builds_widget` 呼应）：
    /// 从 page=0 切到 page=2，重建后 id=10/11 都不建件、只有 id=12 建件——切走的页 widget **重建**
    /// （非存活），这是 §6.1 里「TextField 输入态丢失」的技术依据。
    #[test]
    fn switching_page_rebuilds_only_target_widget() {
        let mut s = Component::new("StackLayout".to_string());
        s.id = 1;
        s.attributes.insert("current".to_string(), AttrValue::Interpolation("page".into()));
        s.children = (0..3).map(|j| page(10 + j as u64, &format!("p{j}"))).collect();
        let mut comps = vec![s];
        WidgetFactory::fold_stack_layouts(&mut comps);

        let lay = |id: u64| LayoutResult { id, name: "Label".into(), x: 0.0, y: 0.0, width: 100.0, height: 50.0, children: vec![] };
        let root_layout = LayoutResult {
            id: 1,
            name: "StackLayout".into(),
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 200.0,
            children: vec![lay(10), lay(11), lay(12)],
        };

        // 状态切到 page=2 → 回填 → 建件；只有第 2 页应进注册表。
        let fields = fmap(&[("page", "2")]);
        let get = |n: &str| -> Option<String> { fields.get(n).cloned() };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for kid in &comps[0].children {
            if let Some(AttrValue::Expression(e)) = kid.attributes.get("hidden") {
                // 与生产 `wrap_expr_binding` 同口径：Expression 需 wrap 成 `{{...}}` 才吃进 render_template。
                let wrapped = format!("{{{{{e}}}}}");
                let (out, diag) = interp::render_template(&wrapped, &get);
                if diag.is_none() {
                    resolved.entry(kid.id).or_default().push(("hidden".into(), out));
                }
            }
        }
        WidgetFactory::substitute_layout_attrs(&mut comps, &resolved);

        let mut reg = WidgetRegistry::new();
        let mut ch: HashMap<(u64, EventType), String> = HashMap::new();
        let mut b = HashMap::new();
        let mut r = HashMap::new();
        let mut o = Vec::new();
        let mut ab: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut lb: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: std::slice::from_ref(&root_layout), registry: &mut reg, callback_handlers: &mut ch, bindings: &mut b, reverse_bindings: &mut r, options_bindings: &mut o, attr_bindings: &mut ab, layout_bindings: &mut lb, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        assert!(reg.get(12).is_some(), "page=2 时第 2 页须建件");
        assert!(reg.get(10).is_none(), "page=2 时第 0 页不得建件");
        assert!(reg.get(11).is_none(), "page=2 时第 1 页不得建件");
    }
}
/// 门禁：**继承底色必须真的注入到 Button**。
///
/// `Button::inherited_bg` 是 `#[bind(skip)]` 字段、DSL 里没有任何入口，唯一写入点就是构建期的
/// [`apply_inherited_bg`](crate::component::widget::widget_trait::apply_inherited_bg) ⇒
/// 控件级单测（button.rs）只能证明「拿到值就会擦」，证不了「拿得到值」。CheckBox 当年正是
/// 在这条注入链上断的（臂没写 → 字段恒 None → 擦除逻辑形同不存在），故这里跑真实主递归建树，
/// 把三种祖先形状钉成常驻断言：直接纯色祖先 / 透明容器继续上溯 / 无底 Window 的主题兜底播种。
#[cfg(test)]
mod button_inherited_bg_tests {
    use super::*;
    use crate::component::widget::button::Button;
    use crate::component::widget::label::BgSource;

    /// 这些用例改写全局 token 表，串行化以免与同 crate 其他换肤用例互相踩踏。
    static SKIN_REPLAY_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn lay(id: u64, name: &str, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: name.to_string(), x: 0.0, y: 0.0, width: 400.0, height: 120.0, children }
    }

    /// `BgSource` 只派生 `Clone, Copy`（无 `PartialEq`/`Debug`）⇒ 折成可比较、可打印的元组。
    /// kind：`-1`=未注入、`0`=祖先纯色、`1`=ThemeSurface（渐变/图片断链）、`2`=ThemeBackground、
    /// `3`=ThemeDialogBg（/ ：浮层宿主面板底色）。
    fn fingerprint(src: Option<BgSource>) -> (i32, u8, u8, u8, u8) {
        match src {
            Some(BgSource::Explicit(c)) => (0, c.red, c.green, c.blue, c.alpha),
            Some(BgSource::ThemeSurface) => (1, 0, 0, 0, 0),
            Some(BgSource::ThemeBackground) => (2, 0, 0, 0, 0),
            Some(BgSource::ThemeDialogBg) => (3, 0, 0, 0, 0),
            None => (-1, 0, 0, 0, 0),
        }
    }

    /// 按真实构建路径建树：先算 bg_map、再喂主递归。两处必须同源，否则注入侧永远拿空表——
    /// 这正是历史上 CheckBox/Button 「擦除逻辑写了但从不生效」的形态。
    fn build_with_bg(root: Component, root_layout: LayoutResult) -> WidgetRegistry {
        let comps = vec![root];
        let mut bg_map: HashMap<u64, BgSource> = HashMap::new();
        crate::component::widget::widget_trait::compute_inherited_bg_map(&comps, None, &mut bg_map);

        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &[root_layout], registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &bg_map, parent_id: None });
        registry
    }

    fn button_bg(reg: &WidgetRegistry, id: u64) -> (i32, u8, u8, u8, u8) {
        let w = reg.get(id).expect("按钮应建件");
        let g = w.lock().unwrap();
        let b = g.as_any().downcast_ref::<Button>().expect("应为 Button");
        fingerprint(b.inherited_bg)
    }

    /// ecg-mis 病例现场形状：白色标签条（`HLayout { background-color: #ffffff }`）里的
    /// `active-group` 按钮，常态底色 `transparent` ⇒ 必须拿到祖先的 #ffffff 才能擦掉上一帧高亮。
    #[test]
    fn button_in_solid_bar_inherits_that_color() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 12;
        btn.attributes.insert("background-color".to_string(), AttrValue::String("transparent".to_string()));

        let mut bar = Component::new("HLayout".to_string());
        bar.id = 11;
        bar.attributes.insert("background-color".to_string(), AttrValue::Color("#ffffff".to_string()));
        bar.children.push(btn);

        let reg = build_with_bg(bar, lay(11, "HLayout", vec![lay(12, "Button", vec![])]));
        assert_eq!(
            button_bg(&reg, 12),
            (0, 255, 255, 255, 255),
            "白底标签条里的按钮应继承到祖先纯色 #ffffff（kind 0=Explicit）"
        );
    }

    /// 中间层是透明容器时须继续向上穿透继承（`node_solid_bg` 对 alpha=0 返回 None 的用意）：
    /// 否则夹一层 `VLayout` 就把继承打断、按钮退回「不擦」，病例复发。
    #[test]
    fn transparent_middle_container_passes_inheritance_through() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 14;
        btn.attributes.insert("background-color".to_string(), AttrValue::String("transparent".to_string()));

        let mut mid = Component::new("VLayout".to_string());
        mid.id = 13;
        mid.attributes.insert("background-color".to_string(), AttrValue::Color("#00000000".to_string()));
        mid.children.push(btn);

        let mut outer = Component::new("HLayout".to_string());
        outer.id = 12;
        outer.attributes.insert("background-color".to_string(), AttrValue::Color("#f5f7fa".to_string()));
        outer.children.push(mid);

        let reg = build_with_bg(
            outer,
            lay(12, "HLayout", vec![lay(13, "VLayout", vec![lay(14, "Button", vec![])])]),
        );
        assert_eq!(
            button_bg(&reg, 14),
            (0, 0xf5, 0xf7, 0xfa, 255),
            "透明中间层不得断链：应继承到祖父 #f5f7fa"
        );
    }

    /// 无底 `Window` 直接子件按 `ThemeBackground` 播种（枚举变体而非烘死色值 ⇒ 运行期换主题仍跟得上）。
    #[test]
    fn button_under_bgless_window_seeds_theme_background() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 22;
        btn.attributes.insert("background-color".to_string(), AttrValue::String("transparent".to_string()));

        let mut win = Component::new("Window".to_string());
        win.id = 21;
        win.children.push(btn);

        let reg = build_with_bg(win, lay(21, "Window", vec![lay(22, "Button", vec![])]));
        assert_eq!(button_bg(&reg, 22), (2, 0, 0, 0, 0), "无底 Window 下的按钮应按 ThemeBackground 播种");
    }

    /// 祖先写渐变 ⇒ `node_solid_bg` 返回 `ThemeSurface` 断链：Button 侧据此**拒绝铺实底**
    /// （在渐变上挖一块纯色比残留更糟），这里钉住「注入的是断链标记、不是某个纯色」。
    #[test]
    fn gradient_ancestor_yields_theme_surface_not_a_solid() {
        let mut btn = Component::new("Button".to_string());
        btn.id = 32;
        btn.attributes.insert("background-color".to_string(), AttrValue::String("transparent".to_string()));

        let mut bar = Component::new("HLayout".to_string());
        bar.id = 31;
        bar.attributes.insert(
            "background-color".to_string(),
            AttrValue::String("linear-gradient(to right, #ffffff, #eeeeee)".to_string()),
        );
        bar.children.push(btn);

        let reg = build_with_bg(bar, lay(31, "HLayout", vec![lay(32, "Button", vec![])]));
        assert_eq!(button_bg(&reg, 32), (1, 0, 0, 0, 0), "渐变祖先应断链为 ThemeSurface（kind 1）");
    }

    /// 换肤改写祖先 `var(--bar-bg)` 后，透明子件构建期烘焙的继承底色必须刷新：
    /// 否则顶栏导航按钮仍用旧皮肤色铺底/擦除，真机表现为「紫底顶栏夹蓝条」。
    #[test]
    fn style_token_replay_refreshes_inherited_button_bg() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SKIN_REPLAY_TEST_LOCK.lock().unwrap();
        let saved = crate::ui::style_sheet::style_tokens();
        let mut blue = std::collections::HashMap::new();
        blue.insert("bar-bg".into(), "#1e5eb8".into());
        crate::ui::style_sheet::set_style_tokens(blue.clone());

        let mut btn = Component::new("Button".to_string());
        btn.id = 42;
        btn.attributes.insert("background-color".to_string(), AttrValue::String("transparent".to_string()));
        let mut bar = Component::new("HLayout".to_string());
        bar.id = 41;
        bar.attributes.insert("background-color".to_string(), AttrValue::String("var(--bar-bg)".to_string()));
        bar.children.push(btn);

        let mut styled = vec![bar.clone()];
        let mut snap = huiyu_gui_ui::tree::style::InlineStyleSnapshot::new();
        huiyu_gui_ui::tree::style::capture_inline_styles(&styled, &mut snap);
        huiyu_gui_ui::tree::style::apply_styles_with_tokens(&mut styled, &[], None, &snap, &blue);
        assert_eq!(
            styled[0].attributes.get("background-color"),
            Some(&AttrValue::Color("#1e5eb8".to_string()))
        );
        let reg = build_with_bg(styled[0].clone(), lay(41, "HLayout", vec![lay(42, "Button", vec![])]));
        assert_eq!(button_bg(&reg, 42), (0, 0x1e, 0x5e, 0xb8, 255));

        let mut purple = std::collections::HashMap::new();
        purple.insert("bar-bg".into(), "#5b42aa".into());
        crate::ui::style_sheet::set_style_tokens(purple.clone());
        let mut styled2 = vec![bar];
        huiyu_gui_ui::tree::style::apply_styles_with_tokens(&mut styled2, &[], None, &snap, &purple);
        crate::component::widget::widget_trait::refresh_inherited_bg(&reg, &styled2);
        assert_eq!(
            button_bg(&reg, 42),
            (0, 0x5b, 0x42, 0xaa, 255),
            "换肤后透明按钮应继承新的 bar-bg，而不是残留构建期的旧色"
        );

        crate::ui::style_sheet::set_style_tokens(saved);
    }

    /// 端到端复现「换肤换不干净」两条链路：
    /// ① 顶栏 `var(--bar-bg)` 改写后，透明按钮/标题烘焙的继承底色必须刷新；
    /// ② `:active` 等伪类样式经 `current_style_values` → `widget_attr_for_style_prop`
    ///    下发到 Button 的 `active-bg-color` / `active-text-color`，不能停在旧皮肤色。
    /// 真机表现为「蓝底顶栏夹紫块 + 选中页签残留绿底」。
    #[test]
    fn skin_token_replay_updates_baked_bar_and_active_pseudo_colors() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SKIN_REPLAY_TEST_LOCK.lock().unwrap();
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        let mut green = std::collections::HashMap::new();
        green.insert("bar-bg".into(), "#1b7a4b".into());
        green.insert("primary".into(), "#18A058".into());
        green.insert("primary-light".into(), "#e8f7ef".into());

        let mut blue = std::collections::HashMap::new();
        blue.insert("bar-bg".into(), "#1e5eb8".into());
        blue.insert("primary".into(), "#409EFF".into());
        blue.insert("primary-light".into(), "#ecf5ff".into());

        crate::ui::style_sheet::set_style_tokens(green.clone());
        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".skin-bar" background-color: "var(--bar-bg)" }
            Style { selector: ".skin-accent-toggle" active-background-color: "var(--primary-light)" active-color: "var(--primary)" }
            HLayout { class: "skin-bar" Button { class: "skin-accent-toggle" } }
        "##);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        comps[0].id = 41;
        comps[0].children[0].id = 42;
        assert_eq!(
            comps[0].attributes.get("background-color"),
            Some(&AttrValue::Color("#1b7a4b".to_string()))
        );
        assert_eq!(
            comps[0].children[0].active_attributes.get("background-color"),
            Some(&AttrValue::Color("#e8f7ef".to_string()))
        );

        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let reg = build_with_bg(comps[0].clone(), layouts[0].clone());
        assert_eq!(button_bg(&reg, 42), (0, 0x1b, 0x7a, 0x4b, 255), "预置：绿底顶栏");
        {
            let ptr = reg.get(42).unwrap();
            let g = ptr.lock().unwrap();
            let b = g.as_any().downcast_ref::<Button>().unwrap();
            assert_eq!(b.active_bg_color.as_deref(), Some("#e8f7ef"), "预置：绿色选中底");
            assert_eq!(b.active_text_color.as_deref(), Some("#18A058"), "预置：绿色选中字");
        }

        let view_id = next_test_view_id();
        let info = ViewInfo::new(
            view_id,
            "SkinReplayView".to_string(),
            "ui/__test_skin_replay".to_string(),
            comps,
            layouts,
            Arc::new(std::sync::Mutex::new(reg)),
        );
        VIEW_REGISTRY.write().unwrap().register(info);

        crate::ui::style_sheet::set_style_tokens(blue);
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        let reg = reg.lock().unwrap();
        assert_eq!(button_bg(&reg, 42), (0, 0x1e, 0x5e, 0xb8, 255), "换蓝后透明按钮须继承蓝底");
        {
            let ptr = reg.get(42).unwrap();
            let g = ptr.lock().unwrap();
            let b = g.as_any().downcast_ref::<Button>().unwrap();
            assert_eq!(b.active_bg_color.as_deref(), Some("#ecf5ff"), "换蓝后 :active 底色须刷新");
            assert_eq!(b.active_text_color.as_deref(), Some("#409EFF"), "换蓝后 :active 字色须刷新");
        }
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
    }

    /// 换肤契约第 ③ 环：token 变化即使不命中任何声明式样式，也必须让全部活视图请求全量重绘，
    /// 否则 Pagination / Table 图标等直读 token 的自绘组件会停在旧像素。
    #[test]
    fn style_tokens_contract_requests_full_render_without_declarative_changes() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SKIN_REPLAY_TEST_LOCK.lock().unwrap();
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        let mut tokens = std::collections::HashMap::new();
        tokens.insert("only-self-drawn-token".into(), "#123456".into());

        let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r##"VLayout { Button { text: "ok" } }"##,
        );
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let reg = build_with_bg(comps[0].clone(), layouts[0].clone());
        let view_id = next_test_view_id();
        let info = ViewInfo::new(
            view_id,
            "SelfDrawnSkinView".to_string(),
            "ui/__test_self_drawn_skin".to_string(),
            comps,
            layouts,
            Arc::new(std::sync::Mutex::new(reg)),
        );
        VIEW_REGISTRY.write().unwrap().register(info);

        crate::ui::style_sheet::set_style_tokens(tokens);
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        assert!(
            reg.lock().unwrap().pending_full_render(),
            "无声明式属性变化也须请求全量重绘"
        );
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
    }
}
/// **容器内层布局类绑定登记 + 页内件回灌可达性**常驻门禁。
///
/// 改造前 [`WidgetFactory::register_dialog_inner_bindings`] 没有 layout_bindings 通道，且布局类属性
/// 连 attr_bindings 也不进：写在 Tab 页 / 抽屉 / 对话框里的 `height: {{h}}`、条件分支折叠出的
/// `hidden: {{flag}}` 属于**两张表都不签的静默丢弃**——改模型既不重排也不隐藏。ScrollView 内层
/// 早已走布局表，两处口径分叉正是 「页内容不参与模型绑定」的实际成分。
/// 现统一到与主递归同一张表、同一判据，本模子把它们钉死（含一条 E2E：页内件确能被绑定重放命中）。
#[cfg(test)]
mod persistent_inset_tests {
    use super::*;
    use crate::ui::persistent_layer::{Dock, LayerAnchor};

    /// 根 `VLayout` 铺满 + 一个 100px 高 `Label`（够简单，只为读根节点几何）。
    fn tree() -> Vec<Component> {
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("text".to_string(), AttrValue::String("x".into()));
        label.attributes.insert("height".to_string(), AttrValue::Number(100.0, Some("px".into())));
        let mut root = Component::new("VLayout".to_string());
        root.attributes.insert("width".to_string(), AttrValue::MatchParent);
        root.attributes.insert("height".to_string(), AttrValue::MatchParent);
        root.children.push(label);
        vec![root]
    }

    /// 门禁①（advice §65）：`Dock::Top(50)` 让位后，内容根 `y == 50`、高 `== H − 50`。
    /// 热重载若走整窗定位，这里会是 `y == 0 / h == H`——正是「整页上移 inset」的来源。
    #[test]
    fn top_dock_insets_content_root() {
        let comps = tree();
        let anchors = vec![LayerAnchor::edge(Dock::Top(50.0))];
        let (layouts, inset) =
            WidgetFactory::locate_content_with_anchors(&anchors, &comps, 1536, 897, None);
        assert_eq!(
            inset.expect("有常驻层时必须返回内缩值（日志要靠它落 content 尺寸）"),
            (0.0, 50.0, 1536.0, 847.0)
        );
        let root = &layouts[0];
        assert_eq!(root.y, 50.0, "内容根顶边应让出常驻层（热重载态不得为 0）");
        assert_eq!(root.height, 847.0, "内容根高度应扣除常驻层厚度");
    }

    /// 弹框默认居中：常驻顶栏让位后，显式 `position: center` 与缺省（不写 position）的
    /// Dialog 都按**整窗**居中（y = (H - h)/2），不再因内容区下移 dy/2 而视觉偏下；
    /// 贴边 / 显式 x/y 的浮层保持内容区口径不变。
    #[test]
    fn dialog_centers_in_full_window_with_top_dock() {
        let mut comps = tree();
        let mut explicit = Component::new("Dialog".to_string());
        explicit.attributes.insert("width".to_string(), AttrValue::Number(400.0, Some("px".into())));
        explicit.attributes.insert("height".to_string(), AttrValue::Number(280.0, Some("px".into())));
        explicit.attributes.insert("position".to_string(), AttrValue::String("center".into()));
        let mut implicit = Component::new("Dialog".to_string());
        implicit.attributes.insert("width".to_string(), AttrValue::Number(400.0, Some("px".into())));
        implicit.attributes.insert("height".to_string(), AttrValue::Number(280.0, Some("px".into())));
        let mut custom = Component::new("Dialog".to_string());
        custom.attributes.insert("width".to_string(), AttrValue::Number(400.0, Some("px".into())));
        custom.attributes.insert("height".to_string(), AttrValue::Number(280.0, Some("px".into())));
        custom.attributes.insert("x".to_string(), AttrValue::Number(12.0, Some("px".into())));
        custom.attributes.insert("y".to_string(), AttrValue::Number(34.0, Some("px".into())));
        comps[0].children.push(explicit);
        comps[0].children.push(implicit);
        comps[0].children.push(custom);

        let anchors = vec![LayerAnchor::edge(Dock::Top(50.0))];
        let (layouts, _) =
            WidgetFactory::locate_content_with_anchors(&anchors, &comps, 1536, 897, None);
        // tree() 根下本来就有一个 Label，后追加的三颗 Dialog 依次排在 1/2/3
        let kids = &layouts[0].children;
        let expected_y = (897.0 - 280.0) / 2.0;
        assert_eq!(kids[1].y, expected_y, "显式 position: center 应按整窗居中");
        assert_eq!(kids[2].y, expected_y, "缺省（不写 position）Dialog 应按整窗居中");
        assert_eq!((kids[3].x, kids[3].y), (12.0, 50.0 + 34.0), "显式 x/y 仍相对内容区");
    }

    /// 门禁③（advice §65）：无常驻层时逐位等价 `locate_with_size`（钉零回归）。
    #[test]
    fn no_anchor_matches_plain_locate() {
        let comps = tree();
        let (layouts, inset) = WidgetFactory::locate_content_with_anchors(&[], &comps, 800, 600, None);
        assert!(inset.is_none(), "无锚不应产生内缩值");
        let plain = huiyu_gui_ui::tree::locate::locate_with_size(&comps, 800, 600);
        assert_eq!(
            (layouts[0].x, layouts[0].y, layouts[0].width, layouts[0].height),
            (plain[0].x, plain[0].y, plain[0].width, plain[0].height)
        );
    }

    /// 门禁②（advice §65）：同一输入重复定位逐位一致——热重载（连续两次）不应把内容
    /// 越挪越偏。这条钉住「内缩只施加一次」：`inset_layouts_multi` 若对已内缩的树再跑一遍，
    /// 第二次就会 y=100。
    #[test]
    fn repeated_locate_is_idempotent() {
        let comps = tree();
        let anchors = vec![LayerAnchor::edge(Dock::Top(50.0))];
        let first = WidgetFactory::locate_content_with_anchors(&anchors, &comps, 1536, 897, None).0;
        let second = WidgetFactory::locate_content_with_anchors(&anchors, &comps, 1536, 897, None).0;
        assert_eq!(
            (first[0].x, first[0].y, first[0].width, first[0].height),
            (second[0].x, second[0].y, second[0].width, second[0].height),
            "两次热重载的内缩结果必须逐位一致"
        );
    }

    /// advice §67 门禁③：`apply_layout_attr` 的回写腿必须写进 `Component` 树、且 `AttrValue`
    /// 变体与读端对齐——`weight` 读 `Weight(i32)`、`padding` 读 `Values(..)`。变体写错会
    /// 「值写进去了但布局引擎读不到」，比不写更难查。
    #[test]
    fn layout_attr_writes_back_with_matching_attr_value_variant() {
        let mut child = Component::new("Label".to_string());
        child.id = 2;
        let mut root = Component::new("VLayout".to_string());
        root.id = 1;
        root.children.push(child);
        let mut comps = vec![root];

        // weight ⇒ AttrValue::Weight
        let val = WidgetFactory::layout_attr_value("weight", "30").expect("weight 应可解析");
        assert!(WidgetFactory::write_attr_into_components(&mut comps, 2, "weight", val));
        match comps[0].children[0].attributes.get("weight") {
            Some(AttrValue::Weight(w)) => assert_eq!(*w, 30),
            other => panic!("weight 必须写成 Weight(i32)，实得 {:?}", other),
        }

        // padding 简写 ⇒ AttrValue::Values（expand_box_shorthand 只认这个变体）
        let val = WidgetFactory::layout_attr_value("padding", "8 12").expect("padding 应可解析");
        assert!(WidgetFactory::write_attr_into_components(&mut comps, 2, "padding", val));
        assert!(
            matches!(comps[0].children[0].attributes.get("padding"), Some(AttrValue::Values(v)) if v.len() == 2),
            "padding 简写必须写成 Values，否则 get_padding 的简写分支读不到"
        );

        // 找不到 id / 非布局属性 / 非法值 ⇒ 一律 false，且不动树
        let before = comps[0].children[0].attributes.len();
        let val = WidgetFactory::layout_attr_value("weight", "10").unwrap();
        assert!(!WidgetFactory::write_attr_into_components(&mut comps, 99, "weight", val));
        assert_eq!(comps[0].children[0].attributes.len(), before, "未命中的写入不得改动任何节点");
        assert!(WidgetFactory::layout_attr_value("padding", "abc").is_none(), "非法 padding 不得产出值");
        assert!(WidgetFactory::layout_attr_value("padding", "1 2 3 4 5").is_none(), "超 4 段不得产出值");
    }
}
#[cfg(test)]
mod inner_layout_binding_tests {
    use super::*;
    use crate::component::widget::label::Label;
    use crate::component::widget::tab::TabControl;

    /// 主递归跑完后的登记表 + 注册表（E2E 用例要从注册表里拿到宿主 widget）。
    struct Built {
        registry: WidgetRegistry,
        attr: HashMap<u64, Vec<(String, String)>>,
        layout: HashMap<u64, Vec<(String, String)>>,
        fields: HashMap<String, u64>,
    }

    fn lay(id: u64, name: &str, children: Vec<LayoutResult>) -> LayoutResult {
        LayoutResult { id, name: name.to_string(), x: 0.0, y: 0.0, width: 600.0, height: 400.0, children }
    }

    fn build(root: Component, root_layout: LayoutResult) -> Built {
        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[root], layout_results: &[root_layout], registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        Built { registry, attr, layout, fields }
    }

    /// `Tab(id=1) { TabPage(id=8, title="A") { Label(id=2, height/hidden/text 均为 {{}}) } }`。
    /// 页子件不走主布局引擎，故 Tab 的 `layout.children` 为空（真机形态同 tab_inner_binding_tests）。
    fn bound_tab() -> (Component, LayoutResult) {
        let mut label = Component::new("Label".to_string());
        label.id = 2;
        label.attributes.insert("text".to_string(), AttrValue::Interpolation("count".to_string()));
        label.attributes.insert("height".to_string(), AttrValue::Interpolation("panel_h".to_string()));
        label.attributes.insert("hidden".to_string(), AttrValue::Interpolation("hide_flag".to_string()));

        let mut page = Component::new("TabPage".to_string());
        page.id = 8;
        page.attributes.insert("title".to_string(), AttrValue::String("A".to_string()));
        page.children.push(label);

        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.children.push(page);
        (tab, lay(1, "Tab", Vec::new()))
    }

    /// 页内件的布局类绑定进 `layout_bindings`，非布局类照旧进 `attr_bindings`：
    /// 两张表互斥，谁也不能抄袭对方（布局属性落属性表 = 既不重排也不被 locate 消费）。
    #[test]
    fn tab_page_layout_attrs_go_to_layout_table() {
        let (tab, tab_layout) = bound_tab();
        let built = build(tab, tab_layout);

        let has = |t: &HashMap<u64, Vec<(String, String)>>, attr: &str, field: &str| {
            t.get(&2).map(|v| v.contains(&(attr.to_string(), field.to_string()))).unwrap_or(false)
        };
        assert!(has(&built.layout, "height", "panel_h"), "页内 Label 的 height: {{panel_h}} 应进布局绑定表");
        assert!(has(&built.layout, "hidden", "hide_flag"), "页内 Label 的 hidden: {{hide_flag}} 应进布局绑定表");
        assert!(!has(&built.attr, "height", "panel_h") && !has(&built.attr, "hidden", "hide_flag"),
            "布局类绑定不得混进 attr_bindings，实得: {:?}", built.attr.get(&2));
        assert!(has(&built.attr, "text", "count"), "非布局的 text: {{count}} 仍走 attr_bindings");
        assert_eq!(built.fields.get("panel_h"), None, "布局类字段不进字段→件 id 反查表（同主递归口径）");
    }

    /// 条件分支折叠出的 `hidden` 是 `AttrValue::Expression` 形态（常量文本），也必须被收进布局表——
    /// 否则页内互斥分支会全部显示（与 ScrollView 内层  修的是同一个洞）。
    #[test]
    fn tab_page_conditional_hidden_expression_is_collected() {
        let mut label = Component::new("Label".to_string());
        label.id = 2;
        label.attributes.insert("hidden".to_string(), AttrValue::Expression("flag > 0".to_string()));

        let mut page = Component::new("TabPage".to_string());
        page.id = 8;
        page.attributes.insert("title".to_string(), AttrValue::String("A".to_string()));
        page.children.push(label);

        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.children.push(page);

        let built = build(tab, lay(1, "Tab", Vec::new()));
        assert_eq!(
            built.layout.get(&2).cloned().unwrap_or_default(),
            vec![("hidden".to_string(), "{{flag > 0}}".to_string())],
            "页内件的表达式 hidden 应被包回花括号登记进布局表"
        );
        assert!(built.attr.get(&2).map(|v| v.iter().all(|(k, _)| k != "hidden")).unwrap_or(true),
            "表达式形态的布局属性不得再落进 attr_bindings");
    }

    /// TabPage 自身的 `hidden: {{sub_tabs_locked}}` 也必须进布局表：
    /// 烘回成字面量后由 Tab 建件臂读成页签隐藏/跳过命中/选中钳制。
    #[test]
    fn tab_page_own_hidden_binding_is_collected() {
        let mut page = Component::new("TabPage".to_string());
        page.id = 8;
        page.attributes.insert("title".to_string(), AttrValue::String("危急值维护".to_string()));
        page.attributes.insert("value".to_string(), AttrValue::String("critical".to_string()));
        page.attributes.insert("hidden".to_string(), AttrValue::Interpolation("sub_tabs_locked".to_string()));

        let mut active = Component::new("TabPage".to_string());
        active.id = 9;
        active.attributes.insert("title".to_string(), AttrValue::String("用户管理".to_string()));
        active.attributes.insert("value".to_string(), AttrValue::String("user".to_string()));

        let mut tab = Component::new("Tab".to_string());
        tab.id = 1;
        tab.attributes.insert("active-value".to_string(), AttrValue::String("user".to_string()));
        tab.children.push(active);
        tab.children.push(page);

        let built = build(tab.clone(), lay(1, "Tab", Vec::new()));
        assert_eq!(
            built.layout.get(&8).cloned().unwrap_or_default(),
            vec![("hidden".to_string(), "sub_tabs_locked".to_string())],
            "TabPage 自身的 hidden 绑定应进布局表"
        );
        let mut resolved = HashMap::new();
        resolved.insert(8, vec![("hidden".to_string(), "true".to_string())]);
        let mut substituted = vec![tab];
        WidgetFactory::substitute_layout_attrs(&mut substituted, &resolved);
        let tab_node = &substituted[0].children[1];
        assert!(matches!(tab_node.attributes.get("hidden"), Some(AttrValue::String(s)) if s == "true"),
            "烘回后应落成字符串字面量 true");
    }

    /// 同一登记器服务全部宿主：抽屉 / 对话框里的布局绑定同样进布局表（钉住口径不再按宿主分叉）。
    #[test]
    fn dialog_inner_layout_attrs_share_the_same_channel() {
        let mut label = Component::new("Label".to_string());
        label.id = 21;
        label.attributes.insert("width".to_string(), AttrValue::Interpolation("panel_w".to_string()));

        let mut drawer = Component::new("Drawer".to_string());
        drawer.id = 20;
        drawer.children.push(label);

        let built = build(drawer, lay(20, "Drawer", Vec::new()));
        assert!(
            built.layout.get(&21).map(|v| v.contains(&("width".to_string(), "panel_w".to_string()))).unwrap_or(false),
            "浮层内件的布局绑定应与 Tab 页同进一张表，实得: {:?}",
            built.layout.get(&21)
        );
    }

    /// 零回归：主树子件的布局绑定本来就在布局表，收敛到同一个写法后行为逐字不变。
    #[test]
    fn main_tree_layout_binding_is_unchanged() {
        let mut label = Component::new("Label".to_string());
        label.id = 42;
        label.attributes.insert("height".to_string(), AttrValue::Interpolation("panel_h".to_string()));

        let mut bar = Component::new("HLayout".to_string());
        bar.id = 41;
        bar.children.push(label);

        let built = build(bar, lay(41, "HLayout", vec![lay(42, "Label", Vec::new())]));
        assert!(built.layout.get(&42).map(|v| v.contains(&("height".to_string(), "panel_h".to_string()))).unwrap_or(false));
        assert!(built.attr.get(&42).map(|v| v.is_empty()).unwrap_or(true), "主树布局绑定不得写进 attr_bindings");
    }

    /// **E2E 可达性**：页内件不进主注册表，但绑定重放 `set_widget_attr(子件 id)` 必须经宿主穿透
    /// 真正写进那个 widget——这才是 「页内容不吃绑定」的正反面证（仅登记不可达没有意义）。
    #[test]
    fn tab_page_inner_widget_receives_scalar_binding() {
        let (tab, tab_layout) = bound_tab();
        let mut built = build(tab, tab_layout);
        assert!(built.registry.get(2).is_none(), "页内件不得泄漏进主注册表");

        // apply_attr_bindings 的下发出入口：id 主表 miss → Tab 分支 set_inner_widget_attr
        built.registry.set_widget_attr(2, "text", "77");

        let host = built.registry.get(1).expect("Tab 宿主应在主注册表");
        let guard = host.lock().unwrap();
        let tabc = guard.as_any().downcast_ref::<TabControl>().expect("id=1 应为 TabControl");
        let inner = tabc.find_widget_by_id(2).expect("页内件应按 component id 命中");
        let w = inner.lock().unwrap();
        let label = w.as_any().downcast_ref::<Label>().expect("页内件应为 Label");
        assert_eq!(label.text, "77", "绑定重放的值必须真正落到页内 Label 上");
    }

    /// 只提供 `get_field` 的最小视图替身：让下游那条测试走生产**同一个**求值出口
    /// [`WidgetFactory::eval_binding_expr`]，而不是在测试里另写一份判据自证。
    struct FieldView {
        fields: HashMap<String, String>,
    }

    #[async_trait]
    impl CallbackHandler for FieldView {}

    #[async_trait]
    impl View for FieldView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "FieldView"
        }
        fn get_field(&self, name: &str) -> Option<String> {
            self.fields.get(name).cloned()
        }
    }

    /// 运行期**下游**闭环（与 `case_when_integration_tests::scrollview_inner_conditional_hidden_substitutes_and_truncates`
    /// 同构）：页内件登记进布局表后，必须能被生产同款链路「`eval_binding_expr` 求值 →
    /// `substitute_layout_attrs` 按 component id 烘回 DSL 树」命中，并被真实的 `is_hidden_component` 判出。
    /// 否则「进表」只是纸面修复：Tab 页里的 `hidden` / 尺寸绑定仍会停在未解析形态，整树重建读不到具体值。
    #[test]
    fn tab_page_layout_binding_substitutes_into_dsl_tree() {
        let (tab, _) = bound_tab();
        let mut comps = vec![tab.clone()];
        let built = build(tab, lay(1, "Tab", Vec::new()));

        let view: Box<dyn View> = Box::new(FieldView {
            fields: [
                ("hide_flag".to_string(), "true".to_string()),
                ("panel_h".to_string(), "120".to_string()),
                ("count".to_string(), "7".to_string()),
            ]
            .into_iter()
            .collect(),
        });

        // 与 `apply_layout_bindings` 阶段 2 逐字同形的解析步（走真实登记得表的布局项）。
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (id, attrs) in &built.layout {
            for (attr_name, expr) in attrs {
                if let Some(val) = WidgetFactory::eval_binding_expr(&*view, expr) {
                    resolved.entry(*id).or_default().push((attr_name.clone(), val));
                }
            }
        }
        assert!(resolved.contains_key(&2), "页内件的布局绑定应解析出具体值，实得 {resolved:?}");

        WidgetFactory::substitute_layout_attrs(&mut comps, &resolved);

        let label = &comps[0].children[0].children[0]; // Tab(1) → TabPage(8) → Label(2)
        assert_eq!(label.id, 2, "烘回必须按 component id 命中页内件");
        assert!(
            huiyu_gui_ui::tree::locate::is_hidden_component(label),
            "hidden 烘成具体值后应被真实截断判据读到（否则页内显隐绑定只是纸面登记）"
        );
        assert!(
            matches!(label.attributes.get("height"), Some(AttrValue::Number(v, _)) if (*v - 120.0).abs() < f32::EPSILON),
            "height 应被烘成可被 locate 消费的具体数值，实得 {:?}",
            label.attributes.get("height")
        );
    }
}
/// **数据驱动的常驻层显隐**：执行侧无头门禁测试。
///
/// 与相邻测试的分工（避免同一条判据钉四处）：`locate.rs` 的 `window_config_parses_rail_visible_binding`
/// 钉解析口径，`persistent_layer::tests` 钉声明表的回报/摘除/回收，`interp::tests` 钉真值分级；
/// 本模块只钉**唯一求值出口** [`WidgetFactory::apply_rail_visible_expr`] 的五档读数——
/// 按模型值翻转、集合行数取值、同值幂等、求值失败冻结、未声明零参与。
///
/// 基线一律靠 DSL 静态声明 `persistent-layer: all` 钉死，而不是依赖进程级名单：名单是全局表、
/// 并跑用例会临时改它，异步用例又不能在 `.await` 之间持 `Std Mutex` 守卫（future 不 `Send`）。
/// 静态声明写在运行期覆盖**之下**一层 ⇒ 「没有覆盖」时判定恒为 true，读数确定。
#[cfg(test)]
mod rail_visible_tests {
    use super::*;
    use crate::ui::persistent_layer;
    use huiyu_gui_ui::tree::locate::locate_multi_window;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 标量字段表与集合行数表都可寻址的视图替身。
    ///
    /// 为何不复用 `min_replay_tests::MapView`：那张替身没有 `collection_row_count` 覆写，而
    /// 「行 Vec 取不到值」正是本建议要解决的第一现场（派生宏的 `get_field` 对 `Vec<T>` 恒回
    /// `None`）。宏视图里这条由生成的 `__hyui_collection_len` 承担，替身手工实现同一条口径。
    struct RailProbeView {
        fields: Arc<Mutex<HashMap<String, String>>>,
        rows: Arc<Mutex<HashMap<String, usize>>>,
    }

    #[async_trait]
    impl CallbackHandler for RailProbeView {}

    #[async_trait]
    impl View for RailProbeView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "RailProbeView"
        }
        fn get_field(&self, name: &str) -> Option<String> {
            self.fields.lock().unwrap().get(name).cloned()
        }
        fn collection_row_count(&self, name: &str) -> Option<usize> {
            self.rows.lock().unwrap().get(name).copied()
        }
    }

    /// 一个已注册内容视图 + 已回报的 `rail-visible` 声明；`Drop` 里反注册并回收两张全局表。
    struct Fixture {
        view_id: ViewId,
        ui_name: String,
        window: u64,
        fields: Arc<Mutex<HashMap<String, String>>>,
        rows: Arc<Mutex<HashMap<String, usize>>>,
    }

    impl Fixture {
        /// 改标量字段（下一次求值看到新值）。
        fn set(&self, name: &str, value: &str) {
            self.fields.lock().unwrap().insert(name.to_string(), value.to_string());
        }
        /// 改集合行数（模拟业务在回调里换掉 `table_items`）。
        fn set_rows(&self, name: &str, rows: usize) {
            self.rows.lock().unwrap().insert(name.to_string(), rows);
        }
        /// 当前生效的门控判定（走生产同一入口）。
        fn retained(&self) -> bool {
            WidgetFactory::is_persistent_retained_for_view(Some(self.window), self.view_id)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            // 视图与声明都要收：DSL_RAIL_BINDING 条目残留会让后续用例多走一次查表（无害），
            // 但运行期覆盖残留会把本用例的翻转态带进别人的断言里 ⇒ 必须一并回收。
            VIEW_REGISTRY.write().unwrap().unregister(self.view_id);
            persistent_layer::declare_dsl_retention(&self.ui_name, &[]);
            persistent_layer::clear_runtime_visibility_for_window(self.window);
        }
    }

    /// 起一个场景：注册内容视图，并按 `binding`（`rail-visible` 声明原文，`None` = 不声明）回报一次。
    ///
    /// 声明里刻意同时写 `persistent-layer: all`：它把「无运行期覆盖时的基线」钉成 true（见模块头），
    /// 顺带验证两类声明在同一次回报里正交共存。
    async fn scene(binding: Option<&str>) -> Fixture {
        // 界面名与窗口 id 都取进程内独占值：DSL 表按 ui_name 索引、覆盖表按 (window, ui_name) 索引。
        let seq = next_test_view_id();
        let ui_name = format!("ui/__test_m89_content_{seq}");
        let window = 9_700_000 + seq;

        let dsl = "Window { width: 800; height: 600; VLayout { Label { text: \"内容\" } } }";
        let defs = locate_multi_window(&parse_layout(dsl)).windows;
        assert_eq!(defs.len(), 1, "单 `Window` 根应产出一条窗口定义");

        let fields: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
        let rows: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
        let view_ref: ViewRef = Arc::new(AsyncMutex::new(
            Box::new(RailProbeView { fields: fields.clone(), rows: rows.clone() }) as Box<dyn View>,
        ));
        let view_id = WidgetFactory::register_view_with_components_and_view_ref(
            "m89".to_string(),
            ui_name.clone(),
            defs[0].components.clone(),
            defs[0].layouts.clone(),
            Some(view_ref),
        )
        .await;

        let declare = match binding {
            Some(expr) => format!("Window {{ persistent-layer: all; rail-visible: {expr} }}"),
            None => "Window { persistent-layer: all }".to_string(),
        };
        persistent_layer::declare_dsl_retention(&ui_name, &parse_layout(&declare));

        Fixture { view_id, ui_name, window, fields, rows }
    }

    /// 判据 A：绑定值**翻转**才回报 `true` 并落成运行期覆盖；同值重复求值必须幂等。
    ///
    /// 这是「接线点每轮回调都要跑」的成本与安全底线：若同值也算翻转，则每次点击都会换回
    /// 一遍整树重排 + 全量重绘（刚消灭的那类无谓重建，本建议不能把它请回来）。
    #[tokio::test]
    async fn rail_visible_binding_flips_only_on_value_change() {
        let fx = scene(Some("{{rows}}")).await;
        fx.set_rows("rows", 3);

        // 基线：DSL `all` ⇒ 显示；值也是真 ⇒ 没有翻转 ⇒ 不登记覆盖、不回报。
        assert!(fx.retained());
        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert_eq!(persistent_layer::runtime_visible_of(fx.window, &fx.ui_name), None);

        // 表清空 ⇒ 值翻成假 ⇒ 登记「收起」覆盖，判定即时翻转。
        fx.set_rows("rows", 0);
        assert!(WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert!(!fx.retained(), "空表应把常驻层收起（`{{rows}}` 取到 \"0\" 必须判假）");
        assert_eq!(persistent_layer::runtime_visible_of(fx.window, &fx.ui_name), Some(false));

        // 重复同值：幂等 false（不再让调用方重排第二次）。
        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);

        // 重新有数据 ⇒ 翻回显示。
        fx.set_rows("rows", 5);
        assert!(WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert!(fx.retained());
        assert_eq!(persistent_layer::runtime_visible_of(fx.window, &fx.ui_name), Some(true));

        // `sync_rail_visible_binding`（回调收尾那条接线点）：同值时整条链路零动作、不得 panic；
        // 无头环境里 `view_window_size` 拿不到真实尺寸，翻转也只登记门控（与  同口径）。
        WidgetFactory::sync_rail_visible_binding(Some(fx.window), fx.view_id).await;
        assert!(fx.retained());
        fx.set_rows("rows", 0);
        WidgetFactory::sync_rail_visible_binding(Some(fx.window), fx.view_id).await;
        assert!(!fx.retained());
    }

    /// 判据 B：`{{rows}}`（集合字段名直取）与 `{{rows > 0}}`（显式比较）**必须同判**。
    ///
    /// 两条写法分别对应  的两种自然写法；漏掉集合回退则两种都取不到值，
    /// 漏掉「数值 0 判假」则第一种在空表时判真（凭空显示一条常驻层）。
    #[tokio::test]
    async fn rail_visible_row_count_and_comparison_forms_agree() {
        let by_count = scene(Some("{{rows}}")).await;
        let by_cmp = scene(Some("{{rows > 0}}")).await;

        for (rows, want_retained) in [(0usize, false), (1, true), (12, true), (0, false)] {
            by_count.set_rows("rows", rows);
            by_cmp.set_rows("rows", rows);
            let a = WidgetFactory::apply_rail_visible_expr(Some(by_count.window), by_count.view_id).await;
            let b = WidgetFactory::apply_rail_visible_expr(Some(by_cmp.window), by_cmp.view_id).await;
            assert_eq!(
                by_count.retained(),
                want_retained,
                "`{{rows}}` 在 {rows} 行时判定不符（翻转回报 {a}）"
            );
            assert_eq!(
                by_cmp.retained(),
                want_retained,
                "`{{rows > 0}}` 在 {rows} 行时判定不符（翻转回报 {b}）"
            );
            assert_eq!(a, b, "两种写法在同一次行数变化上翻转次数必须一致");
        }

        // 标量 bool 字段同样走这一个出口（第三种常见写法）。
        let fx = scene(Some("{{has_data}}")).await;
        fx.set("has_data", "true");
        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await, "基线本为真 ⇒ 不该算翻转");
        fx.set("has_data", "false");
        assert!(WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert!(!fx.retained());
    }

    /// 判据 C：求值失败 ⇒ **冻结门控**（宁可停在上一轮显隐态，也不按空串把 rail 收掉）。
    ///
    /// 钉两条失败形态：① 引用了既非标量也不在集合名单里的字段（字段名写错）；② 表达式语法错。
    /// 这条判据与属性级冻结**不同档**：那边空串只是显示为空，这里空串等于「界面少了一条
    /// 导航」，故本出口对「纯字段缺值」也判失败（口径见 [`WidgetFactory::eval_rail_visible_expr`]）。
    #[tokio::test]
    async fn rail_visible_eval_failure_freezes_the_gate() {
        let fx = scene(Some("{{missing > 0}}")).await;

        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert!(fx.retained(), "求值失败不得改动门控");
        assert_eq!(persistent_layer::runtime_visible_of(fx.window, &fx.ui_name), None, "失败不得登记覆盖条目");

        // 换成可求值的声明 ⇒ 同一场景立刻恢复驱动能力（失败不是「本页永久禁用」）。
        persistent_layer::declare_dsl_retention(
            &fx.ui_name,
            &parse_layout("Window { persistent-layer: all; rail-visible: {{rows}} }"),
        );
        fx.set_rows("rows", 0);
        assert!(WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        assert!(!fx.retained());
    }

    /// 判据 D：**未声明** `rail-visible` 的页面完全不受影响（零回归护栏）。
    ///
    /// 本进程里别处声明过绑定 ⇒ [`persistent_layer::has_rail_binding`] 恒真、短路护栏帮不上忙，
    /// 于是这一档必须靠「查不到本页表达式 ⇒ 不动表、不回报」来钉：绝大多数应用一行都没写，
    /// 接线点每轮都要跑，绝不能因此给它们凭空登记一条显隐覆盖。
    #[tokio::test]
    async fn rail_visible_wiring_is_inert_without_declaration() {
        let fx = scene(None).await;
        assert_eq!(persistent_layer::rail_visible_expr_of(&fx.ui_name), None);

        fx.set_rows("rows", 0);
        fx.set("has_data", "false");
        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), fx.view_id).await);
        // 回调收尾那条接线点同样必须完全空转（它的返回是 `()`：无事可做时连重排都不发起）。
        WidgetFactory::sync_rail_visible_binding(Some(fx.window), fx.view_id).await;
        assert!(fx.retained(), "未声明的页面判定必须逐字停在改造前的回落链");
        assert_eq!(persistent_layer::runtime_visible_of(fx.window, &fx.ui_name), None);

        // 未注册视图：解析不到 ui_name ⇒ 如实不生效、不 panic。
        assert!(!WidgetFactory::apply_rail_visible_expr(Some(fx.window), u64::MAX).await);
    }
}
/// 走的是生产同一入口（`register_view_with_components_and_view_ref` 建视图 +
/// `sync_loaders(rebuild: true)` 落地），不是「手搓一棵树自己验自己」。
///
/// 为什么这里必然走**同步回落**：core 单测无人注入 `TaskOps` 槽 ⇒
/// `has_task_ops()` 恒 false ⇒ `sync_loaders` 走就地装载分支。这既是无头判据能跑的原因，
/// 也正是 L3 那条「拿不到后台段也必须能装载」的执行通路（后台两段式 + 回投那半程由
/// `loader.rs` 的纯逻辑单测与真机演示页共同覆盖）。
#[cfg(test)]
mod loader_criteria_tests {
    use super::*;
    use crate::component::widget::loader;
    use crate::component::widget::label::Label;
    use huiyu_gui_common::asset::register_dynamic_asset;
    use huiyu_gui_ui::tree::locate::locate_multi_window;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    /// 标量字段替身视图：`get_field` 既供 `active`/`source` 求值，也供片段内 `{{title}}` 回灌；
    /// `handle_callback` 记录每一次按名派发（L5 边沿判据的唯一观测面）。
    struct LoaderProbeView {
        fields: Arc<Mutex<HashMap<String, String>>>,
        calls: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait]
    impl CallbackHandler for LoaderProbeView {
        async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
            self.calls.lock().unwrap().push(handler_name.to_string());
        }
        // 全部认领：本模子只关心「派发了哪几个名字、各几次」，不走共享表回落那一档。
        fn handles_callback(&self, _handler_name: &str) -> bool {
            true
        }
    }

    #[async_trait]
    impl View for LoaderProbeView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "LoaderProbeView"
        }
        fn get_field(&self, name: &str) -> Option<String> {
            self.fields.lock().unwrap().get(name).cloned()
        }
    }

    /// 装载账目的全部可观测面：判据 2「反复装卸不增长」就是逐字段比这张表。
    #[derive(Debug, PartialEq, Eq)]
    struct Ledger {
        /// 组件注册表件数（片段件数最直接的外显）。
        widgets: usize,
        /// `{{}}` 属性绑定条数（三表之一）。
        attr: usize,
        /// 布局类绑定条数：`build_widgets_for_view_sync` **不清**这张表，
        /// 卸载时必须显式摘死 id ⇒ 本字段就是那条 retain 的观测面。
        layout: usize,
        settled: usize,
        pending: usize,
        /// 树里 Loader 节点总数（含片段内嵌的）⇒ 循环/深度防护的观测面。
        loaders: usize,
        /// 已挂上内容的 Loader 数。
        mounted: usize,
    }

    impl Ledger {
        /// 内容侧投影（去掉 `settled` 这一条**结论**账）。
        ///
        /// 判据 5 要求失败必须留下一条 `Failed` 结论，所以「失败不留账」只能拿内容侧比——
        /// 整表比会把设计要的那条失败账当成回归。
        fn content(&self) -> (usize, usize, usize, usize, usize) {
            (self.widgets, self.attr, self.layout, self.mounted, self.pending)
        }
    }

    /// 独占场景号：片段资源路径与视图 ui_name 都带它 ⇒ 逐用例互不撞解析缓存。
    struct Stage {
        seq: ViewId,
    }

    impl Stage {
        fn path(&self, tag: &str) -> String {
            format!("ui/__test_m27_{}_{}.ui", self.seq, tag)
        }

        /// 登记一份片段资源并回其路径。
        fn put(&self, tag: &str, dsl: &str) -> String {
            let path = self.path(tag);
            register_dynamic_asset(&path, dsl.as_bytes().to_vec());
            path
        }

        /// [`Self::put`] 的「路径先定、内容后填」版：自引用片段要用它把自身路径写进自己体内。
        fn put_at(&self, path: &str, dsl: &str) -> String {
            register_dynamic_asset(path, dsl.as_bytes().to_vec());
            path.to_string()
        }

        /// 按 DSL 建一个已注册、已建件、已回灌绑定的真实视图（四端建窗的同一入口）。
        async fn page(&self, dsl: &str) -> Fixture {
            let ui_name = format!("ui/__test_m27_page_{}.ui", self.seq);
            let defs = locate_multi_window(&parse_layout(dsl)).windows;
            assert_eq!(defs.len(), 1, "单 `Window` 根应产出一条窗口定义");
            let fields: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
            let calls: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let view_ref: ViewRef = Arc::new(AsyncMutex::new(
                Box::new(LoaderProbeView { fields: fields.clone(), calls: calls.clone() }) as Box<dyn View>,
            ));
            let view_id = WidgetFactory::register_view_with_components_and_view_ref(
                "m27_loader_probe".to_string(),
                ui_name,
                defs[0].components.clone(),
                defs[0].layouts.clone(),
                Some(view_ref),
            )
            .await;
            Fixture { view_id, fields, calls }
        }
    }

    fn stage() -> Stage {
        Stage { seq: next_test_view_id() }
    }

    /// 把片段路径填进 DSL 模板的 `@@` 占位（避开 `format!` 里 `{` 要成对写的可读性灾难）。
    fn fill(dsl: &str, path: &str) -> String {
        dsl.replace("@@", path)
    }

    struct Fixture {
        view_id: ViewId,
        fields: Arc<Mutex<HashMap<String, String>>>,
        calls: Arc<Mutex<Vec<String>>>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            VIEW_REGISTRY.write().unwrap().unregister(self.view_id);
        }
    }

    impl Fixture {
        fn set(&self, name: &str, value: &str) {
            self.fields.lock().unwrap().insert(name.to_string(), value.to_string());
        }

        /// 走生产接线点（回调收尾那一条）。
        async fn sync(&self) {
            WidgetFactory::sync_loaders(self.view_id, true).await;
        }

        fn ledger(&self) -> Ledger {
            let widgets = WidgetFactory::get_widget_registry_sync(self.view_id)
                .map(|r| r.lock().unwrap().len())
                .unwrap_or(usize::MAX);
            let registry = VIEW_REGISTRY.read().unwrap();
            let vi = registry.get(self.view_id).expect("测试视图必须仍在注册表里");
            let (loaders, mounted) = loader_stats(&vi.components);
            Ledger {
                widgets,
                attr: vi.attr_bindings.values().map(|v| v.len()).sum(),
                layout: vi.layout_bindings.values().map(|v| v.len()).sum(),
                settled: vi.loader_settled.len(),
                pending: vi.loader_pending.len(),
                loaders,
                mounted,
            }
        }

        /// 树里全部 Loader 节点的组件 id（按出现顺序）。
        fn loader_ids(&self) -> Vec<u64> {
            let registry = VIEW_REGISTRY.read().unwrap();
            let vi = registry.get(self.view_id).expect("测试视图必须仍在注册表里");
            let mut out = Vec::new();
            collect_loader_ids(&vi.components, &mut out);
            out
        }

        /// 已挂内容（各 Loader children 子树）里指定 tag 的组件 id。
        fn mounted_ids(&self, tag: &str) -> Vec<u64> {
            let registry = VIEW_REGISTRY.read().unwrap();
            let vi = registry.get(self.view_id).expect("测试视图必须仍在注册表里");
            let mut out = Vec::new();
            collect_mounted(&vi.components, tag, &mut out);
            out
        }

        fn has_widget(&self, id: u64) -> bool {
            WidgetFactory::get_widget_registry_sync(self.view_id)
                .map(|r| r.lock().unwrap().contains(id))
                .unwrap_or(false)
        }

        fn settled_of(&self, id: u64) -> Option<loader::LoaderSettled> {
            VIEW_REGISTRY
                .read()
                .unwrap()
                .get(self.view_id)
                .and_then(|vi| vi.loader_settled.get(&id).cloned())
        }

        /// 某件的布局盒（宽, 高），未装载时的占位判据就比这一条。
        fn box_of(&self, id: u64) -> Option<(f32, f32)> {
            let registry = VIEW_REGISTRY.read().unwrap();
            let vi = registry.get(self.view_id)?;
            find_layout(&vi.layout_results, id).map(|l| (l.width, l.height))
        }

        /// 某件在当前**控件实例**上的 Label 文本（读件而不读 DSL 树，才叫真回灌）。
        fn label_text(&self, id: u64) -> Option<String> {
            let reg = WidgetFactory::get_widget_registry_sync(self.view_id)?;
            let ptr = reg.lock().unwrap().get(id)?;
            let w = ptr.lock().unwrap();
            w.as_any().downcast_ref::<Label>().map(|l| l.text.clone())
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    /// `(树里 Loader 总数, 已挂内容的 Loader 数)`。
    fn loader_stats(nodes: &[Component]) -> (usize, usize) {
        let mut total = 0usize;
        let mut mounted = 0usize;
        for n in nodes {
            if loader::is_loader(n) {
                total += 1;
                if !n.children.is_empty() {
                    mounted += 1;
                }
            }
            let (t, m) = loader_stats(&n.children);
            total += t;
            mounted += m;
        }
        (total, mounted)
    }

    fn collect_loader_ids(nodes: &[Component], out: &mut Vec<u64>) {
        for n in nodes {
            if loader::is_loader(n) {
                out.push(n.id);
            }
            collect_loader_ids(&n.children, out);
        }
    }

    /// 只下钻各 Loader 的**已挂内容**（不含宿主自身的节点），按 tag 取 id。
    fn collect_mounted(nodes: &[Component], tag: &str, out: &mut Vec<u64>) {
        for n in nodes {
            if loader::is_loader(n) {
                collect_tagged(&n.children, tag, out);
            }
            collect_mounted(&n.children, tag, out);
        }
    }

    fn collect_tagged(nodes: &[Component], tag: &str, out: &mut Vec<u64>) {
        for n in nodes {
            if n.tag == tag {
                out.push(n.id);
            }
            collect_tagged(&n.children, tag, out);
        }
    }

    fn find_layout(results: &[LayoutResult], id: u64) -> Option<&LayoutResult> {
        for l in results {
            if l.id == id {
                return Some(l);
            }
            if let Some(found) = find_layout(&l.children, id) {
                return Some(found);
            }
        }
        None
    }

    /// 判据 1 + L4：`active` 为假 ⇒ 片段一件不建、一条账不留，而 Loader 自身仍按**声明尺寸**占位。
    ///
    /// 占位这一条必须钉在盒子上而不是日志上：装载前那块是「等它加载」的空位，不是「凭空少一块」，
    /// 口径同 `locate::calculate_content_size_with_context` 里给 `Loader` 认账的那一支
    /// （未装载 children 为空 ⇒ 内容尺寸兜底 50，但**声明宽高优先**）。
    #[tokio::test]
    async fn criterion1_inactive_loader_builds_nothing_but_keeps_its_box() {
        let st = stage();
        let header = st.put("header", r#"VLayout { Label { text: "片段标题" } }"#);
        let dsl = fill(
            "Window { width: 400; height: 300; VLayout { Loader { source: \"@@\"; active: false; width: 200px; height: 90px } Label { text: \"宿主\" } } }",
            &header,
        );
        let fx = st.page(&dsl).await;
        let base = fx.ledger();
        assert_eq!(base.loaders, 1, "DSL 里应恰好一条 Loader");
        assert_eq!(base.mounted, 0, "接线点没跑之前不该有内容");

        fx.sync().await;
        let after = fx.ledger();
        assert_eq!(after.mounted, 0, "active: false ⇒ 一条内容都不该挂上");
        assert_eq!(after.widgets, base.widgets, "未装载不得给片段建件");
        assert_eq!(after.attr, base.attr, "未装载不该多出一条属性绑定");
        assert_eq!(after.settled, 0, "没挂过就不该留装载结论");
        assert_eq!(after.pending, 0, "同步回落路径不该留在途账");
        assert!(fx.mounted_ids("Label").is_empty(), "片段 Label 不该进树");

        let loader_id = fx.loader_ids()[0];
        assert!(fx.has_widget(loader_id), "Loader 自身必须建件（它是占位盒）");
        let (w, h) = fx.box_of(loader_id).expect("Loader 应有布局盒");
        assert!(h > 80.0, "未装载必须按声明 90px 占位，不得塌成内容兜底高（实测 {w}x{h}）");
    }

    /// 判据 3（+ L1、L3 回落）：`active` 翻真 ⇒ 片段建件、片段内的 `{{}}` 绑定照常生效。
    ///
    /// 「装载进去的东西必须是活界面」是 Loader 与 `Include` 的分界线所在：片段走同一条
    /// `parse_layout_cached`，故 themes / 自定义组件 / 属性绑定登记全部同源，装载后的件与
    /// 手写在宿主里的件毫无二致。这一条就是那条「毫无二致」的断言。
    #[tokio::test]
    async fn criterion3_activation_mounts_fragment_and_its_bindings_take_effect() {
        let st = stage();
        let header = st.put("header", r#"VLayout { Label { text: {{title}} } }"#);
        let dsl = fill(
            "Window { width: 400; height: 300; VLayout { Loader { source: \"@@\"; active: {{show}} } Label { text: \"宿主\" } } }",
            &header,
        );
        let fx = st.page(&dsl).await;
        fx.set("show", "false");
        fx.sync().await;
        assert_eq!(fx.ledger().mounted, 0, "模型说假 ⇒ 不该挂");

        fx.set("show", "true");
        fx.set("title", "装载了");
        fx.sync().await;
        let labels = fx.mounted_ids("Label");
        assert_eq!(labels.len(), 1, "片段里的 Label 应已挂进 Loader 子树");
        let label_id = labels[0];
        assert!(fx.has_widget(label_id), "片段 Label 必须真的建件");
        // 绑定登记表里必须有它：`build_widgets_for_view_sync` 会清表重建，故装载即入表。
        let bound = VIEW_REGISTRY
            .read()
            .unwrap()
            .get(fx.view_id)
            .map(|vi| vi.attr_bindings.contains_key(&label_id))
            .unwrap_or(false);
        assert!(bound, "片段 Label 的 `text: {{title}}` 应登记为属性绑定");

        // 走生产回灌出口把模型值下发到件上，再读**实例**（读 DSL 树等于什么都没验）。
        WidgetFactory::apply_attr_bindings(fx.view_id).await;
        assert_eq!(fx.label_text(label_id).as_deref(), Some("装载了"), "装载后绑定必须生效");

        // 换模型值 ⇒ 已挂件跟着变（证明它是活件，不是一次性快照）。
        fx.set("title", "第二版");
        WidgetFactory::apply_attr_bindings(fx.view_id).await;
        assert_eq!(fx.label_text(label_id).as_deref(), Some("第二版"));
    }

    /// 判据 2 + 判据 3（id 复用）：激活/停用各 1000 轮，账目逐字段回到基线，且反复挂回保留原 id。
    ///
    /// 比 `Ledger` 的每一个字段而不是只比件数：`layout_bindings` 是
    /// [`Self::build_widgets_for_view_sync`] **不清**的那张表 ⇒ 只有卸载侧显式 `retain` 死 id
    /// 才不会增长（三表同步摘除的落点就在 [`WidgetFactory::apply_loader_changes`] 尾部）。
    /// id 复用则反过来钉「不该换发」：卸载后宿主里已无这批 id，再挂同一份片段应拿回**同一批**，
    /// 否则按 id 登记的事件回调、聚焦、增量脏件会整批错位。
    #[tokio::test]
    async fn criterion2_a_thousand_toggle_cycles_leave_no_residue() {
        let st = stage();
        let header = st.put("header", r#"VLayout { Label { text: {{title}} } Button { text: "按" } }"#);
        let dsl = fill(
            "Window { width: 400; height: 300; VLayout { Loader { source: \"@@\"; active: {{show}} } Label { text: \"宿主\" } } }",
            &header,
        );
        let fx = st.page(&dsl).await;
        fx.set("title", "初值");
        let base = fx.ledger();
        assert_eq!(base.loaders, 1);

        let mut first_ids: Option<Vec<u64>> = None;
        for round in 0..1000u32 {
            fx.set("show", "true");
            fx.sync().await;
            let on = fx.ledger();
            assert_eq!(on.mounted, 1, "第 {round} 轮应挂上内容");
            assert_eq!(on.settled, 1, "挂上了就该有一条装载结论");
            assert_eq!(on.pending, 0, "同步回落路径不留中间态");
            let ids = fx.mounted_ids("Label");
            match &first_ids {
                None => first_ids = Some(ids.clone()),
                Some(want) => assert_eq!(&ids, want, "第 {round} 轮重挂未复用同一批 id（换发条件写错）"),
            }

            fx.set("show", "false");
            fx.sync().await;
            let off = fx.ledger();
            assert_eq!(off, base, "第 {round} 轮卸载后账目没回到基线 ⇒ 反向销毁留了残账");
            assert!(fx.mounted_ids("Label").is_empty(), "卸载后子树必须清空");
        }
    }

    /// 判据 2（**登记点覆盖面**）：Loader 嵌在「子件由宿主内部持有」的宿主里时，
    /// 装载、绑定登记与卸载摘账必须与顶层宿主完全同源。
    ///
    /// 为什么要单独钉：`build_widgets_recursive` 对 ScrollView / Dialog·Drawer·FloatLayout /
    /// Badge 这几类宿主**不走主递归**（内层子件不进主注册表，只经 `register_*_inner_bindings`
    /// 登记绑定与回调）。而 Loader 的两侧都与宿主无关——树遍历是 `walk_loaders` 无条件下探，
    /// 摘账是 `collect_subtree_ids` 整子树收集。哪天再给宿主加一条「不下探」的新分岔，
    /// Loader 就会在宿主里静默变成「装不上也卸不掉」的死区域，而顶层那几条判据照样全绿。
    /// 示例页的演示内容整块塞在 ScrollView 里，真机最常见的 Loader 位置恰恰就是内嵌宿主。
    ///
    /// 断言面刻意只用 `mounted` + `attr_bindings`：这三种宿主的内层子件**不在主注册表里**
    /// （件由宿主内部自持，写侧要经 `set_inner_attr_penetrating` 穿透、读侧没有穿透出口），
    /// 在这里用 `has_widget` / `label_text` 取不到东西，等于什么都没验。
    #[tokio::test]
    async fn criterion2_loader_inside_embedded_hosts_mounts_and_unmounts_cleanly() {
        let st = stage();
        let frag = st.put("inner", r#"VLayout { Label { text: {{title}} } }"#);
        // (宿主名, 宿主写法)：三种宿主各建一页，Loader 放进宿主内容里、active 绑 {{show}}
        let hosts: [(&str, &str); 3] = [
            ("ScrollView", "ScrollView { Loader { source: \"@@\"; active: {{show}} } }"),
            ("Dialog", "Dialog { title: \"内嵌\"; Loader { source: \"@@\"; active: {{show}} } }"),
            ("Badge", "Badge { text: \"9\"; Loader { source: \"@@\"; active: {{show}} } }"),
        ];

        for (tag, inner) in hosts {
            let dsl = fill(
                &format!("Window {{ width: 400; height: 300; {inner} Label {{ text: \"宿主\" }} }}"),
                &frag,
            );
            let fx = st.page(&dsl).await;
            fx.set("title", "内嵌装载");
            let base = fx.ledger();
            assert_eq!(base.loaders, 1, "{tag} 内部那条 Loader 应已被树遍历计入（宿主无关）");

            fx.set("show", "false");
            fx.sync().await;
            assert_eq!(fx.ledger().mounted, 0, "{tag} 内未激活不该挂内容");

            fx.set("show", "true");
            fx.sync().await;
            let on = fx.ledger();
            assert_eq!(on.mounted, 1, "{tag} 内的 Loader 必须能挂上（改树写回了宿主子件）");
            let labels = fx.mounted_ids("Label");
            assert_eq!(labels.len(), 1, "{tag} 内片段应挂出一份 Label");
            let label_id = labels[0];
            let bound = VIEW_REGISTRY
                .read()
                .unwrap()
                .get(fx.view_id)
                .map(|vi| vi.attr_bindings.contains_key(&label_id))
                .unwrap_or(false);
            assert!(bound, "{tag} 内片段 Label 的 `text: {{title}}` 必须登记为属性绑定 ⇒ 宿主内层的绑定登记器要下探到 Loader 子树");

            fx.set("show", "false");
            fx.sync().await;
            let off = fx.ledger();
            assert_eq!(off, base, "{tag} 内卸载后账目没回到基线 ⇒ 宿主内层的反向销毁留了残账");
            assert!(fx.mounted_ids("Label").is_empty(), "{tag} 内卸载后子树必须清空");
        }
    }

    /// 判据 5：缺文件只落一条失败账、不 panic、不重复读盘；换源才会再试。
    ///
    /// 「同一个坏源不再重试」必须靠**反证**才验得出：失败之后把那份资源补上，若此时仍不挂，
    /// 说明账上真的记住了 `Failed(source)`（而不是每轮回调都在读盘）。随后换一个新源 ⇒ 立刻挂上。
    #[tokio::test]
    async fn criterion5_missing_fragment_fails_once_and_recovers_on_source_change() {
        let st = stage();
        let missing = st.path("missing");
        assert!(!std::path::Path::new(&missing).exists(), "本用例的前提就是这份片段起初不存在");
        let dsl = "Window { width: 400; height: 300; VLayout { Loader { source: {{path}}; active: true } } }";
        let fx = st.page(dsl).await;
        let loader_id = fx.loader_ids()[0];
        let base = fx.ledger();

        fx.set("path", &missing);
        fx.sync().await;
        let failed = fx.ledger();
        assert_eq!(failed.content(), base.content(), "装载失败不该留下任何内容侧的账");
        assert_eq!(failed.settled, 1, "失败要落账 ⇒ 结论侧应当多出一条");
        assert_eq!(
            fx.settled_of(loader_id),
            Some(loader::LoaderSettled::Failed(missing.clone())),
            "失败必须落一条明确的失败账"
        );

        // 补上资源、再跑一轮：同源已被记住 ⇒ 仍然不挂（判据「不重复读盘」）。
        // 这一条只有反证才验得出来：若失败只当「本轮没结果」而不落账，这里就会静默挂上。
        st.put_at(&missing, r#"VLayout { Label { text: "补上的" } }"#);
        fx.sync().await;
        assert_eq!(fx.ledger().content(), base.content(), "同一个坏源不该在下一轮被重新装载");
        assert_eq!(
            fx.settled_of(loader_id),
            Some(loader::LoaderSettled::Failed(missing.clone())),
            "补上资源后仍停在失败结论 ⇒ 才说明真没重读盘"
        );

        // 换一个**新**源 ⇒ 立刻挂上（失败不是「本页永久禁用」）。
        let good = st.put("good", r#"VLayout { Label { text: "换源后" } }"#);
        fx.set("path", &good);
        fx.sync().await;
        let mounted = fx.ledger();
        assert_eq!(mounted.mounted, 1, "换源后必须重新尝试装载");
        assert_eq!(mounted.widgets, base.widgets + 2, "片段根 VLayout + Label 都应建件");
        assert_eq!(fx.settled_of(loader_id), Some(loader::LoaderSettled::Mounted(good)));

        // `source` 求值为空串 ⇒ 保持现状、不 panic、不撤已挂内容（空串是「没配置」，不是「装载失败」）。
        fx.set("path", "");
        fx.sync().await;
        assert_eq!(fx.ledger(), mounted, "空 source 只该跳过，已挂内容不受影响");
    }

    /// L5：`on-loaded` / `on-unloaded` 只在**边沿**派发，且不新造事件类型。
    ///
    /// 钉四条：① 未激活不派；② 挂上派 `on-loaded` 一次；③ 同值幂等重跑不重派；
    /// ④ **换源只派 `on-loaded`、不派 `on-unloaded`** —— 这两个回调描述的是「这块界面
    /// 出现/消失了」，换源期间界面一直都在，硬派一对会让业务误以为整块被撤过（口径写进文档）。
    #[tokio::test]
    async fn criterion_l5_callbacks_fire_on_edges_only() {
        let st = stage();
        let a = st.put("a", r#"VLayout { Label { text: "A" } }"#);
        let b = st.put("b", r#"VLayout { Label { text: "B" } }"#);
        let dsl = "Window { width: 400; height: 300; VLayout { Loader { source: {{path}}; active: {{show}}; on-loaded: \"on_hdr_in\"; on-unloaded: \"on_hdr_out\" } } }";
        let fx = st.page(dsl).await;

        fx.set("show", "false");
        fx.set("path", &a);
        fx.sync().await;
        assert!(fx.calls().is_empty(), "未激活不该派任何回调");

        fx.set("show", "true");
        fx.sync().await;
        assert_eq!(fx.calls(), vec!["on_hdr_in".to_string()], "挂上应派一次 on-loaded");

        // 幂等重跑：同一份已挂 ⇒ 零边沿 ⇒ 零派发（接线点每轮回调都跑，这里重派就是刷屏）。
        fx.sync().await;
        fx.sync().await;
        assert_eq!(fx.calls(), vec!["on_hdr_in".to_string()], "同值重跑不得重复派发");

        // 卸载 ⇒ 只派 on-unloaded。
        fx.set("show", "false");
        fx.sync().await;
        assert_eq!(
            fx.calls(),
            vec!["on_hdr_in".to_string(), "on_hdr_out".to_string()],
            "卸载应派一次 on-unloaded"
        );

        // 换源（保持激活，只把 path 从 A 换成 B）⇒ 只派 on-loaded。
        fx.set("show", "true");
        fx.set("path", &a);
        fx.sync().await;
        fx.set("path", &b);
        fx.sync().await;
        assert_eq!(
            fx.calls(),
            vec![
                "on_hdr_in".to_string(),
                "on_hdr_out".to_string(),
                "on_hdr_in".to_string(),
                "on_hdr_in".to_string()
            ],
            "换源应只派 on-loaded，不得虚构一次卸载边沿"
        );
    }

    /// 判据 3（撞号换发）：同一片段挂两处 ⇒ 两处都建件且 id 互不重叠。
    ///
    /// `parse_layout_cached` 对同一份片段回**同一批 id**（这是上面「重挂保号」的依据），
    /// 于是两处同时挂就必然撞号。撞号必须换发，否则两份内容会共用同一批 id：
    /// 事件回调只会打到其中一份，另一份按下去毫无反应。
    #[tokio::test]
    async fn criterion3_same_fragment_in_two_loaders_gets_disjoint_ids() {
        let st = stage();
        let shared = st.put("shared", r#"VLayout { Label { text: {{title}} } }"#);
        let dsl = format!(
            "Window {{ width: 400; height: 300; VLayout {{ Loader {{ source: \"{}\" }} Loader {{ source: \"{}\" }} }} }}",
            shared, shared
        );
        let fx = st.page(&dsl).await;
        fx.set("title", "两份");
        fx.sync().await;

        let mut ids = fx.mounted_ids("Label");
        assert_eq!(ids.len(), 2, "两条 Loader 各应挂出一份 Label");
        for id in &ids {
            assert!(fx.has_widget(*id), "两份内容都必须建件");
        }
        let before = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), before, "两份内容共用了同一批 id ⇒ 撞号换发没生效");

        // 两份都是活件：回灌后文本都要等于模型值。
        WidgetFactory::apply_attr_bindings(fx.view_id).await;
        for id in &ids {
            assert_eq!(fx.label_text(*id).as_deref(), Some("两份"), "id={id} 那份没收到绑定回灌");
        }
    }

    /// 边界护栏：片段里的 Loader 指回自己那份 ⇒ 判为自引用、拒挂，反复重跑也不增长。
    ///
    /// 这条不验就会变成整进程无日志死循环（读一段自己嵌套自己的 DSL），所以必须有一条
    /// 无头断言钉住「祖先装载链命中即拒挂」而不是只靠 `MAX_LOADER_DEPTH` 兜底。
    #[tokio::test]
    async fn self_referencing_fragment_chain_is_stopped() {
        let st = stage();
        let self_path = st.path("selfref");
        let inner = fill(r#"VLayout { Label { text: "自引用" } Loader { source: "@@" } }"#, &self_path);
        st.put_at(&self_path, &inner);
        let dsl = fill(
            "Window { width: 400; height: 300; VLayout { Loader { source: \"@@\" } } }",
            &self_path,
        );
        let fx = st.page(&dsl).await;
        let outer = fx.loader_ids()[0];

        fx.sync().await;
        let first = fx.ledger();
        assert_eq!(first.mounted, 1, "外层 Loader 应挂上片段");
        assert_eq!(first.loaders, 2, "片段里那条 Loader 应已进树");

        for round in 0..5u32 {
            fx.sync().await;
            assert_eq!(fx.ledger(), first, "第 {round} 轮重跑改变了账目 ⇒ 循环防护失效");
        }
        // 内层那条永远不该有装载结论（祖先链里已经有这一份了）。
        let inner_id = *fx.loader_ids().iter().find(|id| **id != outer).expect("片段里应有一条内层 Loader");
        assert_eq!(fx.settled_of(inner_id), None, "自引用的内层 Loader 不得被挂载");
    }
}
/// 复现（2026-11-27 病例管理报障）：Select 选了「呼吸科」后点「查询」，模型里的筛选值还在
/// （数据正确），但下拉的**回显**跳回首项「全部科室」。本测试用最小视图复刻同一交互序列：
/// ① Select @change（选中 index=1）→ ② Button @click（on_query）→ 泵收尾三段全跑，
/// 每一步后断言 `selected_index` 仍指向已选项。
#[cfg(test)]
mod select_keep_selection_repro_tests {
    use super::*;
    use crate::component::widget::select::{Select, SelectOption};

    struct QueryView {
        dept: String,
        calls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    }

    impl View for QueryView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__test_select_repro" }
        fn get_select_options(&self, field_name: &str) -> Option<Vec<SelectOption>> {
            if field_name == "dept_options" {
                Some(vec![
                    SelectOption::new("全部科室", "全部科室"),
                    SelectOption::new("呼吸科", "呼吸科"),
                    SelectOption::new("心内科", "心内科"),
                ])
            } else {
                None
            }
        }
        fn get_field(&self, name: &str) -> Option<String> {
            match name {
                "dept" => Some(self.dept.clone()),
                _ => None,
            }
        }
    }

    #[async_trait::async_trait]
    impl CallbackHandler for QueryView {
        async fn handle_callback(&mut self, handler_name: &str, event: &Event) {
            match handler_name {
                "on_dept_change" => self.dept = event.text(),
                "on_query" => {}
                _ => {}
            }
            self.calls.lock().unwrap().push(handler_name.to_string());
        }
    }

    fn lay(id: u64, name: &str) -> LayoutResult {
        LayoutResult { id, name: name.to_string(), x: 0.0, y: 0.0, width: 400.0, height: 120.0, children: Vec::new() }
    }

    /// 建件 + 登记，返回 (view_id, select_id, button_id, calls)。
    async fn setup() -> (ViewId, u64, u64, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let mut sel = Component::new("Select".to_string());
        sel.id = 101;
        sel.attributes.insert("id".to_string(), AttrValue::String("dept_select".to_string()));
        sel.attributes.insert("width".to_string(), AttrValue::String("140px".to_string()));
        sel.attributes.insert("height".to_string(), AttrValue::String("32px".to_string()));
        sel.attributes.insert("placeholder".to_string(), AttrValue::String("全部科室".to_string()));
        sel.attributes.insert("options".to_string(), AttrValue::Interpolation("dept_options".to_string()));
        sel.attributes.insert("@change".to_string(), AttrValue::String("on_dept_change".to_string()));

        let mut btn = Component::new("Button".to_string());
        btn.id = 102;
        btn.attributes.insert("id".to_string(), AttrValue::String("query_btn".to_string()));
        btn.attributes.insert("text".to_string(), AttrValue::String("查询".to_string()));
        btn.attributes.insert("@click".to_string(), AttrValue::String("on_query".to_string()));

        let mut root = Component::new("VLayout".to_string());
        root.id = 100;
        root.children.push(sel);
        root.children.push(btn);

        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        // 子件布局必须逐位对齐 components（主递归按 zip 配对），否则 Select/Button 不会建件。
        let layouts = vec![LayoutResult {
            id: 100, name: "VLayout".to_string(), x: 0.0, y: 0.0, width: 400.0, height: 120.0,
            children: vec![lay(101, "Select"), lay(102, "Button")],
        }];
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &[root.clone()], layout_results: &layouts, registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(
            Box::new(QueryView { dept: String::new(), calls: calls.clone() }) as Box<dyn View>
        ));
        let view_id = next_test_view_id();
        let info = ViewInfo::new(
            view_id,
            "QueryView".to_string(),
            "ui/__test_select_repro".to_string(),
            vec![root],
            layouts,
            Arc::new(std::sync::Mutex::new(registry)),
        )
        .with_view_data(Some(view_ref), handlers, fields, options, attr);
        VIEW_REGISTRY.write().unwrap().register(info);

        // 建件链以 component.id 作 widget id（与 callback_route_child_tests 的按子件 id 派发同口径）。
        (view_id, 101, 102, calls)
    }

    fn selected_index(view_id: ViewId, widget_id: u64) -> usize {
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        let reg = reg.lock().unwrap();
        let ptr = reg.get_any(widget_id).map(|(p, _)| p).expect("widget 应在");
        let w = ptr.lock().unwrap();
        w.as_any().downcast_ref::<Select>().expect("应为 Select").selected_index
    }

    fn set_options_and_select(view_id: ViewId, widget_id: u64, index: usize) {
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        let mut reg = reg.lock().unwrap();
        // 与真机同序：options 先经 sync_view_data 灌入（set_options），再由用户点选。
        let opts = vec![
            SelectOption::new("全部科室", "全部科室"),
            SelectOption::new("呼吸科", "呼吸科"),
            SelectOption::new("心内科", "心内科"),
        ];
        reg.set_select_options(widget_id, opts);
        let ptr = reg.get_any(widget_id).map(|(p, _)| p).expect("widget 应在");
        let mut w = ptr.lock().unwrap();
        w.as_any_mut().downcast_mut::<Select>().expect("应为 Select").select_by_index(index);
    }

    /// advice §17：`options: {{methods}}` 在视图数据回灌时自动从 `View::get_select_options`
    /// 同步到 Select，业务层无需手工 `set_select_options`、更无需把动态数组改成内联静态 Option。
    #[tokio::test]
    async fn select_options_binding_syncs_from_view_data() {
        let (view_id, sel_id, _btn_id, _calls) = setup().await;
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        let opt_len = |reg: &std::sync::Mutex<WidgetRegistry>, id: u64| {
            let reg = reg.lock().unwrap();
            let ptr = reg.get_any(id).map(|(p, _)| p).expect("widget 应在");
            let w = ptr.lock().unwrap();
            w.as_any().downcast_ref::<Select>().expect("应为 Select").options.len()
        };
        assert_eq!(opt_len(&reg, sel_id), 0, "初始未灌数据");
        drop(reg);
        WidgetFactory::sync_view_data(view_id).await;
        let reg = WidgetFactory::get_widget_registry_sync(view_id).unwrap();
        assert_eq!(opt_len(&reg, sel_id), 3, "回灌后应自动具备 ViewModel 提供的 3 个动态选项");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// ① 选中「呼吸科」→ @change 派发收尾后选中态应保持；
    /// ② 点「查询」→ on_query 派发收尾后选中态**仍应**保持（报障：此处回显跳回首项）。
    #[tokio::test]
    async fn select_keeps_selection_through_query_click() {
        let (view_id, sel_id, btn_id, calls) = setup().await;
        set_options_and_select(view_id, sel_id, 1);
        assert_eq!(selected_index(view_id, sel_id), 1, "预置：已选中「呼吸科」");

        let change = Event::new(EventType::Change, sel_id).with_value("呼吸科");
        let outcome = WidgetFactory::dispatch_event_status(view_id, change).await;
        assert!(!matches!(outcome, super::DispatchOutcome::Miss), "@change 应被路由");
        assert_eq!(selected_index(view_id, sel_id), 1, "@change 收尾后选中态不得回跳首项");

        let click = Event::new(EventType::Click, btn_id);
        let outcome = WidgetFactory::dispatch_event_status(view_id, click).await;
        assert!(!matches!(outcome, super::DispatchOutcome::Miss), "@click 应被路由");
        assert_eq!(selected_index(view_id, sel_id), 1, "「查询」收尾后选中态不得回跳首项");

        let got = calls.lock().unwrap().clone();
        assert_eq!(got, vec!["on_dept_change".to_string(), "on_query".to_string()]);
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 整树重建（resize/热重载同一出口）：单选 Select 的选中索引应原样恢复。
    ///
    /// 重建把恢复顺序写成「先恢复 selected_index、后回灌 options」，而新实例此刻 options 为空
    /// （`options: {{…}}` 绑定要等回灌步才进来），`set_select_selected_index` 的越界守卫
    /// `index < options.len()` 恒 false ⇒ 恢复静默失败；随后 options 回灌，索引归 0。
    #[tokio::test]
    async fn tree_rebuild_restores_single_select_selection() {
        let (view_id, _sel_id, _btn_id, _calls) = setup().await;
        set_options_and_select(view_id, 101, 1);
        assert_eq!(selected_index(view_id, 101), 1, "预置：已选中「呼吸科」");

        // 整树重建（与 resize/热重载同一出口：复用 ViewInfo 里的树与布局）
        let (components, layouts) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let vi = registry.get(view_id).expect("视图应已登记");
            (vi.components.clone(), vi.layout_results.clone())
        };
        WidgetFactory::build_widgets_for_view_sync(view_id, &components, &layouts);

        assert_eq!(
            selected_index(view_id, 101),
            1,
            "整树重建后单选 Select 的选中项必须原样恢复（报障：回显跳回「全部科室」）"
        );
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }
}
/// GridView 真实件档的**端到端**判据 + 与 Repeater 的同源 A/B。
///
/// 与 `grid_view.rs` 里那批单测的分工：那边钉的是「判据算式」（可视区间、跨行才重烘、标记
/// 往返），这里钉的是「一次滚动 / 换数据**实际**改变了什么」——件数是否被视口封顶、滑出的旧件
/// 是否真的从注册表摘走、模板里的 Button 是否活成了真件。前一组全绿而这一组红，就是「算式对、
/// 落地错」。
///
/// A/B 两侧走的是生产代码本尊：`expand_repeater_content` 与 `expand_grid_content` 同层、同以
/// `build_widgets_for_view_sync` 收尾，页面骨架与卡片模板逐字相同，只有「全量烘 / 只烘可视窗」
/// 一处差异 ⇒ 读数差就是虚拟化的净收益。⚠ 这**不是**在跑应用读数：不含视图锁竞争、`sync_view_data`
/// 回灌与渲染，不得与 advice.md 里 run5 的毫秒数直接相减。
#[cfg(test)]
mod grid_delegate_e2e_tests {
    use super::*;
    use crate::component::widget::grid_view::GridView;
    use crate::component::widget::list::{FieldGettable, ListItemData};
    use huiyu_gui_ui::tree::tokenizer::cell_marker_of;
    use std::sync::Arc;
    use std::time::Instant;

    /// 词卡模型：字段集与 `student-client/src/view/row.rs` 的 WordCard 对齐（含派生的 `text_h`）。
    /// `seed` 只用于让每轮的烘值签名都不同——否则快路径会直接跳过，测的就成了「无事可做」。
    #[derive(Clone)]
    struct Word {
        title: String,
        sub: String,
        text: String,
        badge: String,
        button: String,
    }
    impl FieldGettable for Word {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            use huiyu_gui_common::Value::String as S;
            Some(match name {
                "title" => S(self.title.clone()),
                "sub" => S(self.sub.clone()),
                "text" => S(self.text.clone()),
                "badge" => S(self.badge.clone()),
                "button" => S(self.button.clone()),
                // 卡片正文的显式高：真机由 Rust 侧按字数算，这里取定值（本测试不比行数）
                "text_h" => S("20px".to_string()),
                _ => return None,
            })
        }
    }

    fn words(n: usize, seed: usize) -> Vec<Arc<dyn ListItemData>> {
        (0..n)
            .map(|i| {
                Arc::new(Word {
                    title: format!("词{i}_{seed}"),
                    sub: format!("wi_{i}"),
                    text: format!("第 {i} 条释义，长度足够撑满一行以贴近真机"),
                    badge: "写景".to_string(),
                    button: "收藏".to_string(),
                }) as Arc<dyn ListItemData>
            })
            .collect()
    }

    /// 卡片外壳：模板根是 `VLayout`，内含 HLayout / Label×3 / Button——「模板内任意 tag」的靶子。
    const CARD: &str = r#"VLayout { width: match_parent height: 137px space: 5px padding: 16px background-color: #faf3e6 border: 1px solid #f1e3d2 border-radius: 14px
    HLayout { width: match_parent height: 26px space: 8px v-align: center background-color: transparent
        Label { text: {{title}} font-size: 18px width: wrap_content height: 26px background-color: transparent }
        Label { text: {{sub}} font-size: 11px width: 0 weight: 1 height: 20px background-color: transparent }
    }
    Label { text: {{text}} font-size: 13px width: match_parent height: {{text_h}} multiline: true background-color: transparent }
    HLayout { width: match_parent height: 24px space: 6px v-align: center background-color: transparent
        Label { text: {{badge}} font-size: 11px width: wrap_content height: 20px background-color: #f7e9da border-radius: 10px }
        Button { text: {{button}} width: 0 height: 24px weight: 1 font-size: 11px background-color: transparent border: 1px solid #efe2d1 border-radius: 12px @click: "collect" }
    }
}"#;

    /// 迁移后的页面骨架：网格直接坐在页面 VLayout 里（**不嵌** ScrollView，嵌了就拿不到注入）。
    /// 用占位符而不是 `format!` 拼模板：DSL 里满是 `{{}}`，会撞上 format 的花括号转义。
    const GRID_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 18px padding: 26px background-color: #f1e9db
    Label { text: "词汇库" font-size: 22px width: match_parent height: 30px }
    GridView { width: match_parent height: 0 weight: 1 columns: 3 cell-gap: 14px cell-height: 137px delegate-mode: widgets border: false background-color: #fdf9f0 data: {{words}}
        GridItemLayout { @CARD@ }
    }
}"#;

    /// 迁移前的页面骨架：同一张卡片交给 Repeater 全量烘行（外层滚动由页面自管，此处从简）。
    const REPEATER_PAGE: &str = r#"VLayout { width: match_parent height: match_parent space: 18px padding: 26px background-color: #f1e9db
    Label { text: "词汇库" font-size: 22px width: match_parent height: 30px }
    Repeater { model: {{words}} @CARD@ }
}"#;

    fn page(dsl: &str) -> String {
        dsl.replace("@CARD@", CARD)
    }

    struct GridPage;
    impl View for GridPage {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ui/__test_grid_delegate"
        }
    }
    #[async_trait::async_trait]
    impl CallbackHandler for GridPage {}

    /// 深度优先找第一个指定 tag 的节点 id。
    fn find_tag(nodes: &[Component], tag: &str) -> Option<u64> {
        for n in nodes {
            if n.tag == tag {
                return Some(n.id);
            }
            if let Some(h) = find_tag(&n.children, tag) {
                return Some(h);
            }
        }
        None
    }

    /// 按 tag 收集子树里的节点 id（含自身），用于「注入件是否真的建出了 widget」。
    fn collect_tag(nodes: &[Component], tag: &str, out: &mut Vec<u64>) {
        for n in nodes {
            if n.tag == tag {
                out.push(n.id);
            }
            collect_tag(&n.children, tag, out);
        }
    }

    /// 取某个网格当前挂在树上的注入单元（判据是 `grid-cell` 标记，与生产代码同一条）。
    fn injected_of(nodes: &[Component], gid: u64) -> Vec<Component> {
        for n in nodes {
            if n.tag == "GridView" && n.id == gid {
                return n.children.iter().filter(|c| cell_marker_of(c).is_some()).cloned().collect();
            }
            let got = injected_of(&n.children, gid);
            if !got.is_empty() {
                return got;
            }
        }
        Vec::new()
    }

    /// 递归找残留的未烘 `{{`（与 `repeater_expand_tests::has_residual` 同口径）。
    fn has_residual(node: &Component) -> bool {
        let hit = |m: &HashMap<String, AttrValue>| {
            m.values().any(|v| match v {
                AttrValue::Interpolation(_) => true,
                AttrValue::Template(s) | AttrValue::String(s) => s.contains("{{"),
                _ => false,
            })
        };
        hit(&node.attributes) || node.children.iter().any(has_residual)
    }

    /// 建页并登记：返回 `(view_id, 委托件 id)`。画布 1200×900，与 run5 的 2400×1600 同量级的一半。
    fn stage(dsl: &str, items: Vec<Arc<dyn ListItemData>>) -> (ViewId, u64) {
        let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&comps, 1200, 900);
        let host_id = find_tag(&comps, "GridView")
            .or_else(|| find_tag(&comps, "Repeater"))
            .expect("页里应有委托件节点");

        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse, options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });

        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(Box::new(GridPage) as Box<dyn View>));
        let view_id = next_test_view_id();
        let mut info = ViewInfo::new(
            view_id,
            "GridPage".to_string(),
            "ui/__test_grid_delegate".to_string(),
            comps,
            layouts,
            Arc::new(std::sync::Mutex::new(registry)),
        )
        .with_view_data(Some(view_ref), handlers, fields, options, attr);
        info.window_width = 1200;
        info.window_height = 900;
        info.list_data_cache.insert(host_id, items);
        VIEW_REGISTRY.write().unwrap().register(info);
        (view_id, host_id)
    }

    fn tree_of(view_id: ViewId) -> Vec<Component> {
        VIEW_REGISTRY.read().unwrap().get(view_id).map(|vi| vi.components.clone()).unwrap_or_default()
    }
    fn index_of(view_id: ViewId) -> HashMap<u64, (u64, usize)> {
        VIEW_REGISTRY.read().unwrap().get(view_id).map(|vi| vi.grid_item_index.clone()).unwrap_or_default()
    }
    fn widget_count(view_id: ViewId) -> usize {
        VIEW_REGISTRY.read().unwrap().get(view_id).map(|vi| vi.widget_registry.lock().unwrap().len()).unwrap_or(0)
    }
    /// 取网格件的 Arc。`WidgetRegistry::get` 返回的是**自有** `WidgetPtr`（不是引用），
    /// 所以外层那把 `MutexGuard<WidgetRegistry>` 在本语句末析构也不影响返回值。
    fn grid_ptr(view_id: ViewId, gid: u64) -> crate::component::widget::widget_trait::WidgetPtr {
        let reg = VIEW_REGISTRY.read().unwrap().get(view_id).expect("视图应在").widget_registry.clone();
        reg.lock().unwrap().get(gid).expect("网格件应在主注册表里（否则本页根本进不了真实件档）")
    }

    /// 把行数据喂给网格件本体。真机由 `sync_view_data` 的 `set_list_data_any` 完成；本测试不跑那条腿，
    /// 就得手工补一次——否则 `item_count` 恒为 0 ⇒ `visible_cells()` 算不出格，注入必然为空。
    fn fill_grid(view_id: ViewId, gid: u64, items: &[Arc<dyn ListItemData>]) {
        let reg = VIEW_REGISTRY.read().unwrap().get(view_id).expect("视图应在").widget_registry.clone();
        let boxed: Vec<Box<dyn ListItemData>> = items.iter().map(|i| i.clone_box()).collect();
        reg.lock().unwrap().set_list_data_any(gid, boxed);
    }

    /// 把某网格的滚动偏移设成 `off`（等价于滚轮臂里 `handle_mouse_wheel` 改完 `scroll_offset`）。
    fn set_scroll(view_id: ViewId, gid: u64, off: f32) {
        let ptr = grid_ptr(view_id, gid);
        let mut w = ptr.lock().unwrap();
        if let Some(g) = w.as_any_mut().downcast_mut::<GridView>() {
            g.scroll_offset = off;
        }
    }
    fn visible_window(view_id: ViewId, gid: u64) -> (usize, usize) {
        let ptr = grid_ptr(view_id, gid);
        let w = ptr.lock().unwrap();
        let g = w.as_any().downcast_ref::<GridView>().expect("应为 GridView");
        let r = g.visible_cells();
        (r.start, r.end)
    }

    /// 该网格**该注入**的窗口（可视区 ± 缓冲行）。注入件数与反查表都按这个窗口对齐，
    /// 因为工厂注入的是缓冲窗而不是可视窗（`GridView::bake_window`）。
    fn bake_window(view_id: ViewId, gid: u64) -> (usize, usize) {
        let ptr = grid_ptr(view_id, gid);
        let w = ptr.lock().unwrap();
        let g = w.as_any().downcast_ref::<GridView>().expect("应为 GridView");
        let r = g.bake_window();
        (r.start, r.end)
    }

    /// 滚轮臂的体内两步（`sync_grid_cells` → `expand_grid_content`），与 app.rs 逐字同序。
    fn wheel_tick(view_id: ViewId) -> Vec<u64> {
        let reg = VIEW_REGISTRY.read().unwrap().get(view_id).expect("视图应在").widget_registry.clone();
        let rebake = reg.lock().unwrap().sync_grid_cells();
        if !rebake.is_empty() {
            WidgetFactory::expand_grid_content(view_id, &rebake);
        }
        rebake
    }

    /// 反复 tick 直到「不再要求重注」，返回多付的帧数。
    ///
    /// 为什么需要：首帧注入用的是**烘那一刻**的网格几何，而 `expand_grid_content` 末尾的整树重建
    /// 会按当期内容区重算网格高度（画布变化、常驻层内缩都会改它，实测 800 → 600）⇒ 件与窗口会
    /// 对不齐一帧。几何相关断言必须先收敛，否则测的是「一帧滞后」而不是判据本身——任何漏下全局
    /// 常驻层的测试都会把它打成随机红。
    /// 顺带钉住另一件事：**收敛必须有限**，超过上限还在要求重注就是每帧整树重建的慢性病。
    fn settle(view_id: ViewId) -> usize {
        let mut rounds = 0;
        while !wheel_tick(view_id).is_empty() {
            rounds += 1;
            assert!(rounds < 6, "网格窗口连续 {rounds} 帧仍在要求重注 ⇒ 收敛失守（每帧一次整树重建）");
        }
        rounds
    }

    /// 判据 ①③：注入件数由**视口**封顶（不是 128），且模板里的 Button 建成了真件。
    #[tokio::test]
    async fn injects_only_the_visible_window_and_keeps_arbitrary_tags() {
        let (view_id, gid) = stage(&page(GRID_PAGE), words(128, 0));
        fill_grid(view_id, gid, &words(128, 0));
        // 首帧：新实例没烘过 ⇒ sync_grid_cells 必判 Rebake
        assert_eq!(wheel_tick(view_id), vec![gid], "首帧必须注入");
        let lag = settle(view_id);
        let (start, end) = visible_window(view_id, gid);
        let (bs, be) = bake_window(view_id, gid);
        let cells = injected_of(&tree_of(view_id), gid);
        println!(
            "[grid-diag] 几何收敛多付 {lag} 帧，可视窗 = {start}..{end}，烘窗 = {bs}..{be}，注入 {} 格",
            cells.len()
        );
        assert_eq!(start, 0);
        // 注入的是**缓冲窗**（可视区上下各多烘 2 行）：跨行滚动靠这段余量做平移，才不必每跨一行重建。
        assert!(be > end, "烘窗必须比可视窗宽（否则缓冲没生效）：{bs}..{be} vs {start}..{end}");
        // 覆盖 + 上限：收敛末帧若网格变矮（常驻层内缩会改网格高），烘窗会缩小而注入件还是上一帧那批
        // ⇒ 允许多出最多 2 行（既有「过注入一帧、下一 tick 收敛」口径），但绝不与数据量同阶。
        assert!(
            cells.len() >= (be - bs).min(128),
            "注入件 {} 格盖不住烘窗 {bs}..{be} ⇒ 滚动会漏格",
            cells.len()
        );
        assert!(
            cells.len() <= (be - bs).min(128) + 6,
            "注入件 {} 格比烘窗 {bs}..{be} 多出两行以上 ⇒ 缓冲/几何滞后失控",
            cells.len()
        );
        assert!(end <= 40, "1200×900 下三列 137px 的行窗不该超过 40 格，实得 {end}");
        assert!(cells.len() * 4 < 128, "判据 ① 破产：注入了 {} 件，与数据量同阶 ⇒ 视口封顶没生效", cells.len());

        // 判据 ③：模板根是 VLayout，其内 Button 必须活成真件（不再是「只认 Label 的自绘字符串」）
        // 行号一律走反查表取（注入件起点可能早于可视起点：缓冲行会在可视区之上）。
        let idx = index_of(view_id);
        for (slot, cell) in cells.iter().enumerate() {
            let i = idx
                .get(&cell.id)
                .unwrap_or_else(|| panic!("第 {slot} 格不在反查表里"))
                .1;
            assert_eq!(cell.tag, "VLayout", "第 {slot} 格的模板根标签被改写成了 {}", cell.tag);
            assert!(!has_residual(cell), "第 {slot} 格残留未烘的双花括号");
            let title = cell
                .children
                .iter()
                .find(|c| c.tag == "HLayout")
                .and_then(|h| h.children.first())
                .and_then(|l| match l.attributes.get("text") {
                    Some(AttrValue::String(s)) => Some(s.clone()),
                    _ => None,
                })
                .expect("卡片首行标题应在");
            assert_eq!(title, format!("词{i}_0"), "第 {slot} 格烘到的不是第 {i} 项的数据");
            // 几何来自 marker，locate 只是哑读：拿回来的高必须与 `cell_rect` 同源（= 行步进 - 间距）
            // `cell_marker_of` 已经把字面量解析成四元组了，别再走一遍 `parse_cell_marker`。
            let (x, y, w, h) = cell_marker_of(cell).expect("注入件该有可解析的 grid-cell 标记");
            assert_eq!(h, 137.0, "单元高 = 行步进(151) - cell_gap(14)，实得 {h}");
            assert!(w > 100.0 && x.is_finite() && y.is_finite(), "第 {slot} 格几何退化: {x},{y},{w},{h}");
        }
        let mut buttons = Vec::new();
        collect_tag(&cells, "Button", &mut buttons);
        assert_eq!(buttons.len(), cells.len(), "每格都该有一张卡片里的 Button 节点");
        let reg = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().widget_registry.clone();
        for b in &buttons {
            assert!(idx.contains_key(b), "卡片 Button 未进反查表 ⇒ @click 查不到行号");
            assert!(reg.lock().unwrap().get(*b).is_some(), "卡片 Button 没建成真实件 ⇒ 判据 ③ 破了");
        }
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 判据 ②：滚过行边界后，上一批注入件的 id 必须**既不在树上也不在注册表里**。
    #[tokio::test]
    async fn slides_out_cells_are_recycled_not_piled_up() {
        let (view_id, gid) = stage(&page(GRID_PAGE), words(128, 0));
        fill_grid(view_id, gid, &words(128, 0));
        wheel_tick(view_id);
        settle(view_id);
        let first = injected_of(&tree_of(view_id), gid);
        let first_ids: Vec<u64> = first.iter().map(|c| c.id).collect();
        let first_widgets = widget_count(view_id);

        // 滚 5 行（行步进 151px）：必然跨出首屏窗口
        set_scroll(view_id, gid, 5.0 * 151.0);
        assert_eq!(wheel_tick(view_id), vec![gid], "跨行边界必须重注");
        settle(view_id);

        let (start, _) = visible_window(view_id, gid);
        assert!(start >= 12, "滚 5 行后窗口起点应已推进到第 5 行，实得 {start}");
        // 窗口宽度不恒定是**正常**的：首屏从第 0 行起只吃 1 行 overscan，滚到行间要多吃第 2 行
        // （实测 21 → 24）。真正的不变量是「与视口同阶、与数据量无关」，钉这个才防得住堆积。
        let after = injected_of(&tree_of(view_id), gid);
        assert!(
            after.len() >= 12 && after.len() <= 40,
            "滚后的注入件数 {} 应仍与视口同阶（首屏 {}），而不是跟着 128 条数据走",
            after.len(),
            first.len()
        );

        let after_ids: std::collections::HashSet<u64> = after.iter().map(|c| c.id).collect();
        let reused = first_ids.iter().filter(|id| after_ids.contains(id)).count();
        assert!(reused < first_ids.len(), "上一批注入件整批还在 ⇒ 只增不减的堆积");

        let reg = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().widget_registry.clone();
        let alive = first_ids.iter().filter(|id| reg.lock().unwrap().get(**id).is_some()).count();
        assert!(alive < first_ids.len(), "旧注入件的 widget 全部存活 ⇒ 注册表在长个儿");
        // 「一次滚动后的件数差」当判据是**选错了指标**：窗口本身会从 21 格涨到 24 格
        // （首屏从第 0 行起只吃 1 行 overscan，滚到行间要吃 2 行），每格约 8 个 widget
        // ⇒ 净增 24 件是正常值。真正防堆积的不变量是「窗口饱和后继续滚动，注册表不再增长」。
        let after_widgets = widget_count(view_id);
        println!(
            "[grid-recycle] 首屏 {} 格 / {} 件  →  滚 5 行 {} 格 / {} 件",
            first.len(),
            first_widgets,
            after.len(),
            after_widgets
        );
        // 反查表同样整条换新：旧 id 若留着就是「点到已销毁的件还能查出旧下标」。
        // 口径按**烘窗**起算（可视区上下各有缓冲行，注入件本就可以早于可视起点）。
        let (bs, _) = bake_window(view_id, gid);
        let idx = index_of(view_id);
        for c in &after {
            let i = idx.get(&c.id).expect("新注入件该在反查表里").1;
            assert!(i >= bs, "反查到第 {i} 项，但烘窗已从 {bs} 起 ⇒ 账没跟着换");
        }

        // 再滚 5 行：窗口此时已饱和（行数不再变），注册表必须**持平**；若还在涨就是滑出件没摘走。
        set_scroll(view_id, gid, 10.0 * 151.0);
        assert_eq!(wheel_tick(view_id), vec![gid], "第二次跨行边界同样必须重注");
        settle(view_id);
        let third = injected_of(&tree_of(view_id), gid);
        let third_widgets = widget_count(view_id);
        println!(
            "[grid-recycle]  再滚 5 行 {} 格 / {} 件（同页 Repeater 全烘 128 行 = 1027 件）",
            third.len(),
            third_widgets
        );
        assert!(
            third_widgets <= after_widgets + 1,
            "窗口已饱和后继续滚动，注册表仍从 {after_widgets} 涨到 {third_widgets} ⇒ 滑出件没摘走"
        );
        assert!(
            third.len() <= 40 && third_widgets < 500,
            "滚到第 10 行仍有 {} 格 / {} 件 ⇒ 件数在跟 128 条数据走，而不是跟视口走",
            third.len(),
            third_widgets
        );
        // 两屏之后，首屏那批 id 必须一个不剩（上面只要求「不是整批存活」，太松）
        let fresh_idx = index_of(view_id);
        let still_alive = first_ids.iter().filter(|id| reg.lock().unwrap().get(**id).is_some()).count();
        assert_eq!(still_alive, 0, "滚过两屏后首屏注入件仍有 {still_alive} 个存活 ⇒ 回收有漏网");
        let stale_index = first_ids.iter().filter(|id| fresh_idx.contains_key(*id)).count();
        assert_eq!(stale_index, 0, "滚过两屏后反查表仍留着 {stale_index} 个首屏 id ⇒ 点到销毁件还能查出旧行号");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 快路径：窗口与数据都没动时，滚轮 tick 必须**零重注、零翻新**（失守即每帧一次整树重建）。
    #[tokio::test]
    async fn idle_scroll_does_not_rebake() {
        let (view_id, gid) = stage(&page(GRID_PAGE), words(128, 0));
        fill_grid(view_id, gid, &words(128, 0));
        wheel_tick(view_id);
        // 先把几何滞后收敛掉再验快路径：不 settle 的话「首帧 800 → 终态 600」的高度落差会在
        // 下一次 tick 被判成「窗口变了 ⇒ 重注」，测的就不是亚行平移短路边了。
        settle(view_id);
        let settled_ids: Vec<u64> = injected_of(&tree_of(view_id), gid).iter().map(|c| c.id).collect();

        // 亚行位移：滚 20px，不足一行
        set_scroll(view_id, gid, 20.0);
        let rebake = wheel_tick(view_id);
        assert!(rebake.is_empty(), "未跨行边界不该要求重注，实得 {rebake:?}");
        let after_ids: Vec<u64> = injected_of(&tree_of(view_id), gid).iter().map(|c| c.id).collect();
        assert_eq!(after_ids, settled_ids, "亚行位移把注入件翻新了 ⇒ 走成了整树重建");

        // 跨行但仍在缓冲窗内：同样只平移（`sync_action` 判「覆盖」而不是「相等」）。
        set_scroll(view_id, gid, 151.0);
        let rebake = wheel_tick(view_id);
        assert!(rebake.is_empty(), "缓冲窗内的跨行不该重注，实得 {rebake:?}");

        // 数据回灌腿（显式 expand）也要命中快路径：签名没变 + 已烘窗口覆盖可视区 ⇒ 一件不换。
        // 按「窗口相等」判这里会失守——滚进缓冲后烘窗与可视窗本来就不同值，等于每次回灌都重建。
        let before = injected_of(&tree_of(view_id), gid).iter().map(|c| c.id).collect::<Vec<_>>();
        WidgetFactory::expand_grid_content(view_id, &[gid]);
        let after = injected_of(&tree_of(view_id), gid).iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(after, before, "缓冲内的一次数据回灌把注入件翻新了 ⇒ 快路径的覆盖判据失守");
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
    }

    /// 同源 A/B：同页同卡片、128 条数据，各测 12 轮**换数据**的刷新（每轮签名都变，快路径必失，
    /// 等价于真机一次筛选 / 换分类）。读数即虚拟化的净收益。
    #[tokio::test]
    async fn ab_grid_versus_repeater_128_rows() {
        const ROUNDS: usize = 12;
        const N: usize = 128;

        // ---- Repeater 侧（迁移前）：每轮把新数据交给 sync 腿的展开内核 ----
        let (rid_view, rid) = stage(&page(REPEATER_PAGE), words(N, 0));
        let mut rep_ms = Vec::new();
        for round in 0..ROUNDS {
            let items = words(N, round);
            VIEW_REGISTRY.write().unwrap().get_mut(rid_view).unwrap().list_data_cache.insert(rid, items.clone());
            let t0 = Instant::now();
            WidgetFactory::expand_repeater_content(rid_view, &[(rid, items)]);
            rep_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        let rep_rows = tree_of(rid_view)
            .iter()
            .flat_map(|c| c.children.clone())
            .filter(|c| c.tag == "VLayout")
            .count();
        let rep_widgets = widget_count(rid_view);
        assert_eq!(rep_rows, N, "Repeater 侧必须真的烘出了 {N} 行，否则 A/B 是空的");

        // ---- GridView 侧（迁移后）：同样每轮换数据，走可视窗注入 ----
        let (gid_view, gid) = stage(&page(GRID_PAGE), words(N, 0));
        fill_grid(gid_view, gid, &words(N, 0));
        let mut grid_ms = Vec::new();
        for round in 0..ROUNDS {
            let items = words(N, round + 1);
            VIEW_REGISTRY.write().unwrap().get_mut(gid_view).unwrap().list_data_cache.insert(gid, items);
            let t0 = Instant::now();
            WidgetFactory::expand_grid_content(gid_view, &[gid]);
            grid_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        let grid_cells = injected_of(&tree_of(gid_view), gid).len();
        let grid_widgets = widget_count(gid_view);
        assert!(grid_cells >= 6, "GridView 侧只烘出 {grid_cells} 格，可视窗判据大概没生效");

        let mut r = rep_ms.clone();
        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut g = grid_ms.clone();
        g.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "[grid-ab] N={N} rounds={ROUNDS} repeater: median={:.2}ms max={:.2}ms rows={rep_rows} widgets={rep_widgets}",
            r[r.len() / 2],
            r[r.len() - 1]
        );
        println!(
            "[grid-ab] N={N} rounds={ROUNDS} grid:     median={:.2}ms max={:.2}ms cells={grid_cells} widgets={grid_widgets}",
            g[g.len() / 2],
            g[g.len() - 1]
        );
        assert!(grid_widgets < rep_widgets, "注册表件数 grid={grid_widgets} 应少于 repeater={rep_widgets}");
        assert!(
            g[g.len() / 2] < r[r.len() / 2],
            "一次换数据的中位耗时 grid={:.2}ms 应低于 repeater={:.2}ms",
            g[g.len() / 2],
            r[r.len() / 2]
        );

        // ---- 滚动成本：缓冲窗内只平移，滚出缓冲才整树重建 ----
        // 逐行滚 10 行：可视区上下各留 2 行缓冲 ⇒ 大约每 3 行才付一次重建，其余行只做平移。
        let mut row_ms = Vec::new();
        // 只有真重建的那几行耗时（平移行几十微秒，混在一起会把中位拉到平移档，比不出代价）
        let mut rebuild_ms: Vec<f64> = Vec::new();
        let mut rebakes = 0;
        for row in 1..=10 {
            set_scroll(gid_view, gid, row as f32 * 151.0);
            let t0 = Instant::now();
            let rebake = wheel_tick(gid_view);
            row_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
            if !rebake.is_empty() {
                rebakes += 1;
                rebuild_ms.push(row_ms[row_ms.len() - 1]);
                settle(gid_view);
            }
        }
        assert!(rebakes >= 1, "滚 10 行一次都没重建 ⇒ 烘窗没跟着推移，画面必然漏格");
        assert!(
            rebakes <= 5,
            "10 行滚了 {rebakes} 次重注 ⇒ 缓冲窗没生效（仍按可视区间精确重烘）"
        );
        let mut sub_ms = Vec::new();
        for step in 1..=10 {
            set_scroll(gid_view, gid, 1512.0 + step as f32 * 2.0);
            let t0 = Instant::now();
            let rebake = wheel_tick(gid_view);
            sub_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
            assert!(rebake.is_empty(), "亚行位移不该重注，实得 {rebake:?}");
        }
        let mut x = row_ms.clone();
        x.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut s = sub_ms.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "[grid-ab] scroll: 逐行(含平移) median={:.2}ms max={:.2}ms 重建 {rebakes}/10 行 | 亚行 median={:.2}ms max={:.2}ms",
            x[x.len() / 2],
            x[x.len() - 1],
            s[s.len() / 2],
            s[s.len() - 1]
        );
        let mut rb = rebuild_ms.clone();
        rb.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(
            s[s.len() / 2] < rb[rb.len() / 2],
            "亚行位移（平移）应比真重建便宜，实得 {:.3} vs {:.2}ms",
            s[s.len() / 2],
            rb[rb.len() / 2]
        );

        VIEW_REGISTRY.write().unwrap().unregister(rid_view);
        VIEW_REGISTRY.write().unwrap().unregister(gid_view);
    }

}
/// `advice §7.1` 的 pending 状态机与 `advice §7.2` 的重放作用域/护栏判据的金标。
///
/// 关于隔离：`PENDING_INPUT_SYNC` 是进程级全局、跨测试线程可见，故本模块只使用
/// `[VIEW_LO, VIEW_HI]` 这一段保留 id（其余用例的 id 都来自 `register_view` 自增，量级远小于此，
/// 不会撞）。即便如此，**总条数**仍可能被并发用例抬高，所以计数断言一律取「不小于」方向，
/// 真正的收敛判据落在「按 id 复查条目是否已被摘走」上。
///
/// `AttrReplayScope` 是 thread_local，天然按测试线程隔离，可直接断言绝对值。
#[cfg(test)]
mod advice7_state_tests {
    use super::*;

    /// 本模块保留的 view_id 区间（见模块头「关于隔离」）。
    const VIEW_LO: ViewId = u64::MAX - 99;
    const VIEW_HI: ViewId = u64::MAX - 90;

    /// 用完即清：把保留区间彻底排空，避免污染后续断言（也钉住「未记入的 id 查不到」这一侧）。
    fn drain_reserved() {
        for vid in VIEW_LO..=VIEW_HI {
            drop_pending_input_sync(vid);
        }
    }

    /// `advice §7.1`：让路记入 → 下一轮无条件取走 → 条目即清，不重复补做。
    #[test]
    fn note_then_take_flushes_once_and_converges() {
        drain_reserved();
        let vid = VIEW_LO;
        note_pending_input_sync(vid, vec![("user_name".to_string(), "小林".to_string())]);
        assert!(pending_input_sync_len() >= 1, "记入后必须能在表里查到");
        assert_eq!(
            take_pending_input_sync(vid),
            vec![("user_name".to_string(), "小林".to_string())],
            "补做拿到的应是让路那一刻的全量快照"
        );
        assert!(take_pending_input_sync(vid).is_empty(), "取走即清除：同一份快照不该补做两次");
        assert!(PENDING_INPUT_SYNC.read().unwrap().get(&vid).is_none(), "条目必须真的被摘走");
    }

    /// `advice §7.1`：同视图后一次记入覆盖前一次 ⇒ pending 恒为该组件的**最新**全量现值，
    /// 补做出来的模型不会比实际落后一帧以上（这是「存整表快照而非增量」的直接理由）。
    #[test]
    fn later_snapshot_overrides_earlier() {
        drain_reserved();
        let vid = VIEW_LO + 1;
        note_pending_input_sync(vid, vec![("room".to_string(), "A101".to_string())]);
        note_pending_input_sync(vid, vec![("room".to_string(), "A102".to_string())]);
        assert_eq!(take_pending_input_sync(vid), vec![("room".to_string(), "A102".to_string())]);
    }

    /// `advice §7.1`：没有任何绑定输入件的页面**不该建条目**——它压根没有可回写的字段，
    /// 记一条空快照只会让原子旁路白白置真、把零输入页面拖进抢表锁的慢路。
    #[test]
    fn empty_snapshot_creates_no_entry() {
        drain_reserved();
        let vid = VIEW_LO + 2;
        note_pending_input_sync(vid, Vec::new());
        assert!(PENDING_INPUT_SYNC.read().unwrap().get(&vid).is_none(), "空快照不得建条目");
        assert!(take_pending_input_sync(vid).is_empty());
    }

    /// `advice §7.1`：回写**成功**即作废待补做。本轮推的已是全量现值，再补一遍旧快照只会把
    /// 模型往回退（这是「晚一拍」升级成「回退一格」的唯一路径，必须钉住）。
    #[test]
    fn successful_sync_invalidates_pending() {
        drain_reserved();
        let vid = VIEW_LO + 3;
        note_pending_input_sync(vid, vec![("q".to_string(), "旧值".to_string())]);
        clear_pending_input_sync(vid);
        assert!(take_pending_input_sync(vid).is_empty(), "成功回写后不该再补做旧快照");
    }

    /// `advice §7.1`：视图注销必须回收条目（防 id 复用串页 + 无界增长），且对不存在的 id 幂等。
    #[test]
    fn unregister_reclaims_entry_idempotently() {
        drain_reserved();
        let vid = VIEW_LO + 4;
        note_pending_input_sync(vid, vec![("q".to_string(), "v".to_string())]);
        drop_pending_input_sync(vid);
        drop_pending_input_sync(vid); // 二次摘除不该 panic
        assert!(PENDING_INPUT_SYNC.read().unwrap().get(&vid).is_none());
        // 保留区间全空 ⇒ 旁路位应能收回（除非并发用例仍持有自己的条目，故只断言本区间干净）。
        for probe in VIEW_LO..=VIEW_HI {
            assert!(
                PENDING_INPUT_SYNC.read().unwrap().get(&probe).is_none(),
                "保留 id {probe} 不该留有条目"
            );
        }
    }

    /// `advice §7.2`：作用域必须支持嵌套且逐层还原——`apply_attr_bindings` 内层还会叠着调
    /// 视觉态覆盖，用 `Cell<bool>` + prev 快照的写法在中途 `return` 时会把标志漏在外层。
    #[test]
    fn attr_replay_scope_nests_and_restores() {
        assert!(!in_attr_replay(), "作用域外默认不在重放态");
        let outer = AttrReplayScope::new();
        assert!(in_attr_replay());
        {
            let inner = AttrReplayScope::new();
            assert!(in_attr_replay(), "嵌套层内仍须在重放态");
            drop(inner);
            assert!(in_attr_replay(), "内层结束不得把外层一并清零");
        }
        drop(outer);
        assert!(!in_attr_replay(), "最外层退出后必须回到非重放态");
    }

    /// `advice §7.2`：护栏三条件缺一不可。任一条件放宽都会造成误伤——不看「正在编辑」会盖掉
    /// 用户刚打的字；不看「重放作用域」会让应用侧显式 `set_widget_attr` 的强制归一失效；
    /// 不看旋钮则关掉逃生阀。
    #[test]
    fn guard_requires_all_three_conditions() {
        // 本文件其它用例都依赖默认档，切档后务必立刻复位（口径同 `set_strict_dsl` 的用法）。
        WidgetFactory::set_input_edit_guard(true);
        assert!(WidgetFactory::input_edit_guard(), "缺省应为开：它修的是静默丢输入");
        let scope = AttrReplayScope::new();
        assert!(!should_guard_text_edit(false), "用户没编辑过 ⇒ 放行（零回归的主路径）");
        assert!(should_guard_text_edit(true), "重放作用域内 + 正在编辑 ⇒ 拦下覆盖");
        WidgetFactory::set_input_edit_guard(false);
        assert!(!should_guard_text_edit(true), "旋钮关 ⇒ 逐字退回旧行为");
        WidgetFactory::set_input_edit_guard(true);
        drop(scope);
        assert!(
            !should_guard_text_edit(true),
            "作用域外（DSL 构建期初值 / 应用显式 set_widget_attr）⇒ 照旧落笔"
        );
    }

    /// `advice §7.1` 端到端：让路分支确实会把快照记进 pending，且视图注销即回收。
    ///
    /// 构造方式与真实让路同形——先 `try_lock` 取走 `view_ref` 的 guard 持住（模拟回调体在途跨
    /// await 持锁），再调 [`WidgetFactory::sync_bindings_to_view`]：它走的是 `lock_for_render`
    /// 的 `try_lock`，必然失败。id 一律走 [`next_test_view_id`]（见该处注释：写死基址会让并行
    /// 用例互相顶掉 `ViewInfo`）。
    #[tokio::test]
    async fn lock_contention_notes_pending_and_unregister_reclaims() {
        use crate::component::widget::input::Input;
        use crate::component::widget::widget_trait::Widget;

        let view_id = next_test_view_id();
        let mut input = Input::new();
        // ⚠ **advice §8.1 后的必要写法**：`get_input_bindings` 只收「用户改过框内文本」的 `Input`
        // （`Input::editing` 闩），直接给 `text` 字段赋值不再参与反写 ⇒ 快照会为空、让路分支
        // 也就不会记 pending（见 `untouched_input_never_writes_back_to_model` 同一口径）。
        // 故这里走编辑原语录入以置上闩位。
        input.insert_str("刚打的字");
        let mut reg = WidgetRegistry::new();
        reg.insert(
            7,
            Arc::new(Mutex::new(Box::new(input) as Box<dyn Widget>)),
        );
        // 该输入件把 `text` 绑定到模型字段 `nick`（`reverse_bindings` 是 widget→model 的唯一认路）
        // ⇒ get_input_bindings 才会给出非空快照。
        let mut rev = HashMap::new();
        rev.insert(7u64, "nick".to_string());
        reg.set_reverse_bindings(rev);

        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(
            Box::new(ContentView::new("hy_ui/__test_pending_sync", String::new())) as Box<dyn View>
        ));
        let info = ViewInfo::new(
            view_id,
            "PendingSyncHost".to_string(),
            "hy_ui/__test_pending_sync".to_string(),
            Vec::new(),
            Vec::new(),
            Arc::new(Mutex::new(reg)),
        )
        .with_view_data(Some(view_ref.clone()), HashMap::new(), HashMap::new(), Vec::new(), HashMap::new());
        VIEW_REGISTRY.write().unwrap().register(info);

        // ① 锁空闲：回写成功 ⇒ pending 应保持空（且顺手作废任何历史残留）。
        WidgetFactory::sync_bindings_to_view(view_id).await;
        assert!(
            PENDING_INPUT_SYNC.read().unwrap().get(&view_id).is_none(),
            "回写成功不该留下待补做"
        );

        // ② 持住视图锁 ⇒ 本次 sync 必然让路 ⇒ 必须把全量快照记入 pending。
        let blocker = view_ref.try_lock().expect("预置：视图锁此刻应空闲");
        WidgetFactory::sync_bindings_to_view(view_id).await;
        assert_eq!(
            PENDING_INPUT_SYNC.read().unwrap().get(&view_id).cloned(),
            Some(vec![("nick".to_string(), "刚打的字".to_string())]),
            "让路时必须把刚取到的全量快照记入 pending（advice §7.1 的核心断言）"
        );

        // ③ 下一轮拿到锁即无条件补做：取走后条目消失。
        drop(blocker);
        assert_eq!(
            take_pending_input_sync(view_id),
            vec![("nick".to_string(), "刚打的字".to_string())],
            "补做拿到的应是让路那一刻的快照，且取走即清"
        );

        // ④ 视图注销 ⇒ 条目回收（防 id 复用串页）。这里重记一笔再注销，验证的是 unregister 那一臂。
        note_pending_input_sync(view_id, vec![("nick".to_string(), "残留".to_string())]);
        VIEW_REGISTRY.write().unwrap().unregister(view_id);
        assert!(
            PENDING_INPUT_SYNC.read().unwrap().get(&view_id).is_none(),
            "unregister 必须回收该视图的待补做条目"
        );
    }
}
#[cfg(test)]
mod m103_runtime_layout_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;
    use crate::component::widget::scrollview::ScrollView;

    #[tokio::test]
    async fn internal_height_push_reflows_sibling_and_survives_rebuild() {
        let components = parse_layout(r#"ScrollView { width: 400px height: 300px VLayout { width: match_parent height: wrap_content Label { id: "expand" text: "card" width: match_parent height: 30px } Input { id: "after" width: 160px height: 32px } } }"#);
        let host_id = components[0].id;
        let first = components[0].children[0].children[0].id;
        let second = components[0].children[0].children[1].id;
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 400, 300);
        let id = WidgetFactory::register_view_with_components("m103-reflow".into(), "ui/__m103_reflow".into(), components, layouts).await;
        let read = || {
            let reg = WidgetFactory::get_widget_registry_sync(id).unwrap();
            let reg = reg.lock().unwrap();
            let host = reg.get(host_id).unwrap();
            let host = host.lock().unwrap();
            let child = host.as_any().downcast_ref::<ScrollView>().unwrap().find_widget_by_id(second).unwrap();
            
            child.lock().unwrap().get_position().1
        };
        let before = read();
        WidgetFactory::get_widget_registry_sync(id).unwrap().lock().unwrap().set_widget_attr(first, "height", "90px");
        WidgetFactory::flush_runtime_layout_attrs(id);
        let after = read();
        assert!((after - before - 60.0).abs() < 0.5, "sibling must move by 60px: {before} -> {after}");
        WidgetFactory::flush_runtime_layout_attrs(id);
        assert_eq!(read(), after, "unchanged values must not accumulate reflow");
        WidgetFactory::unregister_view(id).await;
    }
}
#[cfg(test)]
mod m103_dropdown_fixture_tests {
    use super::*;
    use crate::component::widget::dropdown::Dropdown;

    /// M103 右缘夹取回归闸：触发器贴在窗口右缘（`justify-content: end` + `padding: 0`，
    /// 不在任何 ScrollView 内层），面板右缘越过 4px 安全边距 ⇒ 必然进入横向夹取分支。
    /// 夹具原为 example 独立页 `dropdown.ui` 的底栏；2026-12 整理 example 时该页并入
    /// 组件库片段（片段活在 ScrollView 内层、无法保持「贴窗右缘」语义），故把夹具 DSL
    /// 冻结在本测试内，不再依赖 example 文件。
    #[test]
    fn dropdown_demo_right_edge_fixture() {
        let src = r#"# M103 右缘夹取夹具：触发器须贴窗口右缘（ScrollView 外），面板越过 4px 安全边距
VLayout {
    width: match_parent
    height: match_parent
    space: 0
    HLayout {
        width: match_parent
        height: 48px
        justify-content: end
        padding: 0
        Dropdown {
            label: "右缘夹取"
            name: "dd_edge_right"
            width: 130px
            height: 36px
            DropdownItem { label: "已夹回窗口" command: "align_left" }
            DropdownItem { label: "右侧留 4px" command: "align_left2" }
            @command: "on_dropdown_command"
        }
    }
}"#;
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 800, 600);
        fn find<'a>(c: &'a Component, l: &'a LayoutResult) -> Option<(&'a Component, &'a LayoutResult)> {
            if matches!(c.attributes.get("name"), Some(AttrValue::String(s)) if s == "dd_edge_right") { return Some((c, l)); }
            c.children.iter().zip(&l.children).find_map(|(c,l)| find(c,l))
        }
        let (c, l) = components.iter().zip(&layouts).find_map(|(c,l)| find(c,l)).unwrap();
        assert!((l.x + l.width - 800.0).abs() < 0.1, "fixture trigger must touch window edge");
        let ptr = crate::component::widget::create_widget(c,l,1.0).unwrap();
        let mut widget = ptr.lock().unwrap();
        let dropdown = widget.as_any_mut().downcast_mut::<Dropdown>().unwrap();
        dropdown.viewport = (800.0, 600.0);
        let rect = dropdown.panel_rect();
        assert!(rect.0 < dropdown.x, "fixture must actually enter horizontal clamp branch");
        assert_eq!(rect.0 + rect.2, 796.0);
    }
}
#[cfg(test)]
mod m31_lazy_rows_tests {
    use super::*;
    use crate::component::widget::list::{List, ListItemData};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Rows { reads: Arc<AtomicUsize>, generation: Arc<AtomicUsize> }
    impl CallbackHandler for Rows {}
    impl View for Rows {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__m31_lazy" }
        fn list_row_count(&self, name: &str) -> Option<usize> { (name == "rows").then_some(10_000) }
        fn list_rows(&self, name: &str, range: std::ops::Range<usize>) -> Option<Vec<Box<dyn ListItemData>>> {
            if name != "rows" { return None; }
            self.reads.fetch_add(range.len(), Ordering::SeqCst);
            let generation = self.generation.load(Ordering::SeqCst);
            Some(range.map(|i| Box::new(format!("{generation}:{i}")) as Box<dyn ListItemData>).collect())
        }
        fn get_field_as_any_vec(&self, _: &str) -> Option<Vec<Box<dyn ListItemData>>> { panic!("eligible list must not clone the full model") }
    }

    #[tokio::test]
    async fn grid_same_value_lazy_rebind_preserves_pending_click() {
        use crate::component::widget::grid_view::GridView;
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"GridView { width: 300px height: 100px columns: 3 cell-height: 25px data: {{rows}} }"#);
        let wid = components[0].id;
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 300, 100);
        let model: ViewRef = Arc::new(AsyncMutex::new(Box::new(Rows { reads: Arc::new(AtomicUsize::new(0)), generation: Arc::new(AtomicUsize::new(0)) })));
        let id = WidgetFactory::register_view_with_components_and_view_ref("grid".into(), "ui/__m31_lazy_grid".into(), components, layouts, Some(model)).await;
        let ptr = WidgetFactory::get_widget_registry_sync(id).unwrap().lock().unwrap().get(wid).unwrap();
        {
            let mut w = ptr.lock().unwrap();
            let grid = w.as_any_mut().downcast_mut::<GridView>().unwrap();
            grid.handle_mouse_pressed(10.0, 10.0);
            assert!(grid.has_pending_press());
        }
        WidgetFactory::sync_view_data_for(id, &["rows".into()]).await;
        assert!(ptr.lock().unwrap().as_any().downcast_ref::<GridView>().unwrap().has_pending_press(), "same-value model replay must preserve release-commit");
        WidgetFactory::unregister_view(id).await;
    }

    #[tokio::test]
    async fn dirty_field_intersects_visible_window_and_offscreen_reads_on_demand() {
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"List { width: 300px height: 100px item-height: 25px data: {{rows}} }"#);
        let wid = components[0].id;
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 300, 100);
        let reads = Arc::new(AtomicUsize::new(0));
        let generation = Arc::new(AtomicUsize::new(0));
        let model: ViewRef = Arc::new(AsyncMutex::new(Box::new(Rows { reads: reads.clone(), generation: generation.clone() })));
        let id = WidgetFactory::register_view_with_components_and_view_ref("lazy".into(), "ui/__m31_lazy".into(), components, layouts, Some(model)).await;
        assert!(reads.load(Ordering::SeqCst) < 16, "only the visible window may copy row payloads");
        let reg = WidgetFactory::get_widget_registry_sync(id).unwrap();
        let ptr = reg.lock().unwrap().get(wid).unwrap();
        {
            let w = ptr.lock().unwrap();
            let list = w.as_any().downcast_ref::<List>().unwrap();
            assert_eq!(list.get_item_display_value(500), Some("0:500".into()));
            assert_eq!(list.get_item_cloned_any(500).unwrap().downcast_ref::<String>().unwrap(), "0:500");
        }
        let before = reads.load(Ordering::SeqCst);
        WidgetFactory::sync_view_data_for(id, &["unrelated".into()]).await;
        assert_eq!(reads.load(Ordering::SeqCst), before, "unrelated dirty fields must not fetch rows");
        generation.store(1, Ordering::SeqCst);
        WidgetFactory::sync_view_data_for(id, &["rows".into()]).await;
        assert!(reads.load(Ordering::SeqCst) - before < 16);
        {
            let w = ptr.lock().unwrap();
            let list = w.as_any().downcast_ref::<List>().unwrap();
            assert_eq!(list.get_item_display_value(500), Some("1:500".into()), "offscreen snapshot must be replaced with the new generation");
        }
        WidgetFactory::unregister_view(id).await;
    }
}
#[cfg(test)]
mod let_go_on_view_lock_tests {
    //! `advice 10.10` ② 的回归闸：高频 Surface 推送通道在「整树重建持 VIEW 写锁」期间
    //! 必须**让路**（立刻返回），绝不允许 park —— 那是泵握 `view_ref` 一起停摆、
    //! 页面假死数十秒的根因面。

    use super::*;

    /// 持有 `VIEW_REGISTRY` 写锁（= 模拟主线程 resize 整树重建进行中）时：
    /// 让路版快照/寻址必须**立即**返回 `None`/`false`，而不是排队等写锁。
    ///
    /// `std::sync::RwLock` 的 `try_read` 在「本线程正持写锁」时返回 `Err`（不自锁、不 panic），
    /// 故本用例单线程即可精确复现该时序，且只要实现退化成 `read()` 就会当场自锁失败。
    #[test]
    fn surface_push_path_lets_go_while_rebuild_holds_view_write_lock() {
        let write = VIEW_REGISTRY.write().unwrap();

        assert!(
            WidgetFactory::snapshot_widget_registries_try().is_none(),
            "写锁在持时让路版快照必须返回 None（返回空表则会静默丢寻址）"
        );
        assert!(
            !WidgetFactory::with_widget_by_id_try::<crate::component::widget::surface::Surface, _>(
                "rtc_c0_0",
                |_| {}
            ),
            "写锁在持时 Surface 推送必须让路（返回 false），不得阻塞泵"
        );
        assert!(
            WidgetFactory::peek_widget_by_id_try::<crate::component::widget::surface::Surface, _, _>(
                "rtc_c0_0",
                |s| s.is_stream_attached()
            )
            .is_none(),
            "写锁在持时只读探测同样让路（None = 本轮未知）"
        );

        drop(write);
        // 放开写锁后恢复「查不到就 None/false」的常规语义（空注册表下同样不命中，但不再让路）。
        // 全量用例并行运行，其它用例可能短暂持 VIEW 写锁；有界等待，避免把调度时序当缺陷。
        let mut recovered = false;
        for _ in 0..500 {
            if WidgetFactory::snapshot_widget_registries_try().is_some() {
                recovered = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(recovered, "释放写锁后快照必须最终恢复");
    }
}
/// advice 10.6 的回归闸：孤儿 GPU 流层的回收口径。
///
/// 只测三段纯逻辑（宿主名单收集 / 归还计划 / 归还落点）加一条让路兜底，不依赖真窗口与真呈现面——
/// 「层能不能挂上、摘了会不会漏合成」是 `render-wgpu` 侧 `stream_tests` 的职责，本模块只管「该不该摘」。
#[cfg(test)]
mod advice10_6_stream_gc_tests {
    use super::*;
    use huiyu_gui_graphics::render::{StreamHandle, StreamSurface};
    use std::sync::Mutex;

    fn surface(id: Option<&str>, children: Vec<Component>) -> Component {
        let mut c = Component::new("Surface".to_string());
        if let Some(i) = id {
            c.attributes.insert("id".to_string(), AttrValue::String(i.to_string()));
        }
        c.children = children;
        c
    }
    fn wrap(tag: &str, kids: Vec<Component>) -> Component {
        let mut c = Component::new(tag.to_string());
        c.children = kids;
        c
    }
    fn names(v: &[&str]) -> HashSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// 名单收集：只认 `Surface` 上字面声明的 `id:`；其它 tag、其它形态、空串一概不收。
    #[test]
    fn host_names_come_only_from_literal_surface_ids() {
        let mut bound_surface = Component::new("Surface".to_string());
        bound_surface.attributes.insert("id".to_string(), AttrValue::Interpolation("name".to_string()));
        let named_label = {
            let mut l = Component::new("Label".to_string());
            l.attributes.insert("id".to_string(), AttrValue::String("not_a_surface".to_string()));
            l
        };
        let tree = vec![
            surface(Some("player"), vec![surface(Some("pip"), vec![])]),
            surface(None, vec![]),
            surface(Some(""), vec![]),
            bound_surface,
            named_label,
        ];
        let mut out = HashSet::new();
        WidgetFactory::collect_hosted_surface_ids(&tree, &mut out);
        assert_eq!(out, names(&["player", "pip"]), "只收字面声明的曲面宿主名（含后代层）");
    }

    /// 名单必须穿过所有「宿主自持子件不进主注册表」的形态：浮层 / Splitter / Tab / Repeater 模板母版 /
    /// `hidden` 子树。这正是取组件树而不是取件表的意义——只扫注册表会把这几类**活层**误判成孤儿。
    #[test]
    fn host_names_cover_overlay_splitter_tab_and_template_subtrees() {
        let mut hidden = surface(Some("hidden_cam"), vec![]);
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        let tree = vec![
            wrap("Dialog", vec![surface(Some("dlg_cam"), vec![])]),
            wrap("Splitter", vec![wrap("Box", vec![surface(Some("split_cell"), vec![])])]),
            wrap("Tab", vec![wrap("TabPage", vec![surface(Some("tab_movie"), vec![])])]),
            wrap("Repeater", vec![surface(Some("tmpl_surface"), vec![])]),
            wrap("VLayout", vec![hidden]),
        ];
        let mut out = HashSet::new();
        WidgetFactory::collect_hosted_surface_ids(&tree, &mut out);
        assert_eq!(
            out,
            names(&["dlg_cam", "split_cell", "tab_movie", "tmpl_surface", "hidden_cam"]),
            "隐藏子树里的宿主名也保留：宁保守不漏摘，也不误杀活层"
        );
    }

    /// 归还计划：在册的一律不动，不在册的才摘。
    #[test]
    fn plan_releases_only_layers_without_a_host() {
        let plan = WidgetFactory::plan_stream_layer_release(&strs(&["a", "b", "c"]), Some(&names(&["a", "c"])));
        assert_eq!(plan, strs(&["b"]));
    }

    /// 名单拿不全（`VIEW_REGISTRY` 被写锁占用）⇒ 一个也不归还：误杀活层的代价远高于晚一轮回收。
    #[test]
    fn plan_releases_nothing_when_the_host_list_is_incomplete() {
        assert!(WidgetFactory::plan_stream_layer_release(&strs(&["a", "b"]), None).is_empty());
    }

    /// 空串层名不参与回收：`Surface` 挂接前就卡 `!id.is_empty()`，正常路径登记不出空名；
    /// 真出现即应用自管的层，不该由框架顺手摘掉。
    #[test]
    fn plan_never_touches_the_empty_layer_name() {
        let plan = WidgetFactory::plan_stream_layer_release(&strs(&["", "orphan"]), Some(&names(&[])));
        assert_eq!(plan, strs(&["orphan"]));
    }

    /// 假呈现面：只为断言「哪些名字真的被送到了 `drop_layer`」。
    #[derive(Default)]
    struct FakeHub {
        layers: Mutex<Vec<String>>,
        dropped: Mutex<Vec<String>>,
    }
    struct FakeHandle;
    impl StreamHandle for FakeHandle {
        fn push_frame(&self, rgba: &[u8], width: u32, height: u32) -> bool {
            let _ = (rgba, width, height);
            true
        }
        fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
        fn seq(&self) -> u64 {
            0
        }
    }
    impl StreamSurface for FakeHub {
        fn acquire_layer(&self, id: &str, _below_ui: bool) -> Option<Arc<dyn StreamHandle>> {
            self.layers.lock().unwrap().push(id.to_string());
            Some(Arc::new(FakeHandle))
        }
        fn drop_layer(&self, id: &str) {
            let mut ls = self.layers.lock().unwrap();
            if let Some(p) = ls.iter().position(|l| l == id) {
                ls.remove(p);
            }
            self.dropped.lock().unwrap().push(id.to_string());
        }
        fn layer_ids(&self) -> Vec<String> {
            self.layers.lock().unwrap().clone()
        }
    }

    /// 归还循环逐项送 `drop_layer`，且只动计划里的名字（在册层必须原样留着）。
    #[test]
    fn release_loop_returns_exactly_the_planned_ids() {
        let hub = FakeHub::default();
        hub.acquire_layer("live", false);
        hub.acquire_layer("orphan", false);
        let plan = WidgetFactory::plan_stream_layer_release(&hub.layer_ids(), Some(&names(&["live"])));
        assert_eq!(WidgetFactory::release_stream_layers(&hub, &plan), 1);
        assert_eq!(hub.dropped.lock().unwrap().as_slice(), ["orphan".to_string()]);
        assert_eq!(hub.layer_ids(), strs(&["live"]), "在册层不得被顺带摘掉");
    }

    /// `advice §10.12` 两头清的呈现面半边不得回退：`release_stream_layers` 对计划里的**每一个** id
    /// 都仍走一次 `hub.drop_layer`（§10.6 名额释放主干保留），同时新增的 widget 侧
    /// `detach_surface_stream` 在 headless（无登记表命中）下必须安全 no-op、不 panic、不改归还计数。
    #[test]
    fn release_routes_every_id_to_drop_layer_without_regressing_10_6() {
        let hub = FakeHub::default();
        hub.acquire_layer("live", false);
        hub.acquire_layer("o1", false);
        hub.acquire_layer("o2", false);
        let plan = WidgetFactory::plan_stream_layer_release(&hub.layer_ids(), Some(&names(&["live"])));
        assert_eq!(plan, strs(&["o1", "o2"]), "计划只含无宿主的孤儿");
        assert_eq!(WidgetFactory::release_stream_layers(&hub, &plan), 2, "返回值仍是归还计数");
        assert_eq!(
            hub.dropped.lock().unwrap().as_slice(),
            ["o1".to_string(), "o2".to_string()],
            "每个孤儿都必须送到 drop_layer（§10.6 主干）"
        );
        assert_eq!(hub.layer_ids(), strs(&["live"]), "在册层不得被顺带摘掉");
    }

    /// 让路兜底：headless（应用未起）与「窗口 id 查无此窗」都必须静默返 0，既不 panic 也不 park；
    /// 即便持着 `VIEW_REGISTRY` 写锁也一样——本函数只在改树收尾处跑，绝不允许把泵挂在锁上。
    #[test]
    fn release_is_silent_and_never_blocks_without_a_window() {
        let write = VIEW_REGISTRY.write().unwrap();
        assert_eq!(WidgetFactory::release_orphan_stream_layers(None), 0);
        assert_eq!(WidgetFactory::release_orphan_stream_layers(Some(u64::MAX)), 0);
        drop(write);
    }
}
/// 四端建窗首帧 Repeater 展开回归（启动首页 `ui/ac/launcher` 真机空白根因）。
#[cfg(test)]
mod start_view_repeater_registration_tests {
    use super::*;
    use crate::component::widget::list::ListItemData;
    use crate::ui::view::View;

    struct CardsView;
    #[async_trait::async_trait]
    impl CallbackHandler for CardsView {}

    impl View for CardsView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__test_start_view_repeater" }
        fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            (name == "cards").then(|| vec![
                Box::new("甲".to_string()) as Box<dyn ListItemData>,
                Box::new("乙".to_string()) as Box<dyn ListItemData>,
                Box::new("丙".to_string()) as Box<dyn ListItemData>,
            ])
        }
    }

    fn labels(nodes: &[Component], out: &mut Vec<String>) {
        for n in nodes {
            if n.tag == "Label"
                && let Some(AttrValue::String(s)) = n.attributes.get("text") {
                    out.push(s.clone());
                }
            labels(&n.children, out);
        }
    }

    #[tokio::test]
    async fn registration_expands_repeater_on_first_frame() {
        let dsl = "VLayout { width: 300px height: 200px Repeater { model: {{cards}} Label { text: {{value}} width: match_parent height: 20px } } }";
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 300, 200);
        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(Box::new(CardsView) as Box<dyn View>));
        let view_id = WidgetFactory::register_view_with_components_and_view_ref(
            "StartViewRepeaterProbe".into(),
            "ui/__test_start_view_repeater".into(),
            components,
            layouts,
            Some(view_ref),
        ).await;

        let tree = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().components.clone();
        let mut texts = Vec::new();
        labels(&tree, &mut texts);
        assert_eq!(texts, ["甲", "乙", "丙"], "建窗首帧必须把委托模板按数据展开并烘值");
        WidgetFactory::unregister_view(view_id).await;
    }
}
#[cfg(test)]
mod expr_style_token_tests {
    use super::*;

    /// 运行期 `{{}}` 条件表达式返回 `var(--token)` 时须按当前 token 表展开，
    /// 否则 `set_widget_attr` 收到字面量 `var(--x)`，卡片 hover/active 看起来不变色。
    #[test]
    fn dynamic_binding_expr_expands_var_token() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved = crate::ui::style_sheet::style_tokens();
        let mut tokens = saved.clone();
        tokens.insert("__binding_expr_probe".into(), "#2f6fed".into());
        crate::ui::style_sheet::set_style_tokens(tokens);
        assert_eq!(
            WidgetFactory::resolve_expr_style_tokens("var(--__binding_expr_probe)"),
            "#2f6fed"
        );
        assert_eq!(
            WidgetFactory::resolve_expr_style_tokens("var(--__binding_expr_probe), #ffffff"),
            "#2f6fed,#ffffff"
        );
        assert_eq!(WidgetFactory::resolve_expr_style_tokens("按钮 Button"), "按钮 Button");
        crate::ui::style_sheet::set_style_tokens(saved);
    }
}
/// `Repeater` 与 `Case/When/Else` 互相内嵌、以及内嵌任意已登记组件时的兼容性校验。
#[cfg(test)]
mod nesting_compatibility_tests {
    use super::*;
    use crate::component::widget::list::ListItemData;
    use crate::ui::view::View;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct NestingView { show: Arc<AtomicBool>, rows: &'static [&'static str] }
    impl CallbackHandler for NestingView {}
    impl View for NestingView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__nesting_probe" }
        fn get_field(&self, name: &str) -> Option<String> {
            (name == "show").then(|| self.show.load(Ordering::SeqCst).to_string())
        }
        fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            (name == "rows").then(|| self.rows.iter().map(|s| Box::new(s.to_string()) as Box<dyn ListItemData>).collect())
        }
    }

    const CASE_DIRECT_REPEATER_DSL: &str = r#"VLayout { width: 300px height: 200px
        Case {
            When { condition: {{show}}
                Repeater { model: {{rows}} Label { text: {{value}} width: match_parent height: 20px } }
            }
            Else { Label { text: "ELSE_ONLY" width: match_parent height: 20px } }
        }
    }"#;

    async fn register_case_direct_repeater(show: bool) -> (ViewId, Arc<AtomicBool>) {
        let flag = Arc::new(AtomicBool::new(show));
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(CASE_DIRECT_REPEATER_DSL);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 300, 200);
        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(Box::new(NestingView {
            show: flag.clone(), rows: &["甲", "乙"],
        }) as Box<dyn View>));
        let view_id = WidgetFactory::register_view_with_components_and_view_ref(
            "NestingCaseRepeater".into(), "ui/__nesting_probe".into(), components, layouts, Some(view_ref),
        ).await;
        (view_id, flag)
    }

    fn collect_labels(nodes: &[Component], out: &mut Vec<String>) {
        for n in nodes {
            if huiyu_gui_ui::tree::locate::is_hidden_component(n) {
                continue;
            }
            if n.tag == "Label"
                && let Some(AttrValue::String(s)) = n.attributes.get("text") {
                    out.push(s.clone());
                }
            collect_labels(&n.children, out);
        }
    }

    fn visible_labels(view_id: ViewId) -> Vec<String> {
        let tree = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().components.clone();
        let mut labels = Vec::new();
        collect_labels(&tree, &mut labels);
        labels
    }

    /// 全量已登记组件在 `Case/When/Else` 分支与 `Repeater` 模板中均可解析且不丢节点。
    #[test]
    fn every_registered_tag_parses_inside_case_and_repeater() {
        let structural = ["Case", "When", "Else", "Style", "Action", "VisualState", "VisualStateTransition", "ImplicitAnimation"];
        for tag in crate::catalog::registered_tags() {
            if structural.contains(&tag) { continue; }
            let case_dsl = format!(
                "VLayout {{ Case {{ When {{ condition: {{{{flag}}}} {} {{}} }} Else {{ {} {{}} }} }} }}",
                tag, tag
            );
            let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(&case_dsl);
            assert_eq!(comps[0].children.len(), 2, "Case 折叠后 {tag} 分支节点不应丢失");
            assert_eq!(comps[0].children[0].tag, tag);
            assert_eq!(comps[0].children[1].tag, tag);
            assert!(comps[0].children[0].attributes.contains_key("hidden"));
            assert!(comps[0].children[1].attributes.contains_key("hidden"));

            let rep_dsl = format!("VLayout {{ Repeater {{ model: {{{{rows}}}} {} {{}} }} }}", tag);
            let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(&rep_dsl);
            assert_eq!(comps[0].children[0].children.len(), 1, "Repeater 模板内 {tag} 不应丢失");
            assert_eq!(comps[0].children[0].children[0].tag, tag);
        }
    }

    /// `Case` 分支**直接**内嵌 `Repeater`：条件不成立时展开项必须随锚点一起隐藏。
    #[tokio::test]
    async fn case_branch_direct_repeater_hidden_when_condition_false() {
        let (view_id, _) = register_case_direct_repeater(false).await;
        assert_eq!(visible_labels(view_id), ["ELSE_ONLY"], "show=false 时 Repeater 展开项不得显示");
        WidgetFactory::unregister_view(view_id).await;
    }

    /// `Case` 分支直接内嵌 `Repeater`：条件成立时展开项正常显示，Else 分支隐藏。
    #[tokio::test]
    async fn case_branch_direct_repeater_visible_when_condition_true() {
        let (view_id, _) = register_case_direct_repeater(true).await;
        assert_eq!(visible_labels(view_id), ["甲", "乙"], "show=true 时应只显示 Repeater 展开项");
        WidgetFactory::unregister_view(view_id).await;
    }

    /// `Case` 分支直接内嵌 `Repeater`：视图字段翻转后展开项显隐随条件切换。
    #[tokio::test]
    async fn case_direct_repeater_follows_view_field_toggle() {
        let (view_id, flag) = register_case_direct_repeater(false).await;
        assert_eq!(visible_labels(view_id), ["ELSE_ONLY"]);
        flag.store(true, Ordering::SeqCst);
        WidgetFactory::sync_view_data_for(view_id, &["show".into()]).await;
        WidgetFactory::apply_layout_bindings(view_id).await;
        assert_eq!(visible_labels(view_id), ["甲", "乙"], "show 翻转为 true 后 Repeater 展开项应显示");
        flag.store(false, Ordering::SeqCst);
        WidgetFactory::sync_view_data_for(view_id, &["show".into()]).await;
        WidgetFactory::apply_layout_bindings(view_id).await;
        assert_eq!(visible_labels(view_id), ["ELSE_ONLY"], "show 翻回 false 后 Repeater 展开项应重新隐藏");
        WidgetFactory::unregister_view(view_id).await;
    }

    struct RichRow { name: &'static str, done: bool, tags: &'static [&'static str] }
    impl ListItemData for RichRow {
        fn get_value(&self, field: &str) -> Option<String> {
            match field {
                "name" => Some(self.name.to_string()),
                "done" => Some(self.done.to_string()),
                _ => None,
            }
        }
        fn display_value(&self) -> String { self.name.to_string() }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.name.to_string()) }
        fn clone_box(&self) -> Box<dyn ListItemData> {
            Box::new(RichRow { name: self.name, done: self.done, tags: self.tags })
        }
        fn get_field_items(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            (name == "tags").then(|| self.tags.iter().map(|s| Box::new(s.to_string()) as Box<dyn ListItemData>).collect())
        }
    }

    struct RichView;
    impl CallbackHandler for RichView {}
    impl View for RichView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__nesting_rich" }
        fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            (name == "rows").then(|| vec![
                Box::new(RichRow { name: "A", done: true, tags: &["a1", "a2"] }) as Box<dyn ListItemData>,
                Box::new(RichRow { name: "B", done: false, tags: &["b1"] }) as Box<dyn ListItemData>,
            ])
        }
    }

    /// `Repeater` 模板内嵌任意组件 + `Case/When/Else` + 嵌套 `Repeater`，
    /// 真实展开后行作用域互斥分支、内层 Repeater 与 `@click` 回调均须生效。
    #[tokio::test]
    #[allow(clippy::await_holding_lock)] // 测试同步断言后即 drop 读锁
    async fn repeater_template_embeds_case_nested_repeater_and_arbitrary_widgets() {
        let dsl = r#"VLayout { width: 400px height: 600px
            Repeater { model: {{rows}}
                VLayout { width: match_parent height: wrap_content
                    Button { text: {{name}} @click: "on_row_click" width: 100px height: 30px }
                    Input { text: {{name}} width: 100px height: 30px }
                    Select { width: 100px height: 30px }
                    Slider { width: 100px height: 20px }
                    ScrollView { width: match_parent height: 60px Label { text: `滚动 {{name}}` } }
                    Case {
                        When { condition: {{done}} Label { text: "DONE" width: 100px height: 20px } }
                        Else { Label { text: "UNDONE" width: 100px height: 20px } }
                    }
                    Case {
                        When { condition: {{done}}
                            Repeater { model: {{tags}} Label { text: {{value}} width: 100px height: 20px } }
                        }
                    }
                }
            }
        }"#;
        let components = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, 400, 600);
        let view_ref: ViewRef = Arc::new(tokio::sync::Mutex::new(Box::new(RichView) as Box<dyn View>));
        let view_id = WidgetFactory::register_view_with_components_and_view_ref(
            "NestingRichRepeater".into(), "ui/__nesting_rich".into(), components, layouts, Some(view_ref),
        ).await;
        let tree = VIEW_REGISTRY.read().unwrap().get(view_id).unwrap().components.clone();
        let mut labels = Vec::new();
        collect_labels(&tree, &mut labels);
        assert!(labels.contains(&"DONE".to_string()), "A 行 done=true 应显示 DONE");
        assert!(labels.contains(&"UNDONE".to_string()), "B 行 done=false 应显示 UNDONE");
        assert!(labels.contains(&"a1".to_string()) && labels.contains(&"a2".to_string()),
            "A 行内层 Repeater 应展开 tags，实际: {labels:?}");
        assert!(!labels.contains(&"b1".to_string()), "B 行 done=false 时内层 Repeater 不得展开");
        let view_info = VIEW_REGISTRY.read().unwrap();
        let handlers = &view_info.get(view_id).unwrap().callback_handlers;
        assert!(handlers.values().any(|h| h == "on_row_click"), "模板内 Button 的 @click 须登记到回调表");
        drop(view_info);
        WidgetFactory::unregister_view(view_id).await;
    }

    /// `Case/When` 分支内嵌任意组件（含 `ScrollView` / `Tab` 等宿主自持子件组件）时，
    /// 折叠出的 `hidden` 须全部进 `layout_bindings`，`@click` / `options` 绑定不丢。
    #[test]
    fn case_branch_hosts_arbitrary_widgets_and_routes_hidden_bindings() {
        let dsl = r#"VLayout { width: 400px height: 400px
            Case {
                When { condition: {{mode == 0}}
                    Button { text: "A" @click: "on_a" width: 80px height: 30px }
                    Input { text: {{name}} width: 80px height: 30px }
                    Select { options: {{opts}} width: 80px height: 30px }
                    Slider { width: 80px height: 20px }
                    Checkbox { text: "C" width: 80px height: 20px }
                    ScrollView { width: 200px height: 100px
                        Case { When { condition: {{mode == 0}} Label { text: "IN_SV" width: 80px height: 20px } } }
                    }
                    Tab { width: 200px height: 100px TabPage { title: "T" Label { text: "IN_TAB" } } }
                }
                Else { Label { text: "OTHER" width: 80px height: 20px } }
            }
        }"#;
        let comps = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&comps, 400, 400);
        let mut registry = WidgetRegistry::new();
        let mut callback_handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut bindings: HashMap<String, u64> = HashMap::new();
        let mut reverse_bindings: HashMap<u64, String> = HashMap::new();
        let mut options_bindings: Vec<(String, u64)> = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &comps, layout_results: &layouts, registry: &mut registry, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 1.0, bg_map: &HashMap::new(), parent_id: None });
        assert_eq!(comps[0].children.len(), 8, "Case 折叠后所有分支子节点应平铺保留");
        for child in &comps[0].children {
            assert!(
                layout_bindings.get(&child.id).is_some_and(|v| v.iter().any(|(k, _)| k == "hidden")),
                "分支子节点 {} 的 hidden 应登记进 layout_bindings",
                child.tag
            );
        }
        let sv_inner_hidden = comps[0].children[5].children[0].id;
        assert!(
            layout_bindings.get(&sv_inner_hidden).is_some_and(|v| v.iter().any(|(k, _)| k == "hidden")),
            "ScrollView 内层 Case 折叠出的 hidden 也应进 layout_bindings"
        );
        assert!(callback_handlers.values().any(|h| h == "on_a"));
        assert!(options_bindings.iter().any(|(f, _)| f == "opts"));
    }
}
/// advice §15 / §20：派发入口自动补全 Repeater 行上下文与 Tree 落点节点 key。
#[cfg(test)]
mod advice_event_context_tests {
    use super::*;
    use crate::component::widget::Widget;
    use crate::component::widget::list::ListItemData;
    use crate::component::widget::tree::TreeItemData;

    #[derive(Clone)]
    struct Row(String);
    impl ListItemData for Row {
        fn display_value(&self) -> String { self.0.clone() }
        fn get_value(&self, f: &str) -> Option<String> { (f == "key" || f == "id").then(|| self.0.clone()) }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
        fn clone_box(&self) -> Box<dyn ListItemData> { Box::new(self.clone()) }
    }
    impl TreeItemData for Row {
        fn key(&self) -> String { self.0.clone() }
        fn display_value(&self) -> String { self.0.clone() }
        fn get_value(&self, f: &str) -> Option<String> { (f == "key" || f == "id").then(|| self.0.clone()) }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
        fn clone_box(&self) -> Box<dyn TreeItemData> { Box::new(self.clone()) }
        fn children(&self) -> Vec<Box<dyn TreeItemData>> { Vec::new() }
    }

    fn next_vid() -> ViewId {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xAD01CE);
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    #[test]
    fn repeater_event_carries_row_key_index_and_data() {
        let vid = next_vid();
        let mut vi = ViewInfo::new(
            vid, "AdviceEventView".into(), "ui/__advice_event".into(),
            Vec::new(), Vec::new(), Arc::new(std::sync::Mutex::new(WidgetRegistry::new())),
        );
        vi.repeater_item_index.insert(42, (100, 1));
        vi.repeater_items.insert(100, vec![Arc::new(Row("k0".into())), Arc::new(Row("k1".into()))]);
        VIEW_REGISTRY.write().unwrap().register(vi);

        let mut ev = Event::new(EventType::Click, 42);
        WidgetFactory::enrich_event_context(vid, &mut ev);
        assert_eq!(ev.repeater_item_key.as_deref(), Some("k1"));
        assert_eq!(ev.repeater_item_index, Some(1));
        assert_eq!(ev.repeater_item_data.as_ref().and_then(|d| d.downcast_ref::<Row>()).map(|r| r.0.as_str()), Some("k1"));
        VIEW_REGISTRY.write().unwrap().unregister(vid);
    }

    #[test]
    fn pointer_event_carries_tree_node_key_and_data() {
        let vid = next_vid();
        let mut reg = WidgetRegistry::new();
        let mut tree = crate::component::widget::tree::Tree::new(10.0, 20.0, 200.0, 90.0);
        tree.set_data(vec![Row("node-a".into()), Row("node-b".into())]);
        reg.insert(7, Arc::new(std::sync::Mutex::new(Box::new(tree) as Box<dyn Widget>)));
        let vi = ViewInfo::new(
            vid, "AdviceTreeView".into(), "ui/__advice_tree".into(),
            Vec::new(), Vec::new(), Arc::new(std::sync::Mutex::new(reg)),
        );
        VIEW_REGISTRY.write().unwrap().register(vi);

        let mut ev = Event::new(EventType::ContextMenu, 7).with_pointer_pos(30.0, 55.0);
        WidgetFactory::enrich_event_context(vid, &mut ev);
        assert_eq!(ev.target_node_key.as_deref(), Some("node-b"), "row_height=30，y=55 落在第 1 行（node-b）");
        assert_eq!(ev.target_node_data.as_ref().and_then(|d| d.downcast_ref::<Row>()).map(|r| r.0.as_str()), Some("node-b"));
        VIEW_REGISTRY.write().unwrap().unregister(vid);
    }
}
#[cfg(test)]
mod scalar_tree_root_sync_tests {
    use super::*;
    use crate::component::widget::tree::{AnyTreeItemData, Tree, TreeItemData};

    struct ScalarTreeView;

    impl View for ScalarTreeView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__scalar_tree_root" }
        fn get_field(&self, name: &str) -> Option<String> {
            (name == "tree_data").then(|| "root".to_string())
        }
        fn get_field_as_tree_items(&self, name: &str) -> Option<Vec<Box<dyn TreeItemData>>> {
            if name != "tree_data" { return None; }
            let any: Box<dyn std::any::Any + Send + Sync> = Box::new("root".to_string());
            Some(vec![Box::new(AnyTreeItemData::new(any))])
        }
    }

    #[async_trait::async_trait]
    impl CallbackHandler for ScalarTreeView {
        async fn handle_callback(&mut self, _handler_name: &str, _event: &Event) {}
    }

    /// 真机回归（example `ac/list_tree`）：`data: {{tree_data}}` 绑定单根 `AcTreeData`，
    /// 它同时是标量字段（`get_field` 为 Some）与 Tree 根数据（`get_field_as_tree_items` 为 Some）。
    /// 首次 `sync_view_data` 的 Select.options 标量诊断分支不得短路拦截，否则三棵 Tree 首次进页恒空，
    /// 只有后续 RE-SYNC 才补回数据。
    #[tokio::test]
    async fn scalar_tree_root_syncs_on_first_sync_view_data() {
        let mut tree_comp = Component::new("Tree".to_string());
        tree_comp.id = 301;
        tree_comp.attributes.insert("data".into(), AttrValue::Interpolation("tree_data".into()));
        let mut root = Component::new("VLayout".to_string());
        root.id = 300;
        root.children.push(tree_comp);

        let layouts = vec![LayoutResult {
            id: 300, name: "VLayout".into(), x: 0.0, y: 0.0, width: 400.0, height: 200.0,
            children: vec![LayoutResult {
                id: 301, name: "Tree".into(), x: 0.0, y: 0.0, width: 400.0, height: 200.0,
                children: Vec::new(),
            }],
        }];
        let mut registry = WidgetRegistry::new();
        let mut handlers: HashMap<(u64, EventType), String> = HashMap::new();
        let mut fields: HashMap<String, u64> = HashMap::new();
        let mut reverse: HashMap<u64, String> = HashMap::new();
        let mut options: Vec<(String, u64)> = Vec::new();
        let mut attr: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        WidgetFactory::build_widgets_recursive(BuildWidgetsRecursiveArgs {
            components: &[root.clone()], layout_results: &layouts, registry: &mut registry,
            callback_handlers: &mut handlers, bindings: &mut fields, reverse_bindings: &mut reverse,
            options_bindings: &mut options, attr_bindings: &mut attr, layout_bindings: &mut layout,
            dpi: 1.0, bg_map: &HashMap::new(), parent_id: None,
        });
        assert!(options.iter().any(|(f, id)| f == "tree_data" && *id == 301), "Tree.data 应登记进 options_bindings");

        let vid = next_test_view_id();
        let view_ref: ViewRef = std::sync::Arc::new(tokio::sync::Mutex::new(
            Box::new(ScalarTreeView) as Box<dyn View>
        ));
        let info = ViewInfo::new(vid, "ScalarTreeView".into(), "ui/__scalar_tree_root".into(),
            vec![root], layouts, std::sync::Arc::new(std::sync::Mutex::new(registry)))
            .with_view_data(Some(view_ref), handlers, fields, options, attr);
        VIEW_REGISTRY.write().unwrap().register(info);

        WidgetFactory::sync_view_data(vid).await;
        let reg = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        let ptr = reg.lock().unwrap().get_any(301).map(|(p, _)| p).expect("Tree widget 应在");
        let w = ptr.lock().unwrap();
        assert_eq!(w.as_any().downcast_ref::<Tree>().expect("应为 Tree").root_count(), 1,
            "首次 sync_view_data 即应注入单根 Tree 数据，不得被标量诊断短路");
        drop(w);
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(vid);
    }
}
#[cfg(test)]
mod advice31_startup_orphan_lifecycle_tests {
    use super::*;
    use crate::component::widget::tab::{TabControl, TabDynamicPage};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    static ON_CREATE_CALLS: AtomicU64 = AtomicU64::new(0);
    static ON_CREATE_HIT_TAB: AtomicBool = AtomicBool::new(false);

    struct StartupTabSeedView;

    #[async_trait::async_trait]
    impl View for StartupTabSeedView {
        fn get_ui_content(&self) -> &str {
            "Window { title: \"StartupTest\" width: 400px height: 300px }"
        }
        fn get_ui_name(&self) -> &str { "ui/__advice31_startup_seed" }
        async fn on_create(&mut self) {
            ON_CREATE_CALLS.fetch_add(1, Ordering::SeqCst);
            let hit = crate::common::global_api::with_tab_by_id("startup_tab", |tab| {
                tab.set_pages_from_data(vec![TabDynamicPage {
                    title: "注入页".into(),
                    type_key: String::new(),
                    vars: [("method".into(), "GET".into())].into(),
                }]);
            });
            ON_CREATE_HIT_TAB.store(hit, Ordering::SeqCst);
        }
    }

    #[async_trait::async_trait]
    impl CallbackHandler for StartupTabSeedView {
        async fn handle_callback(&mut self, _handler_name: &str, _event: &Event) {}
    }

    fn tab_component() -> Component {
        let mut tab = Component::new("Tab".to_string());
        tab.id = 401;
        tab.attributes.insert("id".into(), AttrValue::String("startup_tab".into()));
        let mut page = Component::new("TabPage".to_string());
        page.attributes.insert("title".into(), AttrValue::String("A".into()));
        tab.children.push(page);
        let mut root = Component::new("Window".to_string());
        root.id = 400;
        root.children.push(tab);
        root
    }

    fn tab_layouts() -> Vec<LayoutResult> {
        vec![LayoutResult {
            id: 400, name: "Window".into(), x: 0.0, y: 0.0, width: 400.0, height: 300.0,
            children: vec![LayoutResult {
                id: 401, name: "Tab".into(), x: 0.0, y: 0.0, width: 400.0, height: 300.0,
                children: Vec::new(),
            }],
        }]
    }

    /// 真机启动链路回归（desktop/android/ios/web 四端同源）：
    /// `register_startup_orphan_view` 不得在即将销毁的孤儿树上执行 `on_create`；
    /// `remove_orphan_view` 后以同一 `ViewRef` 登记最终窗口视图时，`on_create` 恰好执行一次，
    /// 且其中的 `with_tab_by_id` 命中**存活的窗口注册表**（Tab 动态页与 header_vars 不丢）。
    #[tokio::test]
    async fn on_create_deferred_to_final_window_view_hits_surviving_registry() {
        ON_CREATE_CALLS.store(0, Ordering::SeqCst);
        ON_CREATE_HIT_TAB.store(false, Ordering::SeqCst);

        let orphan_id = WidgetFactory::register_startup_orphan_view(Box::new(StartupTabSeedView)).await;
        assert_eq!(ON_CREATE_CALLS.load(Ordering::SeqCst), 0, "孤儿注册不得调用 on_create");

        let shared_view_ref = WidgetFactory::get_view_ref(orphan_id).expect("孤儿 ViewRef 应可取");
        WidgetFactory::remove_orphan_view(orphan_id);

        let final_id = WidgetFactory::register_view_with_components_and_view_ref(
            "StartupWindow".into(),
            "ui/__advice31_startup_seed".into(),
            vec![tab_component()],
            tab_layouts(),
            Some(shared_view_ref),
        ).await;

        assert_eq!(ON_CREATE_CALLS.load(Ordering::SeqCst), 1, "on_create 应恰好执行一次");
        assert!(ON_CREATE_HIT_TAB.load(Ordering::SeqCst), "on_create 的命令式调用须命中窗口视图的 Tab");

        let reg = WidgetFactory::get_widget_registry_sync(final_id).expect("最终窗口注册表应存在");
        let ptr = reg.lock().unwrap().get_any(401).map(|(p, _)| p).expect("Tab widget 应在");
        {
            let w = ptr.lock().unwrap();
            let tab = w.as_any().downcast_ref::<TabControl>().expect("应为 TabControl");
            assert_eq!(tab.get_page_count(), 1, "窗口视图应持有 on_create 注入的动态页");
            assert_eq!(tab.page_header_vars(0).unwrap().get("method").map(String::as_str), Some("GET"));
        }
        VIEW_REGISTRY.write().unwrap().unregister(final_id);
    }
}
#[cfg(test)]
mod advice33_tab_declarative_pages_tests {
    use super::*;
    use crate::component::widget::list::{FieldGettable, ListItemData};
    use crate::component::widget::tab::TabControl;

    #[derive(Clone)]
    struct ReqTabRow {
        title: String,
        method: String,
        dirty: i32,
    }

    impl FieldGettable for ReqTabRow {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "title" => Some(huiyu_gui_common::Value::String(self.title.clone())),
                "method" => Some(huiyu_gui_common::Value::String(self.method.clone())),
                "dirty" => Some(huiyu_gui_common::Value::I32(self.dirty)),
                _ => None,
            }
        }
        fn get_field_names(&self) -> Vec<String> {
            vec!["title".into(), "method".into(), "dirty".into()]
        }
    }

    struct TabPagesView {
        open_tabs: Vec<ReqTabRow>,
    }

    #[async_trait::async_trait]
    impl View for TabPagesView {
        fn get_ui_content(&self) -> &str { "" }
        fn get_ui_name(&self) -> &str { "ui/__advice33_tab_pages" }
        fn as_any(&self) -> Option<&dyn std::any::Any> { Some(self) }
        fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> { Some(self) }
        fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
            if name != "open_tabs" { return None; }
            Some(self.open_tabs.iter().cloned()
                .map(|r| Box::new(r) as Box<dyn ListItemData>).collect())
        }
    }

    #[async_trait::async_trait]
    impl CallbackHandler for TabPagesView {
        async fn handle_callback(&mut self, _handler_name: &str, _event: &Event) {}
    }

    fn tab_pages_ui() -> Component {
        let mut tab = Component::new("Tab".to_string());
        tab.id = 501;
        tab.attributes.insert("id".into(), AttrValue::String("req_tab_strip".into()));
        tab.attributes.insert("pages".into(), AttrValue::Interpolation("open_tabs".into()));
        let mut item_layout = Component::new("TabItemLayout".to_string());
        let mut row = Component::new("HLayout".to_string());
        let mut method = Component::new("Label".to_string());
        method.attributes.insert("text".into(), AttrValue::Interpolation("method".into()));
        let mut dot = Component::new("Label".to_string());
        dot.attributes.insert("text".into(), AttrValue::String("●".into()));
        dot.attributes.insert("hidden".into(), AttrValue::Expression("dirty == 0".into()));
        row.children.push(method);
        row.children.push(dot);
        item_layout.children.push(row);
        tab.children.push(item_layout);

        let mut root = Component::new("Window".to_string());
        root.id = 500;
        root.children.push(tab);
        root
    }

    fn row(title: &str, method: &str, dirty: i32) -> ReqTabRow {
        ReqTabRow { title: title.into(), method: method.into(), dirty }
    }

    /// 声明式 `pages: {{open_tabs}}` 首屏回灌 + 后续模型变更重灌：
    /// 每页 `header_vars` 含标题与模型标量字段；模型列表变化时页集合同步更新并保留选中页。
    #[tokio::test]
    async fn declarative_pages_drive_tab_pages_and_header_vars() {
        let vr: ViewRef = Arc::new(AsyncMutex::new(Box::new(TabPagesView {
            open_tabs: vec![row("GET /users", "GET", 1), row("POST /orders", "POST", 0)],
        }) as Box<dyn View>));
        let root = tab_pages_ui();
        let layouts = huiyu_gui_ui::tree::locate::locate(&[root.clone()]);
        let vid = WidgetFactory::register_view_with_components_and_view_ref(
            "DeclarativeTab".into(),
            "ui/__advice33_tab_pages".into(),
            vec![root],
            layouts,
            Some(vr.clone()),
        ).await;

        let reg = WidgetFactory::get_widget_registry_sync(vid).expect("注册表应在");
        let ptr = reg.lock().unwrap().get_any(501).map(|(p, _)| p).expect("Tab widget 应在");
        {
            let bindings = VIEW_REGISTRY.read().unwrap().get(vid).unwrap().options_bindings.clone();
            assert!(bindings.iter().any(|(f, id)| f == "open_tabs" && *id == 501),
                "pages: {{{{open_tabs}}}} 应登记进 options_bindings，实得 {:?}", bindings);
            let w = ptr.lock().unwrap();
            let tab = w.as_any().downcast_ref::<TabControl>().expect("应为 TabControl");
            assert_eq!(tab.get_page_count(), 2, "首屏应按 open_tabs 建出 2 页");
            assert_eq!(tab.page_header_vars(0).unwrap().get("method").map(String::as_str), Some("GET"));
            assert_eq!(tab.page_header_vars(0).unwrap().get("dirty").map(String::as_str), Some("1"));
            assert_eq!(tab.page_header_vars(1).unwrap().get("method").map(String::as_str), Some("POST"));
            assert_eq!(tab.page_header_vars(1).unwrap().get("dirty").map(String::as_str), Some("0"));
        }

        // 追加一页并重推：页集合从唯一权威源重建，且保留当前选中索引
        vr.lock().await.as_any_mut().unwrap().downcast_mut::<TabPagesView>().unwrap()
            .open_tabs.push(row("DELETE /items/1", "DELETE", 0));
        WidgetFactory::sync_view_data(vid).await;
        {
            let w = ptr.lock().unwrap();
            let tab = w.as_any().downcast_ref::<TabControl>().unwrap();
            assert_eq!(tab.get_page_count(), 3, "模型追加后应同步重建为 3 页");
            assert_eq!(tab.page_header_vars(2).unwrap().get("method").map(String::as_str), Some("DELETE"));
        }
        VIEW_REGISTRY.write().unwrap().unregister(vid);
    }
}
#[cfg(test)]
mod advice53_skin_replay_tests {
    use super::*;
    use crate::component::widget::layout::Layout;
    use crate::component::widget::widget_trait::Widget;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::color_style::ColorStyle;
    use huiyu_gui_ui::tree::style::StyleTokens;

    fn bg_of(reg: &WidgetRegistry, id: u64) -> (u8, u8, u8) {
        let ptr = reg.get(id).unwrap();
        let w = ptr.lock().unwrap();
        let layout = w.as_any().downcast_ref::<Layout>().unwrap();
        match layout.background.as_ref().unwrap() {
            ColorStyle::Color(c) => (c.red, c.green, c.blue),
            other => panic!("expected solid color, got {other:?}"),
        }
    }

    /// 默认蓝 → 护眼绿 → 默认蓝：第二次重放仍必须从原始 `var(--panel-bg)` 展开，
    /// 否则 `view.components` 被首次展开值覆盖后，第二次 diff 恒空、活件残留旧皮肤色。
    #[test]
    fn consecutive_skin_changes_replay_from_original_token_refs() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        crate::ui::style_sheet::clear_all();
        let prev_tokens = crate::ui::style_sheet::style_tokens();

        let mut comp = Component::new("VLayout".into());
        comp.attributes.insert("background-color".into(), AttrValue::String("var(--panel-bg)".into()));
        let cid = comp.id;
        let vid = 95301u64;

        let mut blue = StyleTokens::new();
        blue.insert("panel-bg".into(), "#EAF3FF".into());
        crate::ui::style_sheet::set_style_tokens(blue.clone());
        let mut layout = Layout::new(
            crate::component::widget::layout::LayoutType::VLayout, 0.0, 0.0, 100.0, 100.0,
        );
        layout.set_background_style(ColorStyle::Color(Color { red: 234, green: 243, blue: 255, alpha: 255 }));
        let mut reg = WidgetRegistry::new();
        reg.insert(cid, Arc::new(Mutex::new(Box::new(layout) as Box<dyn Widget>)));
        VIEW_REGISTRY.write().unwrap().register(ViewInfo::new(
            vid, "advice53".into(), "ui/__advice53".into(), vec![comp], vec![],
            Arc::new(Mutex::new(reg)),
        ));
        assert_eq!(bg_of(&VIEW_REGISTRY.read().unwrap().get(vid).unwrap().widget_registry.lock().unwrap(), cid), (234, 243, 255));

        let mut green = StyleTokens::new();
        green.insert("panel-bg".into(), "#E8F5E9".into());
        assert!(crate::ui::style_sheet::set_style_tokens(green));
        {
            let views = VIEW_REGISTRY.read().unwrap();
            let vi = views.get(vid).unwrap();
            assert_eq!(
                vi.components[0].attributes.get("background-color").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
                Some("var(--panel-bg)"),
                "样式重放源必须保留原始 token 引用"
            );
            assert_eq!(bg_of(&vi.widget_registry.lock().unwrap(), cid), (232, 245, 233));
        }

        assert!(crate::ui::style_sheet::set_style_tokens(blue));
        {
            let views = VIEW_REGISTRY.read().unwrap();
            let vi = views.get(vid).unwrap();
            assert_eq!(bg_of(&vi.widget_registry.lock().unwrap(), cid), (234, 243, 255),
                "换回默认蓝后活件底色必须同步回退，不得残留护眼绿");
        }

        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(prev_tokens);
        crate::ui::style_sheet::clear_all();
    }
}
/// advice #55：`Style` 的 `[key=value]` 属性选择器随 `{{field}}` 运行期绑定重算。
#[cfg(test)]
mod advice55_attr_selector_tests {
    use super::*;
    use crate::component::widget::label::Label;

    struct StatusView {
        fields: Arc<Mutex<HashMap<String, String>>>,
    }

    #[async_trait]
    impl CallbackHandler for StatusView {}

    #[async_trait]
    impl View for StatusView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "ui/__advice55"
        }
        fn get_field(&self, name: &str) -> Option<String> {
            self.fields.lock().unwrap().get(name).cloned()
        }
    }

    fn label_colors(reg: &WidgetRegistry, id: u64) -> ((u8, u8, u8, u8), Option<(u8, u8, u8, u8)>) {
        use huiyu_gui_ui::style::color_style::ColorStyle;
        let ptr = reg.get(id).unwrap_or_else(|| panic!("widget {id} 未建档"));
        let guard = ptr.lock().unwrap();
        let label = guard.as_any().downcast_ref::<Label>().expect("应为 Label");
        let fg = (label.color.red, label.color.green, label.color.blue, label.color.alpha);
        let bg = label.background_color.as_ref().and_then(|s| match s {
            ColorStyle::Color(c) => Some((c.red, c.green, c.blue, c.alpha)),
            _ => None,
        });
        (fg, bg)
    }

    #[tokio::test]
    async fn runtime_data_attr_binding_recomputes_style_attribute_selector() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();

        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".status-pill" color: "#888888" background-color: "#f0f0f0" }
            Style { selector: ".status-pill[data-status=err]" color: "#F56C6C" background-color: "#fef0f0" }
            HLayout {
                Label { class: "status-pill" data-status: {{data_status}} text: "405" }
                Label { class: "status-pill" data-status: "ok" text: "200" }
            }
        "##);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        assert!(crate::ui::style_sheet::has_attribute_selectors());
        assert!(crate::ui::style_sheet::selector_attr_keys().contains("data-status"));

        let root_id = 9_550_001u64;
        let pill_id = 9_550_002u64;
        let other_id = 9_550_003u64;
        comps[0].id = root_id;
        comps[0].children[0].id = pill_id;
        comps[0].children[1].id = other_id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);

        let fields = Arc::new(Mutex::new(HashMap::from([("data_status".into(), "ok".into())])));
        let view: Box<dyn View> = Box::new(StatusView { fields: fields.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice55".into(), "ui/__advice55".into(), view, comps, layouts,
        ).await;

        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        assert_eq!(label_colors(&reg_arc.lock().unwrap(), pill_id), ((136, 136, 136, 255), Some((240, 240, 240, 255))));

        // 模型切到 err：全量重放后属性选择器须立即生效。
        fields.lock().unwrap().insert("data_status".into(), "err".into());
        WidgetFactory::apply_attr_bindings(vid).await;
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), pill_id),
            ((245, 108, 108, 255), Some((254, 240, 240, 255))),
            "运行期 data-status=err 应命中属性选择器"
        );
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), other_id),
            ((136, 136, 136, 255), Some((240, 240, 240, 255))),
            "兄弟节点不受影响"
        );
        // 运行期字面值进覆盖层供换肤重放；组件树仍保留 {{}} 绑定源（advice #56）。
        {
            let views = VIEW_REGISTRY.read().unwrap();
            let vi = views.get(vid).unwrap();
            assert_eq!(
                vi.runtime_selector_attrs.get(&pill_id).and_then(|m| m.get("data-status")).map(|s| s.as_str()),
                Some("err")
            );
            let path = huiyu_gui_ui::tree::style::component_path(&vi.components, pill_id).unwrap();
            let c = huiyu_gui_ui::tree::style::component_at_path(&vi.components, &path).unwrap();
            assert_eq!(
                c.attributes.get("data-status").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
                Some("{{data_status}}")
            );
        }

        // 最小重放路径（回调收尾热路径）同样要重算。
        fields.lock().unwrap().insert("data_status".into(), "ok".into());
        WidgetFactory::apply_attr_bindings_min(vid).await;
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), pill_id),
            ((136, 136, 136, 255), Some((240, 240, 240, 255))),
            "最小重放改回 ok 后应回落默认规则"
        );

        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    /// advice #56：首屏全量重放 + 布局绑定整树重建之后，`data-status: {{data_status}}`
    /// 必须仍在 `attr_bindings` 里，回调收尾最小重放才能推它并重算属性选择器。
    #[tokio::test]
    async fn min_replay_keeps_selector_binding_across_layout_rebuild() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();

        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".status-pill" color: "#888888" background-color: "#f0f0f0" }
            Style { selector: ".status-pill[data-status=ok]" color: "#2E7D32" background-color: "#E8F5E9" }
            HLayout {
                Label {
                    class: "status-pill"
                    data-status: {{data_status}}
                    text: {{status_label}}
                }
                Label { text: "侧栏" hidden: {{show_extra}} }
            }
        "##);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        let pill_id = 9_560_002u64;
        comps[0].id = 9_560_001u64;
        comps[0].children[0].id = pill_id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);

        let fields = Arc::new(Mutex::new(HashMap::from([
            ("data_status".into(), String::new()),
            ("status_label".into(), String::new()),
            ("show_extra".into(), "0".into()),
        ])));
        let view: Box<dyn View> = Box::new(StatusView { fields: fields.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice56".into(), "ui/__advice56".into(), view, comps, layouts,
        ).await;

        // 复刻窗口视图注册收尾：全量属性重放 + 布局绑定重排（整树重建）。
        WidgetFactory::apply_attr_bindings(vid).await;
        WidgetFactory::apply_layout_bindings(vid).await;
        {
            let views = VIEW_REGISTRY.read().unwrap();
            let vi = views.get(vid).unwrap();
            assert!(
                vi.attr_bindings.get(&pill_id).is_some_and(|list| list.iter().any(|(k, _)| k == "data-status")),
                "整树重建后 data-status 绑定不得丢失"
            );
            let path = huiyu_gui_ui::tree::style::component_path(&vi.components, pill_id).unwrap();
            let c = huiyu_gui_ui::tree::style::component_at_path(&vi.components, &path).unwrap();
            assert_eq!(
                c.attributes.get("data-status").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
                Some("{{data_status}}"),
                "选择器运行期求值不得冲掉组件树上的 {{}} 绑定源"
            );
        }

        // 点击「发送」：模型切到 ok，仅走回调收尾最小重放。
        fields.lock().unwrap().insert("data_status".into(), "ok".into());
        fields.lock().unwrap().insert("status_label".into(), "200 OK".into());
        fields.lock().unwrap().insert("show_extra".into(), "1".into());
        let min = WidgetFactory::apply_attr_bindings_min(vid).await;
        assert!(min.applied);
        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), pill_id),
            ((46, 125, 50, 255), Some((232, 245, 233, 255))),
            "最小重放推 data-status=ok 后应命中绿色属性选择器"
        );

        // 换肤重放须继续命中同一运行期状态。
        crate::ui::style_sheet::set_style_tokens(crate::ui::style_sheet::style_tokens());
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), pill_id),
            ((46, 125, 50, 255), Some((232, 245, 233, 255))),
            "换肤重放后仍须保持绿色属性选择器命中"
        );

        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    /// advice #56：双引号样式属性插值 `color: "{{fg}}"` 纳入绑定重放并展开 `var(--token)`。
    #[tokio::test]
    async fn quoted_style_attr_interpolation_replays_and_expands_tokens() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();
        crate::ui::style_sheet::set_style_tokens(huiyu_gui_ui::tree::style::StyleTokens::from([
            ("ok-fg".into(), "#2E7D32".into()),
        ]));
        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            VLayout {
                Label { text: "200 OK" color: "{{fg}}" background-color: "{{bg}}" }
            }
        "##);
        let label_id = 9_560_102u64;
        comps[0].id = 9_560_101u64;
        comps[0].children[0].id = label_id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let fields = Arc::new(Mutex::new(HashMap::from([
            ("fg".into(), "var(--ok-fg)".into()),
            ("bg".into(), "#E8F5E9".into()),
        ])));
        let view: Box<dyn View> = Box::new(StatusView { fields: fields.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice56_style".into(), "ui/__advice56_style".into(), view, comps, layouts,
        ).await;
        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), label_id),
            ((46, 125, 50, 255), Some((232, 245, 233, 255))),
            "双引号样式插值须经重放下发并展开 var(--token)"
        );
        fields.lock().unwrap().insert("bg".into(), "#FEF0F0".into());
        WidgetFactory::apply_attr_bindings_min(vid).await;
        assert_eq!(
            label_colors(&reg_arc.lock().unwrap(), label_id),
            ((46, 125, 50, 255), Some((254, 240, 240, 255))),
            "最小重放同样须下发样式属性插值"
        );
        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    /// advice #56：初始 `hidden` 为真时，隐藏组件上的 `{{}}` 绑定也必须登记，
    /// 否则等 `hidden` 翻假、控件被创建出来后，`text` / `data-status` 永远推不到它。
    #[tokio::test]
    async fn initially_hidden_component_keeps_attr_bindings_for_reveal() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();

        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".status-pill" color: "#888888" }
            Style { selector: ".status-pill[data-status=ok]" color: "#2E7D32" }
            HLayout {
                Label {
                    class: "status-pill"
                    data-status: {{data_status}}
                    text: {{status_label}}
                    hidden: {{show_pill}}
                }
            }
        "##);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        let pill_id = 9_560_202u64;
        comps[0].id = 9_560_201u64;
        comps[0].children[0].id = pill_id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);

        let fields = Arc::new(Mutex::new(HashMap::from([
            ("show_pill".into(), "1".into()),
            ("data_status".into(), String::new()),
            ("status_label".into(), String::new()),
        ])));
        let view: Box<dyn View> = Box::new(StatusView { fields: fields.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice56_hidden".into(), "ui/__advice56_hidden".into(), view, comps, layouts,
        ).await;
        {
            let views = VIEW_REGISTRY.read().unwrap();
            let list = views.get(vid).unwrap().attr_bindings.get(&pill_id);
            assert!(list.is_some_and(|l| l.iter().any(|(k, _)| k == "data-status")),
                "初始隐藏的标签仍须登记 data-status 绑定");
            assert!(list.is_some_and(|l| l.iter().any(|(k, _)| k == "text")),
                "初始隐藏的标签仍须登记 text 绑定");
        }
        fields.lock().unwrap().insert("show_pill".into(), "0".into());
        fields.lock().unwrap().insert("data_status".into(), "ok".into());
        fields.lock().unwrap().insert("status_label".into(), "200 OK".into());
        WidgetFactory::apply_layout_bindings(vid).await;
        WidgetFactory::apply_attr_bindings_min(vid).await;
        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        let reg = reg_arc.lock().unwrap();
        let ptr = reg.get(pill_id).expect("显示后应创建 Label 控件");
        let label = ptr.lock().unwrap();
        let label = label.as_any().downcast_ref::<Label>().unwrap();
        assert_eq!(label.text, "200 OK", "显示后 text 绑定须送达");
        assert_eq!(label.color, huiyu_gui_ui::style::color::Color { red: 46, green: 125, blue: 50, alpha: 255 },
            "显示后属性选择器须命中绿色");
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    /// advice #57 ①：初始 hidden 的标签在回调收尾「先属性最小重放、后布局重建」后首次显现，
    /// 不换肤即须命中 `[data-status=ok]`（新建件必须消费 `runtime_selector_attrs` 覆盖层）。
    #[tokio::test]
    async fn hidden_reveal_without_skin_replay_hits_runtime_selector_style() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();

        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".status-pill" color: "#888888" background-color: "#f0f0f0" }
            Style { selector: ".status-pill[data-status=ok]" color: "#2E7D32" background-color: "#E8F5E9" }
            VLayout {
                Label {
                    class: "status-pill"
                    data-status: {{data_status}}
                    text: {{status_label}}
                    hidden: {{meta_text == ""}}
                }
            }
        "##);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        let pill_id = 9_570_102u64;
        comps[0].id = 9_570_101u64;
        comps[0].children[0].id = pill_id;
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);

        let fields = Arc::new(Mutex::new(HashMap::from([
            ("data_status".into(), String::new()),
            ("status_label".into(), String::new()),
            ("meta_text".into(), String::new()),
        ])));
        let view: Box<dyn View> = Box::new(StatusView { fields: fields.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice57_hidden".into(), "ui/__advice57_hidden".into(), view, comps, layouts,
        ).await;

        // 模拟点击「发送」：回调收尾 ① 最小重放 → ② 布局重建（此时才新建 Label 活件）。
        fields.lock().unwrap().insert("data_status".into(), "ok".into());
        fields.lock().unwrap().insert("status_label".into(), "200 OK".into());
        fields.lock().unwrap().insert("meta_text".into(), "200 OK · 12ms".into());
        WidgetFactory::apply_callback_replay(vid, false).await;

        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        let reg = reg_arc.lock().unwrap();
        let ptr = reg.get(pill_id).expect("hidden 翻假后应新建 Label 活件");
        let guard = ptr.lock().unwrap();
        let label = guard.as_any().downcast_ref::<Label>().expect("应为 Label");
        assert_eq!(label.text, "200 OK");
        assert_eq!(
            label_colors_from_label(label),
            ((46, 125, 50, 255), Some((232, 245, 233, 255))),
            "首次显现即须命中 [data-status=ok]，不得等换肤触发"
        );
        drop(guard);
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    /// advice #57 ②：Repeater 由空切一条 `method=GET` 的记录后，合成节点不换肤即须
    /// 命中 `[data-method=GET]`（覆盖 Repeater 增量/全量两条建件腿）。
    #[tokio::test]
    async fn repeater_synthetic_node_without_skin_replay_hits_runtime_selector_style() {
        use crate::component::widget::list::ListItemData;
        use huiyu_gui_common::Value;

        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let saved_tokens = crate::ui::style_sheet::style_tokens();
        crate::ui::style_sheet::clear_all();

        #[derive(Clone)]
        struct MethodRow { method: String, code: String }
        impl crate::component::widget::list::FieldGettable for MethodRow {
            fn get_field_value(&self, name: &str) -> Option<Value> {
                Some(match name {
                    "method" => Value::String(self.method.clone()),
                    "code" => Value::String(self.code.clone()),
                    _ => return None,
                })
            }
        }
        struct HistoryView { rows: Arc<Mutex<Vec<MethodRow>>> }
        #[async_trait]
        impl CallbackHandler for HistoryView {}
        impl View for HistoryView {
            fn get_ui_content(&self) -> &str { "" }
            fn get_ui_name(&self) -> &str { "ui/__advice57_repeater" }
            fn get_field_as_any_vec(&self, name: &str) -> Option<Vec<Box<dyn ListItemData>>> {
                (name == "rows").then(|| {
                    self.rows.lock().unwrap().iter()
                        .map(|r| Box::new(r.clone()) as Box<dyn ListItemData>)
                        .collect()
                })
            }
        }

        let mut comps = huiyu_gui_ui::tree::tokenizer::parse_layout(r##"
            Style { selector: ".hist-method" color: "#888888" }
            Style { selector: ".hist-method[data-method=GET]" color: "#2E7D32" }
            VLayout {
                Repeater { model: {{rows}}
                    HLayout {
                        Label { class: "hist-method" data-method: {{method}} text: {{method}} width: 60px height: 20px }
                    }
                }
            }
        "##);
        crate::ui::style_sheet::capture_inline(&comps);
        crate::ui::style_sheet::extract_dsl_styles(&mut comps);
        crate::ui::style_sheet::apply_to_tree(&mut comps);
        comps[0].id = 9_570_201u64;
        let layouts = huiyu_gui_ui::tree::locate::locate_with_size(&comps, 300, 200);
        let rows = Arc::new(Mutex::new(Vec::new()));
        let view: Box<dyn View> = Box::new(HistoryView { rows: rows.clone() });
        let vid = WidgetFactory::register_view_with_box(
            "advice57_repeater".into(), "ui/__advice57_repeater".into(), view, comps, layouts,
        ).await;

        rows.lock().unwrap().push(MethodRow { method: "GET".into(), code: "200".into() });
        WidgetFactory::sync_view_data(vid).await;

        // 从组件树找到合成 Label 的 id，再核对活件颜色。
        let methods: Vec<(u64, String)> = {
            let views = VIEW_REGISTRY.read().unwrap();
            fn collect(nodes: &[Component], out: &mut Vec<(u64, String)>) {
                for c in nodes {
                    if c.tag == "Label"
                        && let Some(AttrValue::String(s)) = c.attributes.get("text") {
                            out.push((c.id, s.clone()));
                        }
                    collect(&c.children, out);
                }
            }
            let mut out = Vec::new();
            collect(&views.get(vid).unwrap().components, &mut out);
            out
        };
        assert_eq!(methods.len(), 1, "Repeater 应展开出一条合成 Label");
        let (method_id, _) = &methods[0];
        let reg_arc = WidgetFactory::get_widget_registry_sync(vid).unwrap();
        let reg = reg_arc.lock().unwrap();
        let ptr = reg.get(*method_id).expect("合成 Label 应建活件");
        let guard = ptr.lock().unwrap();
        let label = guard.as_any().downcast_ref::<Label>().expect("应为 Label");
        assert_eq!(
            label_colors_from_label(label),
            ((46, 125, 50, 255), None),
            "Repeater 合成节点须在展开当轮即命中 [data-method=GET]，不得等换肤触发"
        );
        drop(guard);
        drop(reg);
        VIEW_REGISTRY.write().unwrap().unregister(vid);
        crate::ui::style_sheet::set_style_tokens(saved_tokens);
        crate::ui::style_sheet::clear_all();
    }

    fn label_colors_from_label(label: &Label) -> ((u8, u8, u8, u8), Option<(u8, u8, u8, u8)>) {
        use huiyu_gui_ui::style::color_style::ColorStyle;
        let bg = label.background_color.as_ref().and_then(|s| match s {
            ColorStyle::Color(c) => Some((c.red, c.green, c.blue, c.alpha)),
            _ => None,
        });
        let c = &label.color;
        ((c.red, c.green, c.blue, c.alpha), bg)
    }
}
