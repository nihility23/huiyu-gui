//! M22·B 组 —— 自定义组件「源码实现通道」（对标 QML `QML_ELEMENT`）。
//!
//! 与 A 组 DSL 模板通道（[`crate::ui::component_registry`]）对称：A 组用 `.ui` 里的
//! `Component { name: "X" ... }` 声明模板、解析期扫描注册、布局前展开；B 组则由实现者
//! 用 Rust 实现 [`Widget`]（加一个零方法标记 trait [`CustomWidget`]），并经
//! [`register_custom_widget`] 把工厂函数登记进进程级注册表；工厂在
//! `create_widget_inner` 的 `_` 分支查表实例化（B2 收口），**不改 core 任何 match 臂**。
//!
//! 收口在外壳 [`crate::component::widget::widget_trait::create_widget`] 里既有统一处理，
//! 自定义组件因此**自动获得** `hidden: true` 显隐语义与 `id:` 回填（`set_dsl_id`，
//! 供 `with_widget_by_id` 通配命中）——以测试代替改造（B4 之 ①②）。
//!
//! 注册表形态与 A 组/主题系统（`theme.rs::THEME_REGISTRY`）同构：进程级
//! `RwLock<HashMap>`，注册与应用分离；锁纪律：取表读锁即返回拷贝的 `fn` 指针，
//! 不在持锁期间调用工厂。

use crate::component::widget::widget_trait::Widget;
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::Component;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::RwLock;

// ============================= B0 · 实现侧入口 =============================

/// 源码级自定义组件的**标记 trait**：零必填方法，约束 `Widget: supertrait`。
///
/// 不新造第二套 widget 抽象（避免 `Widget`/`CustomWidget` 双轨漂移）：实现者按 QML 心智
/// 只需 `impl Widget`（必填面仅 `render/set_position/set_size/get_position/get_size/
/// as_any/as_any_mut`，其余能力位均有默认实现），再补一行 `impl CustomWidget for T {}`
/// 即声明「本类型经 B 通道对外接入」。
///
/// 需要**逐帧动画**的实现者另覆写 [`Widget::wants_tick`] + [`Widget::tick`] 即可拿到
/// ~30fps 节拍（由 `LoadingTick` 驱动、返回 true 自动标脏重绘），无需改 core 任何
/// match 臂、也不走内置动画组件那条按具体类型 downcast 的专用链。
pub trait CustomWidget: Widget {}

// ============================= B1 · 工厂注册表 =============================

/// 工厂函数形态：与内置臂同一入参（组件节点、布局结果、DPI），构造失败返回 `None`。
pub type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>;

static CUSTOM_WIDGET_REGISTRY: Lazy<RwLock<HashMap<String, CustomWidgetFactory>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 注册源码通道自定义组件工厂。规则与 DSL 通道一致（D3 内置优先）：
/// - 空名 / 内置 tag 与别名名：**拒绝注册** + warn，返回 `false`；
/// - 与 A 组同名 DSL 模板共存：允许登记但 warn「展开阶段 A 通道优先、本工厂不可达」；
/// - 同名重复注册 = 覆盖旧工厂 + warn，返回 `true`（覆盖仅发生在成功登记时）。
pub fn register_custom_widget(name: &str, factory: CustomWidgetFactory) -> bool {
    let name = name.trim();
    if name.is_empty() {
        tracing::warn!("M22·B1: register_custom_widget 拒绝空名称注册");
        return false;
    }
    if crate::ui::component_registry::is_builtin_tag(name) {
        tracing::warn!(
            "M22·B1: '{}' 为内置组件 tag/别名，拒绝覆盖注册（D3 内置优先，不改任何 match 臂）",
            name
        );
        return false;
    }
    if crate::ui::component_registry::is_registered_custom(name) {
        tracing::warn!(
            "M22·B1: '{}' 已存在同名 DSL 组件模板（A 通道）；布局前展开阶段 A 通道优先，本工厂将不可达",
            name
        );
    }
    let overridden = {
        let mut map = CUSTOM_WIDGET_REGISTRY.write().unwrap();
        map.insert(name.to_string(), factory).is_some()
    };
    if overridden {
        tracing::warn!("M22·B1: 自定义组件 '{}' 重复注册，已覆盖旧工厂", name);
    }
    overridden
}

/// 按 tag 查工厂（`create_widget_inner` 的 `_` 分支消费）。读锁即刻释放，不跨工厂调用持有。
pub fn lookup_custom_widget_factory(name: &str) -> Option<CustomWidgetFactory> {
    CUSTOM_WIDGET_REGISTRY.read().unwrap().get(name).copied()
}

/// 名字是否已由 B 通道注册（供诊断与 catalog 口径「内置臂 ∪ A 注册表 ∪ B 注册表」使用）。
pub fn is_registered_custom_widget(name: &str) -> bool {
    CUSTOM_WIDGET_REGISTRY.read().unwrap().contains_key(name)
}

/// 列出全部已注册的 B 通道组件名（排序，供设计器工具箱 / 文档自检）。
pub fn list_custom_widgets() -> Vec<String> {
    let mut names: Vec<String> = CUSTOM_WIDGET_REGISTRY.read().unwrap().keys().cloned().collect();
    names.sort();
    names
}

// ============================= C1 · 属性元数据附表 =============================

/// B 通道组件的属性名清单附表（供 catalog 第二来源消费：设计器工具箱/属性面板）。
///
/// 框架无从知道实现者工厂实际读了哪些静态属性（自读铁律），故「声明」是唯一可靠来源；
/// 未声明的条目属性表为空（仅进目录不出属性）。
static CUSTOM_WIDGET_META: Lazy<RwLock<HashMap<String, Vec<String>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 声明工厂实际读取的静态属性名清单（可选，建议调用以让设计器可见）。幂等：同名重复声明=覆盖。
pub fn describe_custom_widget(name: &str, attrs: &[&str]) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    let list: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
    CUSTOM_WIDGET_META.write().unwrap().insert(name.to_string(), list);
}

/// 查 B 通道组件声明的属性名（未声明返回空 Vec）。
pub fn custom_widget_attrs(name: &str) -> Vec<String> {
    CUSTOM_WIDGET_META.read().unwrap().get(name).cloned().unwrap_or_default()
}

// ============================= B3 · 属性读取辅助（门面再导出） =============================
//
// 实现者自读静态属性的辅助函数全集经本门面一处取齐（与「统一门面」约定一致）：
// 定义在 `ui/builder.rs`（全仓库唯一实现，widget_trait 私有版语义与之对齐）。
// 注意：自定义组件的静态属性由实现者在工厂/构造里自读，框架**不做**通用 set_attr 兜底
// （ReadMe §11.3 铁律）——「写了属性不生效」先查工厂是否读取。

pub use crate::ui::builder::{
    get_attr_bool, get_attr_color, get_attr_color_style, get_attr_float, get_attr_string,
    get_attr_url,
};

// ============================= 门禁单测 =============================

#[cfg(test)]
mod tests {
    use super::*;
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
}
